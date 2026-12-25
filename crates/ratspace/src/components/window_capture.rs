//! Window Capture is deliberately on demand. A connected pane never starts recording.
use super::{
    SCREENSHOT,
    monitor::{BLUE, GREEN, MUTED, PANEL, Snapshot, TEXT},
};
use ratspace_component::prelude::*;
use serde_json::json;

#[derive(Default)]
struct Capture {
    windows: Vec<(String, String)>,
    index: usize,
    image: Option<image::DynamicImage>,
    status: String,
}

pub(super) fn run() -> anyhow::Result<()> {
    let mut capture = Capture::default();
    capture.refresh();
    ratspace_component::run(capture)?;
    Ok(())
}

impl Capture {
    fn refresh(&mut self) -> bool {
        let Ok(snapshot) = Scope::current()
            .snapshot()
            .and_then(|v| serde_json::from_value::<Snapshot>(v).map_err(Into::into))
        else {
            return false;
        };
        let windows: Vec<_> = snapshot
            .apps
            .into_iter()
            .filter(|a| a.pane.is_some())
            .map(|a| {
                let label = format!("{} · {}", a.app_id.as_deref().unwrap_or("Window"), a.id)
                    .replace(char::is_control, "");
                (a.id, label)
            })
            .collect();
        if windows == self.windows {
            return false;
        }
        let current = self.windows.get(self.index).map(|w| &w.0);
        self.index = windows
            .iter()
            .position(|a| Some(&a.0) == current)
            .unwrap_or_default();
        self.windows = windows;
        true
    }

    fn grab(&mut self) -> anyhow::Result<()> {
        let Some((id, _)) = self.windows.get(self.index) else {
            return Ok(());
        };
        // The user may have disconnected a pane since the last tick.
        let id = id.clone();
        if self.refresh() && self.windows.get(self.index).is_none_or(|w| w.0 != id) {
            anyhow::bail!("Window changed. Select a window again");
        }
        let result = workspace::call("app.capture", &json!({"id":id}))?;
        let path = serde_json::from_value::<String>(result["path"].clone())?;
        let image = image::open(&path)?;
        self.status = format!("{} × {}  {}", image.width(), image.height(), path);
        self.image = Some(image.thumbnail(480, 360));
        SCREENSHOT.send(&path)?;
        Ok(())
    }
}

impl Component for Capture {
    fn ports(&self) -> Ports {
        Ports::new().output(SCREENSHOT)
    }
    fn tick(&mut self) -> bool {
        self.refresh()
    }
    fn event(&mut self, event: Event) -> bool {
        let Event::Key(key) = event else { return false };
        let n = self.windows.len().max(1);
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.index = (self.index + n - 1) % n,
            KeyCode::Right | KeyCode::Char('l') => self.index = (self.index + 1) % n,
            KeyCode::Enter | KeyCode::Char(' ')
                if key.kind == crossterm::event::KeyEventKind::Press =>
            {
                if let Err(e) = self.grab() {
                    self.status = e.to_string()
                }
            }
            _ => return false,
        }
        true
    }

    fn render(&mut self, buf: &mut Buffer) {
        let area = buf.area;
        buf.set_style(area, Style::default().bg(PANEL).fg(TEXT));
        let [title, body, status, hint] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(area);
        let label = self
            .windows
            .get(self.index)
            .map_or("Connect a graphical app", |w| &w.1);
        Line::from(format!(" {label}"))
            .bold()
            .fg(BLUE)
            .render(title, buf);
        Line::from(format!(" {}", self.status))
            .fg(GREEN)
            .render(status, buf);
        Line::from(if self.windows.len() > 1 {
            " ← → window   ↵ capture"
        } else {
            " ↵ capture window"
        })
        .fg(MUTED)
        .render(hint, buf);
        if body.is_empty() {
            return;
        }
        let Some(image) = &self.image else {
            Paragraph::new("Capture a PNG to share with Prompt Builder")
                .wrap(widgets::Wrap { trim: true })
                .fg(MUTED)
                .centered()
                .render(body, buf);
            return;
        };
        let thumb = image
            .thumbnail(body.width.into(), u32::from(body.height) * 2)
            .into_rgba8();
        let x0 = body.x + (body.width - thumb.width() as u16) / 2;
        let y0 = body.y + (body.height - thumb.height().div_ceil(2) as u16) / 2;
        for y in (0..thumb.height()).step_by(2) {
            for x in 0..thumb.width() {
                let rgb = |row| {
                    let p = thumb.get_pixel(x, row);
                    Color::Rgb(p[0], p[1], p[2])
                };
                buf[(x0 + x as u16, y0 + (y / 2) as u16)]
                    .set_symbol("▀")
                    .set_fg(rgb(y))
                    .set_bg(rgb((y + 1).min(thumb.height() - 1)));
            }
        }
    }
}
