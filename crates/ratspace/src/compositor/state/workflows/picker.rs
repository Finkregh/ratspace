//! Small modal picker. Only the four outline edges change during a drag.
use super::{State, Target};
use crate::{
    multiplexer::snapshot::Workflow,
    session::{Name, snapshots},
};
use anyhow::{Context, Result};
use crossterm::event::KeyCode;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::Line,
    widgets::Widget,
};
use ratatui_smithay::RatatuiSmithay;
use smithay::backend::renderer::element::memory::MemoryRenderBuffer;

type Point = (f64, f64);
enum Page {
    Browse,
    Name { draft: String, workflow: Workflow },
    Delete(Name),
}

pub(in crate::compositor::state) struct Picker {
    renderer: RatatuiSmithay,
    names: Vec<Name>,
    selected: usize,
    offset: usize,
    page: Page,
    drag: Option<(Point, Point)>,
    error: Option<String>,
}

impl Picker {
    fn draw(&mut self, output: (i32, i32)) -> Result<()> {
        let (cw, ch) = self.renderer.cell_pixel_size();
        let width = (output.0 as usize / cw).clamp(1, 54);
        let rows = if matches!(self.page, Page::Browse) {
            self.names.len().clamp(1, 6)
        } else {
            1
        };
        let height = (output.1 as usize / ch).clamp(1, rows + 4);
        if self.renderer.cell_size() != (width as u16, height as u16) {
            self.renderer
                .resize((cw * width) as i32, (ch * height) as i32);
        }
        let area = Rect::new(0, 0, width as u16, height as u16);
        let mut buf = Buffer::empty(area);
        let body = area.height.saturating_sub(4).max(1) as usize;
        self.offset = self
            .offset
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(body));
        let mut line = |y: usize, l: Line| {
            if y < height {
                l.render(
                    Rect::new(1, y as u16, area.width.saturating_sub(2), 1),
                    &mut buf,
                );
            }
        };
        let accent = ratatui::style::Color::Rgb(255, 201, 60);
        line(0, Line::from("✦ Snapshots").fg(accent).bold());
        let hint = match &self.page {
            Page::Browse => {
                line(1, Line::from("Drag across pane centers to save a workflow"));
                if self.names.is_empty() {
                    line(2, Line::from("No snapshots yet").dark_gray());
                }
                for (i, name) in self.names.iter().enumerate().skip(self.offset).take(body) {
                    let style = if self.selected == i {
                        Style::new().fg(accent).bold()
                    } else {
                        Style::new()
                    };
                    line(
                        2 + i - self.offset,
                        Line::from(format!(
                            "{} {name}",
                            if self.selected == i { "›" } else { " " }
                        ))
                        .style(style),
                    );
                }
                if self.names.is_empty() {
                    "Esc cancel"
                } else {
                    "↑↓ select   Enter restore   d copy   Del   Esc"
                }
            }
            Page::Name { draft, .. } => {
                line(1, Line::from("Name this snapshot"));
                line(2, Line::from(format!("{draft}▏")).fg(accent));
                "Enter save   Esc cancel"
            }
            Page::Delete(name) => {
                line(2, Line::from(format!("Delete {name}?")));
                "y delete   Esc cancel"
            }
        };
        if let Some(error) = &self.error {
            line(
                height.saturating_sub(2),
                Line::from(error.as_str()).light_red(),
            );
        }
        line(height - 1, Line::from(hint).fg(accent));
        self.renderer
            .draw(&buf, &(0..area.height).collect::<Vec<_>>(), None)
    }

    fn panel(&self, width: i32) -> (i32, i32, i32) {
        let (w, h) = self.renderer.cell_size();
        let (cw, ch) = self.renderer.cell_pixel_size();
        let w = i32::from(w) * cw as i32;
        ((width - w) / 2, w, i32::from(h) * ch as i32)
    }

    fn key(&mut self, key: KeyCode, state: &mut State) -> Result<bool> {
        self.error = None;
        match &mut self.page {
            Page::Browse => match key {
                KeyCode::Esc => return Ok(true),
                KeyCode::Down | KeyCode::Char('j') => {
                    self.selected = (self.selected + 1).min(self.names.len().saturating_sub(1))
                }
                KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
                KeyCode::Enter if !self.names.is_empty() => {
                    state.restore_workflow(&self.names[self.selected])?;
                    return Ok(true);
                }
                KeyCode::Char('d') if !self.names.is_empty() => {
                    self.page = Page::Name {
                        draft: String::new(),
                        workflow: snapshots::load(&self.names[self.selected])?,
                    };
                }
                KeyCode::Delete if !self.names.is_empty() => {
                    self.page = Page::Delete(self.names[self.selected].clone())
                }
                _ => {}
            },
            Page::Name { draft, workflow } => match key {
                KeyCode::Esc => self.page = Page::Browse,
                KeyCode::Backspace => {
                    draft.pop();
                }
                KeyCode::Char(c)
                    if draft.len() < 32 && (c.is_ascii_alphanumeric() || "-_.".contains(c)) =>
                {
                    draft.push(c)
                }
                KeyCode::Enter => {
                    let name = draft.parse::<Name>().map_err(anyhow::Error::msg)?;
                    snapshots::save(&name, workflow)?;
                    state.notice = Some((std::time::Instant::now(), "Snapshot saved"));
                    state.queue_terminal_redraw();
                    return Ok(true);
                }
                _ => {}
            },
            Page::Delete(name) => match key {
                KeyCode::Char('y') => {
                    snapshots::remove(name)?;
                    self.names.remove(self.selected);
                    self.selected = self.selected.min(self.names.len().saturating_sub(1));
                    self.page = Page::Browse;
                }
                KeyCode::Esc | KeyCode::Char('n') => self.page = Page::Browse,
                _ => {}
            },
        }
        Ok(false)
    }
}

impl State {
    pub(in crate::compositor::state) fn open_snapshots(&mut self) -> Result<()> {
        if self.terminal_grabbed()
            || self.space.drag.is_some()
            || !self.space.pointer_to_app.is_empty()
            || self.space.wire.is_some()
        {
            return Ok(());
        }
        self.finish_space_animations()?;
        if !self.space.visible {
            return Ok(());
        }
        self.shell_key_repeat = None;
        self.pane_repeat = None;
        self.space.pending_zoom = 0.;
        self.space.handle = None;
        self.space.last_blank_click = None;
        let renderer = self
            .terminal_renderer
            .as_ref()
            .context("missing renderer")?
            .picker_renderer(self.output_size)?;
        let mut picker = Picker {
            renderer,
            names: snapshots::list()?,
            selected: 0,
            offset: 0,
            page: Page::Browse,
            drag: None,
            error: None,
        };
        picker.draw(self.output_size)?;
        self.space.snapshots = Some(picker);
        self.request_redraw();
        Ok(())
    }

    pub(in crate::compositor::state) fn snapshot_key(&mut self, key: KeyCode) {
        let Some(mut picker) = self.space.snapshots.take() else {
            return;
        };
        if picker.drag.is_some() && key != KeyCode::Esc {
            self.space.snapshots = Some(picker);
            return;
        }
        match picker.key(key, self) {
            Ok(true) => {
                self.request_redraw();
                return;
            }
            Err(e) => picker.error = Some(e.to_string()),
            Ok(false) => {}
        }
        self.show_snapshots(picker);
    }

    fn show_snapshots(&mut self, mut picker: Picker) {
        match picker.draw(self.output_size) {
            Ok(()) => self.space.snapshots = Some(picker),
            Err(e) => eprintln!("ratspace: snapshot picker: {e}"),
        }
        self.request_redraw();
    }

    pub(in crate::compositor::state) fn snapshot_button(&mut self, point: Point, pressed: bool) {
        let Some(mut picker) = self.space.snapshots.take() else {
            return;
        };
        if !matches!(picker.page, Page::Browse) {
            self.space.snapshots = Some(picker);
            return;
        }
        if pressed {
            picker.drag = Some((point, point));
            self.space.snapshots = Some(picker);
            self.request_redraw();
            return;
        }
        let Some((start, _)) = picker.drag.take() else {
            self.space.snapshots = Some(picker);
            return;
        };
        if (start.0 - point.0).abs() < 4. && (start.1 - point.1).abs() < 4. {
            let (x, w, _) = picker.panel(self.output_size.0);
            let scale = self
                .output
                .as_ref()
                .map_or(1., |o| o.current_scale().fractional_scale());
            let row = (point.1 * scale) as usize / picker.renderer.cell_pixel_size().1;
            let index = picker.offset + row.saturating_sub(2);
            if (x..x + w).contains(&((point.0 * scale) as i32))
                && row >= 2
                && row + 2 < usize::from(picker.renderer.cell_size().1)
                && index < picker.names.len()
            {
                picker.selected = index;
                self.space.snapshots = Some(picker);
                self.snapshot_key(KeyCode::Enter);
                return;
            }
        } else {
            let a = self.space_point(start);
            let b = self.space_point(point);
            let ids = self
                .space
                .items
                .iter()
                .filter_map(|item| {
                    let Target::Terminal(id) = item.target else {
                        return None;
                    };
                    let center = (
                        item.x + f64::from(item.width) / 2.,
                        item.y + f64::from(item.height) / 2.,
                    );
                    ((a.0.min(b.0)..=a.0.max(b.0)).contains(&center.0)
                        && (a.1.min(b.1)..=a.1.max(b.1)).contains(&center.1))
                    .then_some(id)
                })
                .collect::<Vec<_>>();
            picker.error = None;
            match self.selected_workflow(&ids) {
                Ok(workflow) => {
                    picker.page = Page::Name {
                        draft: String::new(),
                        workflow,
                    }
                }
                Err(e) => picker.error = Some(e.to_string()),
            }
        }
        self.show_snapshots(picker);
    }

    pub(in crate::compositor::state) fn snapshot_motion(&mut self, point: Point) {
        if let Some((_, end)) = self.space.snapshots.as_mut().and_then(|p| p.drag.as_mut()) {
            *end = point;
            self.request_redraw();
        }
    }

    pub(crate) fn snapshot_panel(&self) -> Option<(&MemoryRenderBuffer, i32, i32, i32)> {
        let p = self.space.snapshots.as_ref()?;
        let (x, w, h) = p.panel(self.output_size.0);
        p.drag.is_none().then(|| (p.renderer.pixels(), x, w, h))
    }

    pub(crate) fn snapshot_drag(&self) -> Option<(Point, Point)> {
        self.space.snapshots.as_ref()?.drag
    }
}
