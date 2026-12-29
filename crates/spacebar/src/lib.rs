//! Spacebar, a Wayland layer-shell panel. Only the workspace adapter speaks Ratspace.
mod config;
mod draw;
pub mod i3bar;
mod panel;
mod system;
mod volume;
mod workspace;

use anyhow::{Context, Result};
pub use config::{Position, Settings, rgb};
use serde_json::Value;
use std::{
    collections::HashMap,
    io::BufRead,
    path::PathBuf,
    time::{Duration, Instant},
};
use workspace::Workspace;

#[derive(Debug, Clone, PartialEq, Default)]
enum Action {
    #[default]
    None,
    Api(&'static str, Value),
    Command(String),
    Status(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tone {
    Normal,
    Muted,
    Accent,
    Success,
    Warning,
    Color([u8; 3]),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct BatteryMeter {
    column: u16,
    percent: u8,
}

#[derive(Debug, Clone, PartialEq)]
struct Tile {
    bounds: [f64; 4],
    tone: Tone,
}

#[derive(Debug, Clone, PartialEq)]
struct Item {
    text: String,
    tone: Tone,
    selected: bool,
    tiles: Vec<Tile>,
    action: Action,
    progress: Option<u8>,
    battery: Option<BatteryMeter>,
    marker: Option<Tone>,
    recent_output: bool,
    limit: u16,
}

impl Item {
    fn new(text: impl AsRef<str>, tone: Tone) -> Self {
        Self {
            text: text
                .as_ref()
                .chars()
                .filter(|c| !c.is_control())
                .take(512)
                .collect(),
            tone,
            selected: false,
            tiles: vec![],
            action: Action::None,
            progress: None,
            battery: None,
            marker: None,
            recent_output: false,
            limit: 40,
        }
    }

    fn click(mut self, action: Action) -> Self {
        self.action = action;
        self
    }
}

/// Small event-driven updates from the session host to its bundled panel.
#[derive(Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct PanelState<S = String> {
    pub leader: bool,
    pub notice: Option<S>,
    #[serde(default)]
    pub output: Vec<u64>,
}

enum Update {
    Module(String, Option<Item>),
    Workspace(Value),
    Panel(PanelState),
    Exit,
}

#[derive(Default)]
struct Model {
    workspace: Workspace,
    modules: HashMap<String, Vec<Item>>,
    panel: PanelState,
    finished: Option<Instant>,
    hide_finished: bool,
}

impl Model {
    fn update(&mut self, update: Update, settings: &Settings) {
        match update {
            Update::Workspace(data) => {
                let next = Workspace::from_snapshot(&data, settings);
                if self.workspace.modules.get("activity") != next.modules.get("activity") {
                    self.hide_finished = false;
                    self.finished = next
                        .modules
                        .get("activity")
                        .and_then(|v| v.first())
                        .filter(|i| i.tone == Tone::Success)
                        .map(|_| Instant::now() + Duration::from_secs(4));
                }
                self.workspace = next;
            }
            Update::Module(name, item) => {
                self.modules.insert(name, item.into_iter().collect());
            }
            Update::Panel(state) => self.panel = state,
            Update::Exit => {}
        }
    }

    fn items(&self, names: &[String]) -> Vec<Item> {
        names
            .iter()
            .filter(|name| name.as_str() != "activity" || !self.hide_finished)
            .filter_map(|name| {
                self.workspace
                    .modules
                    .get(name)
                    .or_else(|| self.modules.get(name))
            })
            .flatten()
            .filter(|item| !item.text.is_empty())
            .cloned()
            .map(|mut item| {
                if !self.panel.output.is_empty()
                    && !item.selected
                    && item.marker.is_none()
                    && let Action::Api("tab.focus", params) = &item.action
                    && let Some(id) = params["id"]
                        .as_str()
                        .and_then(|s| s.strip_prefix("tab-"))
                        .and_then(|s| s.parse::<u64>().ok())
                {
                    item.recent_output = self.panel.output.contains(&id);
                }
                item
            })
            .collect()
    }
}

/// A bundled client receives its validated settings once and then one
/// state change per line. EOF stops it if its session host disappears.
pub fn bundled() -> Result<()> {
    bundled_with(|_| None)
}

type SummaryProvider = Box<dyn FnMut(&str) -> Option<String> + Send>;

/// Supply workspace totals for explicitly pinned monitors. Runs on the
/// system sampler thread, never during Wayland dispatch or bar rendering.
pub fn bundled_with(provider: impl FnMut(&str) -> Option<String> + Send + 'static) -> Result<()> {
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    let (settings, exclusive): (Settings, bool) = serde_json::from_str(&line)?;
    settings.validate()?;
    panel::run(settings, exclusive, Some(Box::new(provider)))
}

pub fn standalone() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut file = None;
    let mut integrated = true;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--config" | "-c") => {
                file = Some(PathBuf::from(args.next().context("missing config file")?))
            }
            Some("--no-ratspace") => integrated = false,
            Some("--help" | "-h") => {
                println!(
                    "Spacebar • A Wayland status bar\n\nUsage: spacebar [--config FILE] [--no-ratspace]\n\nDefault config: ~/.config/spacebar/config.toml"
                );
                return Ok(());
            }
            Some("--version" | "-V") => {
                println!("spacebar {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            _ => anyhow::bail!("unknown option {arg:?}"),
        }
    }
    let mut settings = if let Some(path) = file {
        anyhow::ensure!(path.is_file(), "missing config {}", path.display());
        Settings::from_path(Some(&path), toml::Table::new())?
    } else {
        Settings::load(toml::Table::new())?
    };
    settings.integration &= integrated;
    panel::run(settings, true, None)
}
