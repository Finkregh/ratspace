//! Route a reviewed payload between connected panes.
mod route;
mod view;

use super::{
    DIFF, FILE, SCREENSHOT, TEXT_INPUT,
    automation::{CHANGED, ERRORS, LATEST},
};
use anyhow::{Context, Result, ensure};
use ratspace_component::prelude::*;
use route::Route;
use serde_json::json;

#[derive(serde::Deserialize)]
struct Connections {
    inputs: Vec<workspace::Input>,
    destination: Option<String>,
}

fn connections() -> Result<Connections> {
    let id = std::env::var("RATSPACE_PANE")?;
    let data = workspace::call("component.inputs", &json!({"id": id, "route": true}))?;
    Ok(serde_json::from_value(data)?)
}

struct Wormhole {
    links: Vec<workspace::Input>,
    route: Route,
    items: Vec<String>,
    index: usize,
    auto: bool,
    auto_paste: bool,
    note: String,
    picker: usize,
}

pub(super) fn run() -> Result<()> {
    let mut pane = Wormhole {
        links: vec![],
        route: Route::default(),
        index: 0,
        items: vec![],
        auto: false,
        auto_paste: std::env::var("RATSPACE_WORMHOLE_AUTO_PASTE").as_deref() == Ok("true"),
        note: String::new(),
        picker: 1,
    };
    pane.sync(0, 0);
    ratspace_component::run(pane)?;
    Ok(())
}

impl Wormhole {
    fn title(&self, id: &str) -> &str {
        self.links
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.title.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("Terminal")
    }

    fn sync(&mut self, source: isize, target: isize) -> bool {
        let Ok(Connections {
            inputs: links,
            destination,
        }) = connections()
        else {
            self.auto = false;
            self.note = "Could not read connections".into();
            self.route = Route::default();
            self.items.clear();
            return true;
        };
        let old = self.route.clone();
        self.route
            .reconcile(&links, source, target, destination.as_deref());
        let selected = self.route.to.as_ref().map(|to| to.pane.as_str());
        if selected != destination.as_deref() {
            let _ = workspace::publish(&json!({"destination": selected}));
        }
        let renamed = links
            .iter()
            .zip(&self.links)
            .any(|(a, b)| a.title != b.title);
        self.links = links;
        if old == self.route {
            return renamed;
        }
        self.auto = false;
        self.note.clear();
        if old.from != self.route.from {
            self.index = 0;
            self.items.clear();
            if let Some(from) = &self.route.from {
                if from.port == "screen" {
                    if let Err(e) = self.screen() {
                        self.note = e.to_string();
                    }
                } else if let Some(value) = self
                    .links
                    .iter()
                    .find(|i| i.id == from.pane)
                    .and_then(|i| i.state.get(&from.port))
                {
                    self.items = from.values(value);
                    if self.items.len() > 1 {
                        self.picker = 0;
                    }
                }
            }
        }
        true
    }

    fn screen(&mut self) -> Result<()> {
        let from = self.route.from.as_ref().context("Connect a source")?;
        ensure!(from.port == "screen", "This source updates automatically");
        self.items.clear();
        let data = workspace::call(
            "pane.capture",
            &json!({"id":from.pane,"visible":true,"selection":true}),
        )?;
        self.items = from.values(&data["text"]);
        self.note.clear();
        Ok(())
    }

    fn send(&mut self, manual: bool) -> Result<()> {
        // Recheck the exact route before writing. Never follow a closed app
        // down to its underlying shell, or silently pick another destination.
        let route = self.route.clone();
        self.sync(0, 0);
        ensure!(
            self.route == route,
            "Connection changed. Check the destination"
        );
        let from = route.from.context("Connect a source")?;
        let to = route.to.context("Connect a destination")?;
        let item = self.items.get(self.index).context("Waiting for input")?;
        let origin = std::env::var("RATSPACE_PANE").ok();
        self.note = if let Some(app) = &to.app {
            let mut params = json!({"id":app,"pane":to.pane,"wormhole":origin});
            params[if from.file() { "path" } else { "text" }] = json!(item);
            if self.auto_paste {
                params["auto_paste"] = json!(true);
                if manual {
                    params["focus_from"] = json!(std::env::var("RATSPACE_PANE")?);
                }
            }
            let result = workspace::call("app.stage", &params)?;
            if result["paste_requested"] == true {
                format!("Sent Ctrl+V to {}", self.title(&to.pane))
            } else {
                format!("Ctrl+V in {}", self.title(&to.pane))
            }
        } else {
            workspace::call(
                "pane.send",
                &json!({"id":to.pane,"wormhole":origin,"text":item,"paste":true,"visible":true}),
            )?;
            format!("Pasted in {}", self.title(&to.pane))
        };
        Ok(())
    }

    fn try_send(&mut self, manual: bool) {
        if let Err(e) = self.send(manual) {
            self.auto = false;
            self.note = e.to_string();
        }
    }
}

impl Component for Wormhole {
    fn ports(&self) -> Ports {
        Ports::new()
            .input(CHANGED)
            .input(FILE)
            .input(SCREENSHOT)
            .input(DIFF)
            .input(LATEST)
            .input(ERRORS)
            .input(TEXT_INPUT)
            .input(Port::<String>::state("prompt"))
            .input(PROGRAM_COMPLETED)
    }

    fn message(&mut self, msg: &PortMessage) -> bool {
        let changed = self.sync(0, 0);
        let Some(from) = &self.route.from else {
            return changed;
        };
        if msg.source != from.pane {
            return changed;
        }
        if from.port == "screen" && msg.port.name == PROGRAM_COMPLETED.name() {
            if let Err(e) = self.screen() {
                self.auto = false;
                self.note = e.to_string();
                return true;
            }
        } else if msg.port.name == from.port {
            self.items = from.values(&msg.data);
            if self.items.len() <= 1 && self.picker == 0 {
                self.picker = 1;
            }
            self.index = 0;
            self.note.clear();
        } else {
            return changed;
        }
        if self.auto && self.items.len() == 1 {
            self.try_send(false);
        }
        if self.items.len() > 1 {
            self.auto = false;
            self.picker = 0;
            self.note = "Multiple files · ← → choose".into();
        }
        true
    }

    fn disconnected(&mut self, _: &str) -> bool {
        self.auto = false;
        self.sync(0, 0);
        true
    }

    fn tick(&mut self) -> bool {
        self.sync(0, 0)
    }

    fn event(&mut self, event: Event) -> bool {
        let Event::Key(key) = event else { return false };
        if key.kind != crossterm::event::KeyEventKind::Press {
            return false;
        }
        match key.code {
            KeyCode::Char('s') => {
                self.picker = 1;
                self.sync(1, 0);
            }
            KeyCode::Tab => {
                self.picker = 2;
                self.sync(0, 1);
            }
            KeyCode::Enter => self.try_send(true),
            KeyCode::Char('p') if self.route.to.as_ref().is_some_and(|t| t.app.is_some()) => {
                self.auto_paste = !self.auto_paste;
                self.note.clear();
            }
            KeyCode::Char('r') => {
                self.sync(0, 0);
                if let Err(e) = self.screen() {
                    self.note = e.to_string();
                }
            }
            KeyCode::Up | KeyCode::Down => {
                self.picker = if self.items.len() > 1 {
                    (self.picker + if key.code == KeyCode::Down { 1 } else { 2 }) % 3
                } else if self.picker == 1 {
                    2
                } else {
                    1
                };
            }
            KeyCode::Left | KeyCode::Right if self.picker != 0 => {
                let step = if key.code == KeyCode::Left { -1 } else { 1 };
                if self.picker == 1 {
                    self.sync(step, 0);
                } else {
                    self.sync(0, step);
                }
            }
            KeyCode::Left | KeyCode::Right if !self.items.is_empty() => {
                let n = self.items.len();
                self.index = (self.index + if key.code == KeyCode::Left { n - 1 } else { 1 }) % n;
                self.note.clear();
            }
            KeyCode::Char('a') => {
                self.sync(0, 0);
                if self.route.from.is_some() && self.route.to.is_some() {
                    self.auto = !self.auto;
                    self.note.clear();
                }
            }
            KeyCode::Esc => {
                self.auto = false;
                self.note.clear();
            }
            _ => return false,
        }
        true
    }

    fn render(&mut self, buf: &mut Buffer) {
        view::render(self, buf);
    }
}
