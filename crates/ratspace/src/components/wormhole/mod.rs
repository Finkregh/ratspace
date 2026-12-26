//! Route a reviewed payload between connected panes.
mod route;
mod view;

use super::{
    DIFF, FILE, SCREENSHOT, TEXT_INPUT,
    automation::{CHANGED, ERRORS, LATEST},
};
use anyhow::{Context, Result, ensure};
use ratspace_component::{EventSender, prelude::*};
use route::Route;
use serde_json::json;
use std::time::Duration;

const FRAMES: u8 = 28;

struct Wormhole {
    links: Vec<workspace::Input>,
    route: Route,
    items: Vec<String>,
    index: usize,
    auto: bool,
    auto_paste: bool,
    note: String,
    flight: Option<u8>,
    frames: EventSender<u8>,
}

pub(super) fn run() -> Result<()> {
    ratspace_component::run_with_events(
        |frames| {
            let mut pane = Wormhole {
                links: vec![],
                route: Route::default(),
                items: vec![],
                index: 0,
                auto: false,
                auto_paste: std::env::var("RATSPACE_WORMHOLE_AUTO_PASTE").as_deref() == Ok("true"),
                note: String::new(),
                flight: None,
                frames,
            };
            pane.sync(false, false);
            pane
        },
        |pane, frame| {
            pane.flight = (frame < FRAMES).then_some(frame);
            true
        },
    )?;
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

    fn sync(&mut self, source: bool, target: bool) -> bool {
        let Ok(links) = workspace::inputs() else {
            self.auto = false;
            self.note = "Could not read connections".into();
            self.route = Route::default();
            self.items.clear();
            return true;
        };
        let old = self.route.clone();
        self.route.reconcile(&links, source, target);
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
        self.sync(false, false);
        ensure!(
            self.route == route,
            "Connection changed. Check the destination"
        );
        let from = route.from.context("Connect a source")?;
        let to = route.to.context("Connect a destination")?;
        let item = self.items.get(self.index).context("Waiting for input")?;
        self.note = if let Some(app) = &to.app {
            let mut params = json!({"id":app,"pane":to.pane});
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
                &json!({"id":to.pane,"text":item,"paste":true,"visible":true}),
            )?;
            format!("Pasted in {}", self.title(&to.pane))
        };
        self.animate();
        Ok(())
    }

    fn animate(&mut self) {
        if self.flight.is_some() {
            return;
        }
        self.flight = Some(0);
        let frames = self.frames.clone();
        // One short-lived clock, asleep between frames. The component has
        // no animation timer when idle.
        std::thread::spawn(move || {
            for frame in 1..=FRAMES {
                std::thread::sleep(Duration::from_millis(40));
                if !frames.send(frame) {
                    break;
                }
            }
        });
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
        let changed = self.sync(false, false);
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
            self.note = "Multiple files · ← → choose".into();
        }
        true
    }

    fn disconnected(&mut self, _: &str) -> bool {
        self.auto = false;
        self.sync(false, false);
        true
    }

    fn tick(&mut self) -> bool {
        self.sync(false, false)
    }

    fn event(&mut self, event: Event) -> bool {
        let Event::Key(key) = event else { return false };
        if key.kind != crossterm::event::KeyEventKind::Press {
            return false;
        }
        match key.code {
            KeyCode::Char('s') => {
                self.sync(true, false);
            }
            KeyCode::Tab => {
                self.sync(false, true);
            }
            KeyCode::Enter => self.try_send(true),
            KeyCode::Char('p') if self.route.to.as_ref().is_some_and(|t| t.app.is_some()) => {
                self.auto_paste = !self.auto_paste;
                self.note.clear();
            }
            KeyCode::Char('r') => {
                self.sync(false, false);
                if let Err(e) = self.screen() {
                    self.note = e.to_string();
                }
            }
            KeyCode::Left | KeyCode::Right if !self.items.is_empty() => {
                let n = self.items.len();
                self.index = (self.index + if key.code == KeyCode::Left { n - 1 } else { 1 }) % n;
                self.note.clear();
            }
            KeyCode::Char('a') => {
                self.sync(false, false);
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
