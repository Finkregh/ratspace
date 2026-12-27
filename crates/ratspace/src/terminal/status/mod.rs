//! Program status records belong to the PTY, independent of screen, tab and focus.
mod osc;
pub(super) use osc::REPLY;

use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

const MAX_RECORDS: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub(crate) enum State {
    Idle,
    Working,
    Blocked,
    Done,
    Error,
    Clear,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Permission,
    Question,
    Auth,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, clap::Args)]
#[serde(deny_unknown_fields)]
pub(crate) struct Report {
    pub state: State,
    /// Single-line description of the current status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Record path within the pane, e.g. build/tests. Defaults to the root.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Progress percentage for working or blocked programs.
    #[arg(long, value_parser = clap::value_parser!(u8).range(0..=100))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<u8>,
    /// What a blocked program is waiting for.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    /// Program identifier.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    /// Program session identifier, independent of the desktop session.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    // Only the local workspace API can set a resume recipe. Never forward argv
    // through status events, component connections or terminal escape sequences.
    #[arg(skip)]
    #[serde(skip)]
    pub resume: Vec<String>,
    /// Short display label.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

fn valid_id(id: &str) -> bool {
    id.len() <= 128
        && id
            .split('/')
            .enumerate()
            .all(|(i, part)| i < 8 && segment(part))
}

fn segment(value: &str) -> bool {
    (1..=32).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
}

impl Report {
    fn new(state: State) -> Self {
        Self {
            state,
            id: None,
            kind: None,
            progress: None,
            app: None,
            title: None,
            session_id: None,
            resume: Vec::new(),
            message: None,
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if self.id.as_deref().is_some_and(|id| !valid_id(id)) {
            return Err("invalid status record id");
        }
        if self.session_id.as_ref().is_some_and(|id| {
            id.trim().is_empty() || id.len() > 256 || id.contains(char::is_control)
        }) {
            return Err("invalid program session id");
        }
        if !self.resume.is_empty()
            && (self.session_id.is_none()
                || self.state == State::Clear
                || self.resume[0].trim().is_empty()
                || self.resume.iter().any(|arg| arg.contains(char::is_control))
                || self.resume.iter().map(|arg| arg.len() + 1).sum::<usize>() > 4096)
        {
            return Err(
                "resume requires a program session id and a valid command up to 4096 bytes",
            );
        }
        if self.app.as_deref().is_some_and(|app| !segment(app)) {
            return Err("invalid status app");
        }
        if let Some(progress) = self.progress
            && (progress > 100 || !matches!(self.state, State::Working | State::Blocked))
        {
            return Err("progress must be 0..100 and requires working or blocked");
        }
        if self.kind.is_some() && self.state != State::Blocked {
            return Err("kind requires blocked");
        }
        for (text, limit) in [(&self.title, 192), (&self.message, 2048)] {
            if let Some(text) = text
                && (text.len() > limit || text.contains(char::is_control))
            {
                return Err("status text exceeds its limit or contains control characters");
            }
        }
        Ok(())
    }

    pub fn label(&self) -> &'static str {
        match self.state {
            State::Blocked => match self.kind {
                Some(Kind::Permission) => "Permission",
                Some(Kind::Question) => "Question",
                Some(Kind::Auth) => "Sign in",
                None => "Blocked",
            },
            State::Error => "Error",
            State::Done => "Done",
            State::Working => "Working",
            State::Idle => "Idle",
            State::Clear => "Clear",
        }
    }

    pub fn priority(&self) -> u8 {
        match self.state {
            State::Blocked if self.kind == Some(Kind::Permission) => 5,
            State::Blocked => 4,
            State::Error => 3,
            State::Working => 2,
            State::Done => 1,
            State::Idle | State::Clear => 0,
        }
    }
}

#[derive(Default)]
pub(crate) struct Statuses {
    // Update order also supplies a stable tie break and bounded eviction.
    records: Vec<Report>,
    // Recompute only when records change, never during rendering or ordinary PTY output.
    indicator: Option<usize>,
    approval: Option<Report>,
    visited: u64,
    signals: Vec<Report>,
    // Pending journal entry, true for a removal, false for the newest record.
    change: Option<bool>,
    rich: bool,
    scanner: osc::Scanner,
}

impl Statuses {
    /// Resolve inherited app names once per snapshot, without copying report text.
    pub fn records(&self) -> impl Iterator<Item = (&Report, Option<&str>)> {
        let mut apps = None;
        self.records.iter().map(move |report| {
            if report.app.is_some() || report.id.is_none() {
                return (report, None);
            }
            // Only panes with child records need a parent lookup table.
            let apps = apps.get_or_insert_with(|| {
                self.records
                    .iter()
                    .filter_map(|r| Some((r.id.as_deref(), r.app.as_deref()?)))
                    .collect::<FxHashMap<_, _>>()
            });
            let mut path = report.id.as_deref();
            while let Some(id) = path {
                path = id.rsplit_once('/').map(|(prefix, _)| prefix);
                if let Some(&app) = apps.get(&path) {
                    return (report, Some(app));
                }
            }
            (report, None)
        })
    }

    pub fn indicator(&self) -> Option<&Report> {
        self.approval
            .as_ref()
            .or_else(|| self.indicator.map(|index| &self.records[index]))
    }

    pub fn set_approval(&mut self, question: Option<&str>) {
        self.approval = question.map(|question| {
            let mut report = Report::new(State::Blocked);
            report.kind = Some(Kind::Permission);
            report.message = Some(question.into());
            self.visited = 0;
            self.signals.push(report.clone());
            report
        });
    }

    pub fn current(&self) -> Option<&Report> {
        self.indicator().or_else(|| self.records.last())
    }

    pub fn changed(&self) -> bool {
        self.change.is_some()
    }

    pub fn attention(&self) -> Option<&Report> {
        self.approval.as_ref().or_else(|| {
            self.records
                .iter()
                .filter(|r| {
                    r.state == State::Blocked
                        || (self.visited == 0 && matches!(r.state, State::Error | State::Done))
                })
                .max_by_key(|r| r.priority())
        })
    }

    pub fn attention_order(&self) -> Option<(u64, std::cmp::Reverse<u8>)> {
        Some((
            self.visited,
            std::cmp::Reverse(self.attention()?.priority()),
        ))
    }

    pub fn visit(&mut self, sequence: u64) {
        self.visited = sequence;
    }

    pub fn resume(&self) -> Option<&[String]> {
        self.records
            .iter()
            .rev()
            .find(|r| !r.resume.is_empty())
            .map(|r| r.resume.as_slice())
    }

    pub fn signals(&mut self) -> Vec<Report> {
        std::mem::take(&mut self.signals)
    }

    pub fn snapshot(&self) -> Vec<serde_json::Value> {
        self.records()
            .map(|(report, inherited_app)| {
                let mut record = serde_json::json!(report);
                if let Some(app) = inherited_app {
                    record["app"] = serde_json::json!(app);
                }
                record
            })
            .collect()
    }

    /// Coalesce bursts of OSC progress updates within a single PTY read.
    pub fn take_change(&mut self) -> Option<(State, &str)> {
        if self.change.take()? {
            return Some((State::Clear, ""));
        }
        let r = self.records.last()?;
        Some((
            r.state,
            r.message
                .as_deref()
                .or(r.title.as_deref())
                .or(r.id.as_deref())
                .unwrap_or_default(),
        ))
    }

    fn update_indicator(&mut self) {
        self.indicator = self
            .records
            .iter()
            .enumerate()
            .filter(|(_, report)| report.priority() > 0)
            .max_by_key(|(_, report)| report.priority())
            .map(|(index, _)| index);
    }

    fn retain(&mut self, keep: impl FnMut(&Report) -> bool) -> bool {
        let before = self.records.len();
        self.records.retain(keep);
        if self.records.len() == before {
            return false;
        }
        self.change = Some(true);
        self.update_indicator();
        true
    }

    pub fn report(&mut self, report: Report) -> bool {
        // Explicitly clearing the entire pane also restores legacy progress
        // for the next command. OSC 7501 itself takes precedence until RIS.
        if report.state != State::Clear {
            self.rich = true;
        } else if report.id.is_none() {
            self.rich = false;
        }
        self.apply(report)
    }

    fn apply(&mut self, mut report: Report) -> bool {
        if report.state == State::Clear {
            let Some(id) = report.id else {
                return self.retain(|_| false);
            };
            return self.retain(|r| {
                !r.id
                    .as_deref()
                    .and_then(|path| path.strip_prefix(&id))
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            });
        }
        let index = self.records.iter().position(|r| r.id == report.id);
        let previous = index.map(|i| &self.records[i]);
        if let Some(old) = previous
            && report.session_id == old.session_id
            && report.resume.is_empty()
        {
            report.resume.clone_from(&old.resume);
        }
        if previous == Some(&report) {
            return false;
        }
        if matches!(report.state, State::Blocked | State::Error | State::Done)
            && previous.is_none_or(|old| {
                old.state != report.state
                    || old.kind != report.kind
                    || old.session_id != report.session_id
                    || old.message != report.message
                    || old.title != report.title
            })
        {
            self.visited = 0;
            if self.signals.len() < MAX_RECORDS {
                let mut signal = report.clone();
                signal.resume.clear();
                self.signals.push(signal);
            }
        }
        if let Some(index) = index {
            self.records.remove(index);
        } else if self.records.len() == MAX_RECORDS {
            self.records.remove(0);
        }
        self.records.push(report);
        self.change = Some(false);
        self.update_indicator();
        true
    }
}

#[cfg(test)]
mod tests;
