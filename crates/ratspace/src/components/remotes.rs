//! Remote requests run off the component's input loop and never on the desktop.
use super::monitor::{BLUE, MUTED, PANEL, SELECTED, TEXT};
use crate::session::discovery;
use anyhow::{Context, Result, ensure};
use ratspace_component::prelude::*;
use serde_json::{Value, json};
use std::sync::mpsc::{self, Receiver};
#[derive(Default)]
struct Remotes {
    rows: Vec<Row>,
    selected: usize,
    offset: usize,
    sessions: Vec<String>,
    editing: Option<(char, String)>,
    pending: Option<Receiver<Result<Value>>>,
    message: String,
    ticket: Option<String>,
}
#[derive(PartialEq)]
struct Row {
    target: String,
    detail: String,
    paired: bool,
    import: Option<Value>,
}

pub(super) fn run() -> Result<()> {
    let mut ui = Remotes::default();
    ui.refresh()?;
    ratspace_component::run(ui)?;
    Ok(())
}
impl Remotes {
    fn refresh(&mut self) -> Result<bool> {
        let mut rows = vec![];
        let imports = workspace::call("workspace.imports", &json!({}))?;
        for c in imports.as_array().context("missing imports")? {
            let target = c["target"].as_str().unwrap_or_default().to_owned();
            let mut detail = if c["connected"] == true {
                "online".to_owned()
            } else {
                "offline".to_owned()
            };
            if c["clipboard"] == true {
                detail.push_str(" · clipboard")
            }
            if let Some(ports) = c["forwards"].as_array() {
                for f in ports {
                    detail.push_str(&format!(" · {}→{}", f["local"], f["remote"]));
                }
            }
            rows.push(Row {
                target,
                detail,
                paired: c["transport"] == "p2p",
                import: Some(c.clone()),
            });
        }
        rows.sort_by(|a, b| a.target.cmp(&b.target));
        for name in &self.sessions {
            if !rows.iter().any(|r| &r.target == name) {
                rows.push(Row {
                    target: name.clone(),
                    detail: "session".into(),
                    paired: false,
                    import: None,
                });
            }
        }
        for item in discovery::machines()?.as_array().unwrap() {
            rows.push(Row {
                target: item["host"].as_str().unwrap().into(),
                detail: item["transport"].as_str().unwrap().to_uppercase(),
                paired: item["transport"] == "p2p",
                import: None,
            });
        }
        if self.rows == rows {
            return Ok(false);
        }
        self.selected = self
            .rows
            .get(self.selected)
            .and_then(|r| rows.iter().position(|v| v.target == r.target))
            .unwrap_or(0);
        self.rows = rows;
        Ok(true)
    }
    fn request(&mut self, job: impl FnOnce() -> Result<Value> + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.message = "Connecting…".into();
        std::thread::spawn(move || {
            let _ = tx.send(job());
        });
    }
    fn act(&mut self, key: char, text: String) -> Result<()> {
        let row = self.rows.get(self.selected);
        let target = row.map(|r| r.target.clone()).unwrap_or_default();
        let host = target.split(':').next().unwrap().to_owned();
        let current = row.and_then(|r| r.import.as_ref());
        match key {
            'n' | 'i' => {
                let target = if key == 'n' { text } else { target };
                let _: ratspace_client::Target = target.parse()?;
                self.request(move || {
                    Ok(workspace::call(
                        "workspace.import",
                        &json!({"target":target}),
                    )?)
                });
            }
            'a' if target.contains(':') => self.request(move || {
                let result = std::process::Command::new(std::env::current_exe()?)
                    .args(["attach", &target])
                    .output()?;
                ensure!(
                    result.status.success(),
                    "{}",
                    String::from_utf8_lossy(&result.stderr)
                );
                Ok(json!("Attached"))
            }),
            'l' if !target.is_empty() => self
                .request(move || Ok(json!({"host":host,"sessions":discovery::sessions(&host)?}))),
            'd' | 'r' if current.is_some() => {
                workspace::call(
                    if key == 'd' {
                        "workspace.disconnect"
                    } else {
                        "workspace.reconnect"
                    },
                    &json!({"target":target}),
                )?;
            }
            'c' if current.is_some() => {
                workspace::call(
                    "workspace.clipboard",
                    &json!({"target":target,"enabled":current.unwrap()["clipboard"]!=true}),
                )?;
            }
            'C' => {
                ensure!(matches!(text.as_str(), "on" | "off"), "Enter on or off");
                workspace::call("workspace.clipboard", &json!({"enabled":text=="on"}))?;
                self.message = format!("Host clipboard {text}");
            }
            'f' | 's' if current.is_some() => {
                let (local, port) = text.split_once(':').unwrap_or((&text, &text));
                workspace::call(
                    "workspace.forward",
                    &json!({"target":target,"local":local.parse::<u16>()?,"port":port.parse::<u16>()?,"stop":key=='s'}),
                )?;
            }
            #[cfg(feature = "p2p")]
            'p' | '+' | 'x' | 'g' => {
                let req = match key {
                    'p' => json!({"cmd":"pair"}),
                    '+' => json!({"cmd":"join","ticket":text.trim()}),
                    'g' => {
                        json!({"cmd":"allow","host":host,"port":text.trim_start_matches('-').parse::<u16>()?,"remove":text.starts_with('-')})
                    }
                    _ => {
                        ensure!(text == host, "Type {host} to confirm");
                        json!({"cmd":"revoke","host":host})
                    }
                };
                self.request(move || Ok(crate::p2p::call(req)?.0))
            }
            _ => return Ok(()),
        }
        self.refresh()?;
        Ok(())
    }
    fn key(&mut self, key: KeyCode) -> Result<()> {
        use KeyCode::*;
        if key == Esc {
            if self.editing.take().is_none() && self.ticket.take().is_none() {
                std::process::exit(0)
            }
            return Ok(());
        }
        if self.pending.is_some() || self.ticket.is_some() {
            return Ok(());
        }
        self.message.clear();
        if let Some((_, text)) = &mut self.editing {
            match key {
                Enter => {
                    let (k, text) = self.editing.take().unwrap();
                    self.act(k, text)?;
                }
                Backspace => {
                    text.pop();
                }
                Char(c) if text.len() < 4096 => text.push(c),
                _ => {}
            }
            return Ok(());
        }
        let row = self.rows.get(self.selected);
        match key {
            Up | Char('k') => self.selected = self.selected.saturating_sub(1),
            Down | Char('j') => {
                self.selected = (self.selected + 1).min(self.rows.len().saturating_sub(1))
            }
            Enter => self.act(
                if row.is_some_and(|r| r.import.is_some()) {
                    'a'
                } else if row.is_some_and(|r| r.target.contains(':')) {
                    'i'
                } else {
                    'l'
                },
                String::new(),
            )?,
            Char(c @ ('n' | '+' | 'f' | 's' | 'x' | 'g' | 'C')) => {
                self.editing = Some((c, String::new()))
            }
            Char(c) => self.act(c, String::new())?,
            _ => {}
        }
        Ok(())
    }
}
impl Component for Remotes {
    fn tick(&mut self) -> bool {
        if let Some(job) = &self.pending {
            let result = match job.try_recv() {
                Ok(v) => v,
                Err(mpsc::TryRecvError::Empty) => return false,
                Err(_) => Err(anyhow::anyhow!("request interrupted")),
            };
            self.pending = None;
            self.message = match result {
                Err(e) => e.to_string(),
                Ok(v) if v["invitation"].is_string() => {
                    self.ticket = v["invitation"].as_str().map(String::from);
                    String::new()
                }
                Ok(v) if v["sessions"].is_array() => {
                    let host = v["host"].as_str().unwrap_or_default();
                    self.sessions = v["sessions"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(|s| Some(format!("{host}:{}", s.as_str()?)))
                        .collect();
                    if self.sessions.is_empty() {
                        "No sessions. Use n to start one".into()
                    } else {
                        "Select a session to import or attach".into()
                    }
                }
                Ok(v) => v.as_str().unwrap_or("Done").into(),
            };
            let _ = self.refresh();
            return true;
        }
        self.refresh().unwrap_or(false)
    }
    fn event(&mut self, event: Event) -> bool {
        let code = match event {
            Event::Key(key) if key.kind == crossterm::event::KeyEventKind::Press => key.code,
            Event::Paste(text) => {
                if let Some((_, s)) = &mut self.editing
                    && text.len() + s.len() < 4096
                {
                    s.push_str(text.trim());
                }
                return true;
            }
            Event::Mouse(m) => match m.kind {
                MouseEventKind::ScrollUp => KeyCode::Up,
                MouseEventKind::ScrollDown => KeyCode::Down,
                MouseEventKind::Down(MouseButton::Left)
                    if self.offset + usize::from(m.row) < self.rows.len() =>
                {
                    self.selected = self.offset + usize::from(m.row);
                    return true;
                }
                _ => return false,
            },
            _ => return false,
        };
        if let Err(e) = self.key(code) {
            self.message = e.to_string();
        }
        true
    }
    fn render(&mut self, buf: &mut Buffer) {
        let area = buf.area;
        if area.is_empty() {
            return;
        }
        buf.set_style(area, Style::new().bg(PANEL).fg(TEXT));
        if let Some(ticket) = &self.ticket {
            ratatui::widgets::Paragraph::new(format!(
                "One use · 5 minutes · Esc to hide\n\nratspace join {ticket}"
            ))
            .wrap(ratatui::widgets::Wrap { trim: false })
            .render(area, buf);
            return;
        }
        let hint = match self.rows.get(self.selected) {
            Some(r) if r.import.is_some() => {
                " a Attach  d Disconnect  r Retry  c Clipboard  f Forward  s Stop"
            }
            Some(r) if r.paired => " ↵ Sessions  x Revoke  g Grant port",
            Some(r) if r.target.contains(':') => " ↵ Import  a Attach",
            _ => " ↵ List sessions",
        };
        let wrap = |text| {
            ratatui::widgets::Paragraph::new(text).wrap(ratatui::widgets::Wrap { trim: true })
        };
        let actions_text = wrap(hint);
        let help_text = wrap(if cfg!(feature = "p2p") {
            " n Import  p Pair  + Join  C Host clipboard  Esc Close"
        } else {
            " n Import  C Host clipboard  Esc Close"
        })
        .fg(MUTED);
        let [list, status, actions, help] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(actions_text.line_count(area.width) as u16),
            Constraint::Length(help_text.line_count(area.width) as u16),
        ])
        .areas(area);
        self.offset = self
            .offset
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(list.height as usize));
        for (i, (r, row)) in self
            .rows
            .iter()
            .skip(self.offset)
            .zip(list.rows())
            .enumerate()
        {
            let active = i + self.offset == self.selected;
            if active {
                buf.set_style(row, Style::new().bg(SELECTED));
            }
            Line::from(format!(
                " {} {}  ·  {}",
                if active { "✦" } else { " " },
                r.target,
                r.detail
            ))
            .fg(if active { BLUE } else { TEXT })
            .render(row, buf);
        }
        if self.rows.is_empty() {
            Line::from(" No devices yet. Import host:session with n.")
                .fg(MUTED)
                .render(list, buf);
        }
        super::scrollbar(
            buf,
            list,
            self.rows.len(),
            list.height as usize,
            self.offset,
        );
        if let Some((key, text)) = &self.editing {
            let label = match key {
                'n' => "Import host:session",
                'f' => "Local:remote port",
                's' => "Stop local port",
                '+' => "Paste invitation",
                'C' => "Host clipboard on/off",
                'g' => "Allow port (+) or deny (-)",
                _ => "Revoke device by name",
            };
            let value = if *key == '+' && !text.is_empty() {
                "••••"
            } else {
                text.as_str()
            };
            Line::from(format!(" {label} › {value}█"))
                .fg(BLUE)
                .render(status, buf);
        } else {
            Line::from(format!(" {}", self.message))
                .fg(BLUE)
                .render(status, buf);
        }
        actions_text.render(actions, buf);
        help_text.render(help, buf);
    }
}
