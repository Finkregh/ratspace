//! Remote requests run off the component's input loop and never on the desktop.
mod browser;
use super::monitor::{BLUE, MUTED, PANEL, SELECTED, TEXT};
use crate::session::discovery;
use anyhow::{Context, Result, ensure};
use browser::{Item, Page, Row, connection};
use ratspace_component::EventSender;
use ratspace_component::prelude::*;
use serde_json::{Value, json};

#[derive(Default)]
struct Remotes {
    rows: Vec<Row>,
    selected: usize,
    offset: usize,
    heading: String,
    page: Page,
    history: Vec<(Page, usize)>,
    imports: Value,
    events: Option<EventSender<Result<Value>>>,
    list: Rect,
    editing: Option<(char, String)>,
    pending: bool,
    message: String,
    ticket: Option<String>,
}
pub(super) fn run() -> Result<()> {
    let mut ui = Remotes::default();
    ui.refresh()?;
    ratspace_component::run_with_events(
        |events| {
            ui.events = Some(events);
            ui
        },
        Remotes::complete,
    )?;
    Ok(())
}
impl Remotes {
    fn refresh(&mut self) -> Result<bool> {
        let imports = workspace::call("workspace.imports", &json!({}))?;
        self.imports = imports;
        self.rebuild()
    }
    fn browse(&mut self, target: String) -> Result<()> {
        let _: ratspace_client::Target = target.parse()?;
        self.request(move || {
            let mut catalog: Value =
                workspace::call("workspace.browse", &json!({"target":target}))?;
            catalog["target"] = json!(target);
            Ok(catalog)
        });
        Ok(())
    }
    fn import(&mut self, whole: bool) -> Result<()> {
        let row = self.rows.get(self.selected).context("Select a session")?;
        let mut params = json!({"target":row.target});
        if let Page::Catalog { data, .. } = &self.page {
            params["generation"] = data["generation"].clone();
        }
        if !whole {
            match &row.item {
                Item::Machine(_) => return self.act('b', String::new()),
                Item::Tab(id) => params["tab"] = json!(id),
                Item::Pane(id) => {
                    let local = &connection(&self.imports, &row.target)["panes"][id];
                    if local.is_string() {
                        workspace::call("pane.focus", &json!({"id":local}))?;
                        return Ok(());
                    }
                    params["pane"] = json!(id);
                }
                Item::Session => {}
            }
        }
        self.request(move || Ok(workspace::call("workspace.import", &params)?));
        Ok(())
    }
    fn request(&mut self, job: impl FnOnce() -> Result<Value> + Send + 'static) {
        let tx = self.events.clone().expect("component started");
        self.pending = true;
        self.message = "Connecting…".into();
        std::thread::spawn(move || {
            let _ = tx.send(job());
        });
    }
    fn act(&mut self, key: char, text: String) -> Result<()> {
        let row = self.rows.get(self.selected);
        let target = row.map(|r| r.target.clone()).unwrap_or_default();
        let host = target.split(':').next().unwrap().to_owned();
        let current = connection(&self.imports, &target);
        match key {
            'n' => return self.browse(text.trim().to_owned()),
            'i' => return self.import(false),
            'w' if matches!(self.page, Page::Catalog { .. }) => return self.import(true),
            'b' => match row.map(|r| &r.item) {
                Some(Item::Machine(_)) => self.sessions(host),
                Some(Item::Session) => return self.browse(target),
                Some(Item::Tab(id)) => {
                    self.open_tab(Some(id.clone()), 0);
                    self.rebuild()?;
                    return Ok(());
                }
                Some(Item::Pane(_)) => return self.import(false),
                None => return Ok(()),
            },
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
            'r' if current["connected"] != false => match &self.page {
                Page::Catalog { target, .. } => return self.browse(target.clone()),
                Page::Sessions { host, .. } => self.sessions(host.clone()),
                Page::Devices => {}
            },
            'd' | 'r'
                if !current.is_null() && matches!(row.map(|r| &r.item), Some(Item::Session)) =>
            {
                workspace::call(
                    if key == 'd' {
                        "workspace.disconnect"
                    } else {
                        "workspace.reconnect"
                    },
                    &json!({"target":target}),
                )?;
            }
            'c' if !current.is_null() => {
                workspace::call(
                    "workspace.clipboard",
                    &json!({"target":target,"enabled":current["clipboard"]!=true}),
                )?;
            }
            'C' => {
                ensure!(matches!(text.as_str(), "on" | "off"), "Enter on or off");
                workspace::call("workspace.clipboard", &json!({"enabled":text=="on"}))?;
                self.message = format!("Host clipboard {text}");
            }
            'f' | 's' if !current.is_null() => {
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
    fn sessions(&mut self, host: String) {
        self.request(move || Ok(json!({"host":host,"sessions":discovery::sessions(&host)?})));
    }
    fn key(&mut self, key: KeyCode) -> Result<()> {
        use KeyCode::*;
        if key == Esc {
            self.message.clear();
            if self.editing.take().is_none()
                && self.ticket.take().is_none()
                && !self.pending
                && !self.back()?
            {
                std::process::exit(0)
            }
            return Ok(());
        }
        if self.pending || self.ticket.is_some() {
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
        match key {
            Up | Char('k') => self.selected = self.selected.saturating_sub(1),
            Down | Char('j') => {
                self.selected = (self.selected + 1).min(self.rows.len().saturating_sub(1))
            }
            Enter | Right | Char('l') => self.act('b', String::new())?,
            Left | Char('h') => {
                self.back()?;
            }
            Char(c @ ('n' | '+' | 'f' | 's' | 'x' | 'g' | 'C')) => {
                let initial = match (&self.page, c) {
                    (Page::Sessions { host, .. }, 'n') => format!("{host}:"),
                    _ => String::new(),
                };
                self.editing = Some((c, initial))
            }
            Char(c) => self.act(c, String::new())?,
            _ => {}
        }
        Ok(())
    }
    fn complete(&mut self, result: Result<Value>) -> bool {
        self.pending = false;
        self.message = match result {
            Err(e) => e.to_string(),
            Ok(v) if v["invitation"].is_string() => {
                self.ticket = v["invitation"].as_str().map(String::from);
                String::new()
            }
            Ok(v) if v["sessions"].is_array() => {
                let host = v["host"].as_str().unwrap_or_default().to_owned();
                let names = v["sessions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|s| s.as_str().map(String::from))
                    .collect();
                if let Page::Sessions {
                    names: previous, ..
                } = &mut self.page
                {
                    *previous = names;
                } else {
                    self.enter(Page::Sessions { host, names });
                }
                String::new()
            }
            Ok(v) if v["tabs"].is_array() => {
                let target = v["target"].as_str().unwrap_or_default().to_owned();
                if let Page::Catalog {
                    target: old,
                    data,
                    tab,
                } = &mut self.page
                {
                    if *old != target
                        || data["generation"] != v["generation"]
                        || tab.as_ref().is_some_and(|id| {
                            !v["tabs"].as_array().unwrap().iter().any(|t| t["id"] == *id)
                        })
                    {
                        *tab = None;
                        self.selected = 0;
                    }
                    *old = target;
                    *data = v;
                } else {
                    self.enter(Page::Catalog {
                        target,
                        data: v,
                        tab: None,
                    });
                }
                String::new()
            }
            Ok(v) if v["panes"].is_number() => "Imported".into(),
            Ok(v) => v.as_str().unwrap_or("Done").into(),
        };
        let _ = self.refresh();
        true
    }
}
impl Component for Remotes {
    fn tick(&mut self) -> bool {
        if self.pending {
            return false;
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
                    if self.list.contains((m.column, m.row).into())
                        && !self.pending
                        && self.ticket.is_none()
                        && self.editing.is_none() =>
                {
                    let index = self.offset + usize::from(m.row - self.list.y);
                    if index >= self.rows.len() {
                        return false;
                    }
                    if self.selected != index {
                        self.selected = index;
                        return true;
                    }
                    KeyCode::Enter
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
        let current = self.rows.get(self.selected);
        let link = current
            .map(|r| connection(&self.imports, &r.target))
            .unwrap_or(&Value::Null);
        let hint = match current.map(|r| &r.item) {
            Some(Item::Machine(true)) => "↵ Sessions  x Revoke  g Grant port",
            Some(Item::Machine(false)) => "↵ Sessions",
            Some(Item::Session) if link["connected"] == false => "r Retry  d Disconnect",
            Some(Item::Session) if !link.is_null() => {
                "↵ Tabs  a Attach  d Disconnect  c Clipboard  f Forward  s Stop"
            }
            Some(Item::Session) => "↵ Tabs  i Import workspace  a Attach",
            Some(Item::Tab(_)) => "↵ Panes  i Import tab  w Import workspace",
            Some(Item::Pane(id)) if link["panes"][id].is_string() => {
                "↵ Focus pane  w Import workspace"
            }
            Some(Item::Pane(_)) => "↵ Import pane  w Import workspace",
            None => "",
        };
        let wrap = |text| {
            ratatui::widgets::Paragraph::new(text).wrap(ratatui::widgets::Wrap { trim: true })
        };
        let actions_text = wrap(hint);
        let help_text = wrap(match self.page {
            Page::Devices if cfg!(feature = "p2p") => {
                "n Browse  p Pair  + Join  C Host clipboard  Esc Close"
            }
            Page::Devices => "n Browse  C Host clipboard  Esc Close",
            Page::Sessions { .. } => "n New session  r Refresh  Esc Back",
            Page::Catalog { .. } => "a Attach  r Refresh  Esc Back",
        })
        .fg(MUTED);
        // A short split must always keep its current selection on screen.
        let actions_height = actions_text.line_count(area.width) as u16;
        let help_height = help_text.line_count(area.width) as u16;
        let compact = area.height < 4 + actions_height + help_height;
        let status_height = u16::from(
            area.height > 1 && (!compact || self.editing.is_some() || !self.message.is_empty()),
        );
        let action_rows = if compact {
            u16::from(area.height > 1 + status_height)
        } else {
            actions_height
        };
        let header_height = u16::from(!compact || area.height >= 5);
        let help_rows = if compact {
            u16::from(area.height >= 6)
        } else {
            help_height
        };
        let [header, list, status, actions, help] = Layout::vertical([
            Constraint::Length(header_height),
            Constraint::Fill(1),
            Constraint::Length(status_height),
            Constraint::Length(action_rows),
            Constraint::Length(help_rows),
        ])
        .areas(area);
        Line::from(format!(" {}", self.heading))
            .fg(MUTED)
            .render(header, buf);
        self.list = list;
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
            let label = if row.width < 18 {
                Line::from(r.label.as_str())
            } else {
                Line::from(format!(
                    " {} {}  ·  {}",
                    if active { "✦" } else { " " },
                    r.label,
                    r.detail
                ))
            };
            label.fg(if active { BLUE } else { TEXT }).render(row, buf);
        }
        if self.rows.is_empty() {
            Line::from(match self.page {
                Page::Devices => " n Browse host:session",
                Page::Sessions { .. } => " No sessions. Press n to start one.",
                Page::Catalog { .. } => " Empty. Press r to refresh.",
            })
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
                'n' => "Browse host:session",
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
            let prompt = format!(" {label} › {value}█");
            let shift = Line::from(prompt.as_str())
                .width()
                .saturating_sub(status.width as usize);
            ratatui::widgets::Paragraph::new(prompt)
                .scroll((0, shift as u16))
                .fg(BLUE)
                .render(status, buf);
        } else {
            Line::from(format!(" {}", self.message))
                .fg(BLUE)
                .render(status, buf);
        }
        if compact {
            let short = match current.map(|r| &r.item) {
                Some(Item::Tab(_)) if area.width < 22 => "i Import",
                Some(Item::Tab(_)) => "↵ Panes  i Import tab",
                Some(_) => hint.split("  ").next().unwrap_or_default(),
                None => "n Browse",
            };
            Line::from(short).render(actions, buf);
        } else {
            actions_text.render(actions, buf);
        }
        help_text.render(help, buf);
    }
}
