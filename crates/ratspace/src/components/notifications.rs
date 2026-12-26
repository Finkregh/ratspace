//! Program reports across the source pane or the whole workspace.
use super::monitor::{BLUE, GREEN, MUTED, Row, Snapshot};
use crate::terminal::status::State;
use ratspace_component::prelude::*;

pub(super) fn rows(snapshot: &Snapshot, scope: Scope) -> anyhow::Result<Vec<Row>> {
    let mut rows = Vec::new();
    let mut reports = Vec::new();
    for pane in &snapshot.panes {
        if let Some(approval) = &pane.approval {
            rows.push(Row {
                key: format!("approval-{}", approval.request),
                target: pane.id.clone(),
                approval: Some(approval.request),
                label: format!("{} · Approval", snapshot.title(&pane.id)),
                value: "↵ Review".into(),
                color: Color::Rgb(229, 190, 114),
                detail: approval.question.clone(),
            });
        }
        let app = snapshot.app(pane);
        for report in &pane.statuses {
            reports.push((pane, app, report));
        }
    }
    reports.sort_by_key(|(_, _, report)| std::cmp::Reverse(report.priority()));

    for (pane, app, report) in reports {
        let (state, color) = match report.state {
            State::Blocked => ("Blocked", Color::Rgb(229, 190, 114)),
            State::Error => ("Error", Color::Rgb(234, 148, 151)),
            State::Working => ("Working", BLUE),
            State::Done => ("Done", GREEN),
            State::Idle => ("Idle", MUTED),
            State::Clear => continue,
        };
        let name = report
            .app
            .as_deref()
            .or_else(|| app.and_then(|a| a.app_id.as_deref()));
        let task = report.title.as_deref().or(report.id.as_deref());
        let label = match (name, task) {
            (Some(app), Some(task)) => format!("{app} · {task}"),
            (Some(s), _) | (_, Some(s)) => s.to_owned(),
            _ => snapshot.title(&pane.id).to_owned(),
        }
        .replace(char::is_control, "");
        let mut detail = report.message.clone().unwrap_or_default();
        if scope == Scope::Workspace && label != snapshot.title(&pane.id) {
            detail = format!("{}  {detail}", snapshot.title(&pane.id));
        }
        rows.push(Row {
            approval: None,
            key: format!("{}:{}", pane.id, report.id.as_deref().unwrap_or_default()),
            target: app.map_or(&pane.id, |a| &a.id).clone(),
            color,
            label,
            detail,
            value: report
                .progress
                .map_or_else(|| state.to_owned(), |p| format!("{state} {p}%")),
        });
    }
    // Keep requests and active reports above the bounded, newest-first journal.
    if let Ok(serde_json::Value::Array(entries)) =
        workspace::call("timeline.list", &serde_json::json!({}))
    {
        for event in entries {
            let Some(id) = event["pane"].as_str() else {
                continue;
            };
            if !snapshot.panes.iter().any(|pane| pane.id == id) {
                continue;
            }
            let label = event["label"].as_str().unwrap_or_default();
            let detail = event["detail"].as_str().unwrap_or_default();
            if !matches!(
                label,
                "Window opened"
                    | "Window closed"
                    | "Component opened"
                    | "Terminal opened"
                    | "Terminal closed"
                    | "Command started"
                    | "Command exited"
            ) {
                continue;
            }
            rows.push(Row {
                approval: None,
                key: format!("event-{}", event["sequence"]),
                target: id.into(),
                color: MUTED,
                label: snapshot.title(id).to_owned(),
                detail: if detail.starts_with("app-") {
                    String::new()
                } else {
                    detail.into()
                },
                value: label.into(),
            });
        }
    }
    Ok(rows)
}

#[derive(serde::Deserialize)]
pub(super) struct Approval {
    request: u64,
    question: String,
}

pub(super) struct Review {
    pub number: u64,
    pane: String,
    title: String,
    question: String,
    scroll: u16,
    end: u16,
}

impl Review {
    pub fn new(number: u64, row: &Row) -> Self {
        Self {
            number,
            pane: row.target.clone(),
            title: row.label.clone(),
            question: row.detail.clone(),
            scroll: 0,
            end: u16::MAX,
        }
    }

    pub fn event(&mut self, event: Event) -> Option<std::io::Result<()>> {
        let Event::Key(key) = event else { return None };
        if key.kind != crossterm::event::KeyEventKind::Press {
            return None;
        }
        match key.code {
            KeyCode::Esc=>return Some(Ok(())),
            KeyCode::Down|KeyCode::Char('j')=>self.scroll=self.scroll.saturating_add(1).min(self.end),
            KeyCode::Up|KeyCode::Char('k')=>self.scroll=self.scroll.saturating_sub(1),
            KeyCode::Char('y'|'n') if key.code==KeyCode::Char('n') || self.scroll>=self.end=>{
                return Some(workspace::call("approval.respond",&serde_json::json!({
                    "id":self.pane,"request":self.number,"approved":key.code==KeyCode::Char('y')
                })).map(|_|()))
            }
            _=>{}
        }
        None
    }

    pub fn render(&mut self, buf: &mut Buffer) {
        let [title, body, hint] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(buf.area);
        Line::from(format!(" {} · Request #{}", self.title, self.number))
            .bold()
            .fg(BLUE)
            .render(title, buf);
        if body.is_empty() {
            self.end = u16::MAX;
            return;
        }
        let question = Paragraph::new(self.question.as_str()).wrap(widgets::Wrap { trim: false });
        self.end = question
            .line_count(body.width)
            .saturating_sub(body.height.into()) as u16;
        self.scroll = self.scroll.min(self.end);
        question.scroll((self.scroll, 0)).render(body, buf);
        super::scrollbar(
            buf,
            body,
            usize::from(body.height) + usize::from(self.end),
            body.height.into(),
            self.scroll.into(),
        );
        let hint_text = if self.scroll < self.end {
            " ↓ read more   n deny   esc back"
        } else {
            " y approve   n deny   esc back"
        };
        Line::from(hint_text).fg(GREEN).render(hint, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn prioritizes_attention_and_keeps_each_task_linked_to_its_owner() {
        let snapshot = serde_json::from_value(json!({
            "panes":[
                {"id":"pane-1","statuses":[{"state":"done"},{"state":"working","app":"ci","id":"build/test","progress":68}]},
                {"id":"pane-2","statuses":[{"state":"error"},{"state":"blocked","message":"Approve?"}]}
            ],
            "apps":[{"id":"app-3","pane":"pane-2","frontmost":true,"app_id":"Firefox"}]
        })).unwrap();
        let rows = rows(&snapshot, Scope::Workspace).unwrap();
        assert_eq!(rows[0].target, "app-3");
        assert_eq!(rows[0].label, "Firefox");
        assert!(rows[0].detail.contains("Approve?"));
        assert_eq!(rows[1].value, "Error");
        assert_eq!(rows[2].value, "Working 68%");
        assert_eq!(rows[2].label, "ci · build/test");
        assert_eq!(rows[2].target, "pane-1");
        assert_eq!(rows[3].value, "Done");
    }
}
