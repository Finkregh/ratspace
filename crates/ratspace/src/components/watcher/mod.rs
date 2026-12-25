//! An editor save can involve several renames. Emit a single batch per burst.
mod watch;
use super::{
    automation::{CHANGED, ROOT, directory, status},
    monitor::{BLUE, GREEN, MUTED, PANEL, TEXT},
};
use ratspace_component::{EventSender, prelude::*};
use std::{collections::VecDeque, path::PathBuf};

enum Wake {
    Ready,
    CheckDirectory,
    Saved(Vec<PathBuf>),
    Failed(String),
}
struct Watcher {
    events: EventSender<(u64, Wake)>,
    generation: u64,
    watch: Option<watch::Handle>,
    root: PathBuf,
    pattern: String,
    history: VecDeque<String>,
    message: String,
}
pub(super) fn run() -> anyhow::Result<()> {
    let root = directory().unwrap_or(std::env::current_dir()?);
    ratspace_component::run_with_events(
        |events| Watcher {
            root,
            events,
            watch: None,
            generation: 0,
            pattern: String::new(),
            history: VecDeque::new(),
            message: "Enter a pattern or leave blank for all files".into(),
        },
        Watcher::wake,
    )?;
    Ok(())
}
impl Watcher {
    fn follow_directory(&mut self) -> bool {
        if let Some(root) = directory()
            && root != self.root
        {
            self.root = root;
            self.history.clear();
            if self.watch.is_some() {
                self.start()
            }
            return true;
        }
        false
    }
    fn start(&mut self) {
        self.generation += 1;
        self.watch = None;
        match watch::start(
            self.root.clone(),
            &self.pattern,
            self.generation,
            self.events.clone(),
        ) {
            Ok(handle) => {
                self.watch = Some(handle);
                self.message = "Scanning...".into()
            }
            Err(e) => self.message = e.to_string(),
        }
    }
    fn wake(&mut self, (generation, event): (u64, Wake)) -> bool {
        if generation != self.generation || self.watch.is_none() {
            return false;
        }
        if matches!(event, Wake::CheckDirectory | Wake::Saved(_)) && self.follow_directory() {
            return true;
        }
        match event {
            Wake::CheckDirectory => return false,
            Wake::Ready => {
                self.message = match ROOT.send(&self.root.to_string_lossy().into_owned()) {
                    Ok(_) => {
                        status("Watcher", "clear", "");
                        "Watching".into()
                    }
                    Err(e) => e.to_string(),
                }
            }
            Wake::Saved(paths) => {
                let mut changed = Vec::new();
                let mut bytes = 2;
                for path in &paths {
                    let rel = path
                        .strip_prefix(&self.root)
                        .unwrap_or(path)
                        .to_string_lossy();
                    self.history.push_front(rel.replace(char::is_control, " "));
                    self.history.truncate(40);
                    let path = path.to_string_lossy();
                    bytes += serde_json::to_string(&path).map_or(8192, |s| s.len() + 1);
                    if bytes <= 8100 {
                        changed.push(path);
                    }
                }
                self.message = match CHANGED.send(&serde_json::json!(changed)) {
                    Ok(receipt) if receipt.dropped > 0 => {
                        "Watching · a subscriber missed this save".into()
                    }
                    Ok(_) if paths.len() != changed.len() || paths.len() == 128 => {
                        "Watching · large batch truncated".into()
                    }
                    Ok(_) => format!("Watching · {} changed", paths.len()),
                    Err(e) => e.to_string(),
                };
                if let Some(file) = self.history.front() {
                    status(
                        "Watcher",
                        "done",
                        &format!("{file} · {} changed", paths.len()),
                    );
                }
            }
            Wake::Failed(e) => {
                status("Watcher", "error", &e);
                self.watch = None;
                self.message = e
            }
        }
        true
    }
}
impl Component for Watcher {
    fn ports(&self) -> Ports {
        Ports::new().output(ROOT).output(CHANGED)
    }
    fn tick(&mut self) -> bool {
        self.watch.is_none() && self.follow_directory()
    }
    fn event(&mut self, event: Event) -> bool {
        let Event::Key(key) = event else { return false };
        if key.kind == crossterm::event::KeyEventKind::Release {
            return false;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Enter if self.watch.is_some() => {
                self.watch = None;
                status("Watcher", "clear", "");
                self.message = "Paused · edit the pattern".into();
            }
            KeyCode::Enter => {
                self.tick();
                self.start()
            }
            _ if self.watch.is_some() => return false,
            KeyCode::Backspace => {
                self.pattern.pop();
            }
            KeyCode::Tab => self.pattern = "**/*.rs".into(),
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.pattern.clear()
            }
            KeyCode::Char(c) if self.pattern.len() < 512 => self.pattern.push(c),
            _ => return false,
        }
        true
    }
    fn render(&mut self, buf: &mut Buffer) {
        let area = buf.area;
        buf.set_style(area, Style::default().bg(PANEL).fg(TEXT));
        let [title, pattern, state, body, keys] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(area);
        Line::from(format!(" {}", self.root.display()))
            .fg(MUTED)
            .render(title, buf);
        Line::from(format!(
            " {}{}",
            if self.pattern.is_empty() {
                "**/*"
            } else {
                &self.pattern
            },
            if self.watch.is_none() { "▏" } else { "" }
        ))
        .fg(BLUE)
        .bold()
        .render(pattern, buf);
        Line::from(format!(" {}", self.message))
            .fg(GREEN)
            .render(state, buf);
        Paragraph::new(
            self.history
                .iter()
                .map(|s| Line::from(format!(" {s}")))
                .collect::<Vec<_>>(),
        )
        .render(body, buf);
        Line::from(if self.watch.is_some() {
            " ↵ pause and edit"
        } else {
            " ↵ watch   tab Rust files   ctrl+u clear   ! exclude"
        })
        .fg(MUTED)
        .render(keys, buf);
    }
}
