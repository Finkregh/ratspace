//! Native components bundled with Ratspace.
mod activity;
mod artifacts;
mod automation;
mod compare;
mod costs;
mod explorer;
mod images;
mod monitor;
mod picker;
mod ports;
mod preview;
mod processes;
mod prompt_builder;
mod runner;
mod sessions;
mod watcher;
mod window_capture;
mod worktrees;

use clap::ValueEnum;
pub(crate) use monitor::PANEL;
use ratspace_component::{ports::Port, workspace::Scope};

const DIFF: Port<String> = Port::state("diff");
const TEXT_INPUT: Port<String> = Port::state("text");
const SCREENSHOT: Port<String> = Port::state("screenshot");

/// An absolute path, or the empty string when the selection is a directory.
const FILE: Port<String> = Port::state("file");
const REFRESH: Port<()> = Port::signal("refresh");

#[derive(Clone, Copy)]
pub(crate) struct Launch<'a> {
    pub name: &'a str,
    pub confirm: bool,
    pub scope: Scope,
    pub file: Option<&'a str>,
}

impl Launch<'_> {
    /// A pane can outlive its directory or lose access to /proc/<pid>/cwd.
    /// Only bundled components may fall back to another working directory.
    pub(crate) fn directory(
        &self,
        cwd: Option<std::path::PathBuf>,
    ) -> anyhow::Result<std::path::PathBuf> {
        if let Some(cwd) = cwd {
            return Ok(cwd);
        }
        if Builtin::recognizes(self.name)
            && let Some(home) = dirs::home_dir().filter(|path| path.is_dir())
        {
            return Ok(home);
        }
        anyhow::bail!("cannot determine source pane directory")
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Builtin {
    /// Browse files and Git changes
    Explorer,
    /// Compare Git changes, files, text and screenshots
    Diff,
    /// Run commands manually, on a timer or on file changes
    Runner,
    /// Watch files and trigger connected tools on save
    Watcher,
    /// Review approvals, attention requests and progress
    Activity,
    /// Compose a prompt from files, terminal output and screenshots
    PromptBuilder,
    /// Capture a window, terminal or region as a PNG
    WindowCapture,
    /// Inspect sockets and local services
    Ports,
    /// Inspect processes, memory and open ports
    Processes,
    /// Preview documents, patches and images
    Preview,
    /// Find recent files and open a preview
    Artifacts,
    /// Open a shell in a Git worktree
    Worktrees,
    /// Track agent spend and token usage
    Costs,
    /// Switch between local sessions or create one
    Sessions,
    /// Choose a component for this pane
    Picker,
}

impl Builtin {
    pub fn catalog() -> Vec<serde_json::Value> {
        Self::value_variants()
            .iter()
            .filter_map(|v| v.to_possible_value())
            .map(|value| {
                serde_json::json!({
                    "name": value.get_name(),
                    "description": value.get_help().map(ToString::to_string)
                })
            })
            .collect()
    }

    pub fn recognizes(name: &str) -> bool {
        Self::from_str(name, false).is_ok()
    }

    pub fn run(self) -> anyhow::Result<()> {
        match self {
            Self::Runner => runner::run(),
            Self::Watcher => watcher::run(),
            Self::PromptBuilder => prompt_builder::run(),
            Self::WindowCapture => window_capture::run(),
            Self::Processes => monitor::system(false),
            Self::Preview => preview::run(),
            Self::Artifacts => monitor::project("No recent files", artifacts::rows, preview::open),
            Self::Worktrees => monitor::project("No worktrees", worktrees::rows, worktrees::open),
            Self::Costs => monitor::costs(),
            Self::Sessions => sessions::run(),
            Self::Picker => picker::run(),
            Self::Explorer => explorer::run(),
            Self::Diff => compare::run(),
            Self::Activity => monitor::activity(),
            Self::Ports => monitor::system(true),
        }
    }
}

/// Reserve the last column only when content actually overflows.
pub(crate) fn scrollbar(
    buf: &mut ratspace_component::prelude::Buffer,
    area: ratspace_component::prelude::Rect,
    total: usize,
    visible: usize,
    offset: usize,
) {
    if area.is_empty() || total <= visible || visible == 0 {
        return;
    }
    let height = usize::from(area.height);
    let thumb = (height * visible / total).max(1);
    let top = (height - thumb) * offset.min(total - visible) / (total - visible);
    for (i, row) in area.rows().enumerate() {
        let active = (top..top + thumb).contains(&i);
        buf[(row.right() - 1, row.y)]
            .set_symbol(if active { "┃" } else { "│" })
            .set_fg(if active {
                monitor::BLUE
            } else {
                monitor::MUTED
            });
    }
}
