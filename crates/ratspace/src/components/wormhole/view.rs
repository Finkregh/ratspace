use super::Wormhole;
use crate::components::monitor::{BLUE, GREEN, MUTED, PANEL, TEXT};
use ratspace_component::prelude::*;

const GOLD: Color = Color::Rgb(255, 207, 97);
const VIOLET: Color = Color::Rgb(175, 151, 239);

pub(super) fn render(w: &Wormhole, buf: &mut Buffer) {
    let area = buf.area;
    buf.set_style(area, Style::default().bg(PANEL).fg(TEXT));
    let compact = area.height < 8;
    let [source, target, label, preview, status, hints] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(u16::from(!compact)),
        Constraint::Length(u16::from(!compact)),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(u16::from(!compact)),
    ])
    .areas(area);
    let from = w.route.from.as_ref();
    let to = w.route.to.as_ref();
    let producer = from.map_or("Source", |s| {
        w.title(&s.pane).split(" • ").next().unwrap_or_default()
    });
    let destination = to.map_or("Target", |t| w.title(&t.pane));
    if compact {
        let n = usize::from(area.width.saturating_sub(3) / 2);
        Line::from(vec![
            producer.chars().take(n).collect::<String>().fg(BLUE),
            " > ".fg(MUTED),
            destination.fg(VIOLET),
        ])
        .render(source, buf);
    } else {
        let label = from.map_or_else(
            || "Connect a source".into(),
            |s| {
                let lines = w.items.get(w.index).map_or(0, |item| item.lines().count());
                if lines > usize::from(preview.height) {
                    format!("{} · {lines} lines · {producer}", s.port)
                } else {
                    format!("{} · {producer}", s.port)
                }
            },
        );
        Line::from(vec![" From  ".fg(MUTED), label.fg(BLUE).bold()]).render(source, buf);
        let label = to.map_or_else(
            || "Connect a terminal or app".into(),
            |t| {
                format!(
                    "{} · {}",
                    if t.app.is_none() {
                        "terminal"
                    } else if w.auto_paste {
                        "auto-paste"
                    } else {
                        "app"
                    },
                    destination
                )
            },
        );
        Line::from(vec![" To    ".fg(MUTED), label.fg(VIOLET).bold()]).render(target, buf);
    }
    if !compact {
        let selection = if w.items.len() > 1 {
            format!("Files  {}/{}", w.index + 1, w.items.len())
        } else {
            "Preview".into()
        };
        Line::from(format!(" {selection}"))
            .fg(MUTED)
            .render(label, buf);
        let selected = [label, source, target][w.picker];
        buf.set_style(
            selected,
            Style::default().bg(crate::components::monitor::SELECTED),
        );
        if selected.width > 4 {
            buf.set_string(
                selected.right() - 4,
                selected.y,
                "‹ › ",
                Style::default()
                    .fg(GOLD)
                    .bg(crate::components::monitor::SELECTED),
            );
        }
    }
    let value = w.items.get(w.index).map(String::as_str);
    let content = match value {
        Some(text) if from.is_some_and(|s| s.file()) => {
            let prefix = if w.items.len() > 1 {
                format!("{}/{}  ", w.index + 1, w.items.len())
            } else {
                String::new()
            };
            let width = (preview.width.saturating_sub(2) as usize).saturating_sub(prefix.len());
            let text = if text.chars().count() > width {
                text.rsplit('/').next().unwrap_or(text)
            } else {
                text
            };
            let skip = text.chars().count().saturating_sub(width);
            if skip > 0 {
                format!("{prefix}…{}", text.chars().skip(skip).collect::<String>())
            } else {
                format!("{prefix}{text}")
            }
        }
        Some(text) => text
            .lines()
            .rev()
            .take(preview.height.into())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n"),
        None if from.is_none() => "Link Explorer, Watcher or a terminal".into(),
        None => "Waiting for input".into(),
    };
    Paragraph::new(content)
        .wrap(ratatui::widgets::Wrap { trim: false })
        .fg(if value.is_some() { TEXT } else { MUTED })
        .render(preview, buf);
    let app = to.is_some_and(|t| t.app.is_some());
    let screen = from.is_some_and(|s| s.port == "screen");
    let note = if !w.note.is_empty() {
        &w.note
    } else if app && w.auto_paste {
        if w.auto {
            "Auto-paste when focused"
        } else {
            "Enter focuses and pastes"
        }
    } else if compact && !w.auto {
        "↵ send  a auto"
    } else if screen && w.auto {
        "On program completion"
    } else if screen {
        "r refresh selection or screen"
    } else if w.auto {
        "On the next update"
    } else if app {
        "Send, then Ctrl+V in the app"
    } else if to.is_some() {
        "Paste without submitting"
    } else {
        ""
    };
    let feedback = Line::from(vec![
        if w.auto {
            "Auto · ".fg(GREEN).bold()
        } else {
            "".into()
        },
        note.fg(if w.note.is_empty() { MUTED } else { GOLD }),
    ]);
    if feedback.width() <= usize::from(status.width) {
        feedback.centered()
    } else {
        feedback
    }
    .render(status, buf);
    Line::from(if app && area.width >= 59 {
        "↑↓ pick   ←→ change   ↵ send   a auto-send   p auto-paste"
    } else if app && area.width >= 36 {
        "↑↓ pick ←→ set ↵ send a auto p paste"
    } else if app {
        "↵ send  a auto  p paste"
    } else if area.width < 31 {
        "↵ send  a auto"
    } else if area.width < 45 {
        "s from  Tab to  ↵ send  a auto"
    } else {
        "↑↓ pick   ←→ change   ↵ send   a auto-send"
    })
    .centered()
    .fg(BLUE)
    .render(hints, buf);
}
