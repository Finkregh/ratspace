//! A temporary pane replaced in place by the selected component.
use super::monitor::{BLUE, MUTED, PANEL, SELECTED, TEXT};
use ratspace_component::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Entry {
    name: String,
    description: String,
}

struct Choice<'a> {
    name: Paragraph<'a>,
    description: Paragraph<'a>,
    description_y: u16,
    height: u16,
}

impl<'a> Choice<'a> {
    fn new(entry: &'a Entry, width: u16, column: u16) -> Self {
        let wrap = widgets::Wrap { trim: true };
        let name = Paragraph::new(entry.name.as_str()).bold().wrap(wrap);
        let description = Paragraph::new(entry.description.as_str())
            .fg(MUTED)
            .wrap(wrap);
        let description_y = if column == 0 {
            name.line_count(width) as u16
        } else {
            0
        };
        let lines = description.line_count(width - column) as u16;
        Self {
            name,
            description,
            description_y,
            height: (description_y + lines).max(1),
        }
    }

    fn draw(self, buf: &mut Buffer, row: Rect, column: u16, selected: bool) {
        if selected {
            buf.set_style(row, Style::default().bg(SELECTED));
        }
        let title = Rect::new(
            row.x,
            row.y,
            row.width,
            self.description_y.max(1).min(row.height),
        );
        self.name
            .fg(if selected { BLUE } else { TEXT })
            .render(title, buf);
        let detail = Rect::new(
            row.x + column,
            row.y + self.description_y,
            row.width - column,
            row.height.saturating_sub(self.description_y),
        );
        self.description.render(detail, buf);
    }
}

#[derive(Default)]
struct Picker {
    entries: Vec<Entry>,
    query: Option<String>,
    selected: usize,
    offset: usize,
    rows: Vec<Rect>,
    error: Option<String>,
}

pub(super) fn run() -> anyhow::Result<()> {
    let mut entries: Vec<Entry> =
        serde_json::from_value(workspace::call("component.list", &json!({}))?)?;
    // Ports remains a direct launch shortcut into the Processes pane.
    entries.retain(|entry| !matches!(entry.name.as_str(), "picker" | "ports"));
    ratspace_component::run(Picker {
        entries,
        ..Default::default()
    })?;
    Ok(())
}

impl Picker {
    fn choices(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|e| {
            self.query.as_ref().is_none_or(|query| {
                e.name.contains(query) || e.description.to_lowercase().contains(query)
            })
        })
    }

    fn choice_at(&self, point: Position) -> Option<usize> {
        self.rows
            .iter()
            .position(|row| row.contains(point))
            .map(|index| self.offset + index)
    }

    fn cancel_search(&mut self) {
        // Keep the highlighted result selected in the unfiltered list.
        let selected = self
            .choices()
            .nth(self.selected)
            .and_then(|entry| self.entries.iter().position(|e| e.name == entry.name));
        self.query = None;
        self.selected = selected.unwrap_or(0);
    }

    fn choose(&mut self) {
        let Some(entry) = self.choices().nth(self.selected) else {
            return;
        };
        self.error = workspace::call(
            "component.open",
            &json!({"id":std::env::var("RATSPACE_PANE").ok(),"component":entry.name, "scope":Scope::current()}),
        )
        .err()
        .map(|e| e.to_string());
    }
}

impl Component for Picker {
    fn render(&mut self, buf: &mut Buffer) {
        self.rows.clear();
        let area = buf.area;
        if area.is_empty() {
            return;
        }
        buf.set_style(area, Style::default().bg(PANEL).fg(TEXT));
        let search = match &self.query {
            Some(query) => format!("/{query}▏").fg(BLUE),
            None => "/ Search".fg(MUTED),
        };
        let mut search = Line::from(search);
        if search.width() > usize::from(area.width) {
            search = search.right_aligned();
        }
        search.render(area.rows().next().unwrap(), buf);

        let footer = u16::from(area.height >= 5);
        let height = area.height - 1 - footer;
        if height == 0 {
            return;
        }
        if footer != 0 {
            let help = match (self.query.is_some(), area.width) {
                (true, 28..) => "Tab Next   ↵ Open   Esc Back",
                (false, 26..) => "j/k Move   l Open   h Back",
                (true, 17..) => "Tab Next   ↵ Open",
                (false, 17..) => "j/k Move   l Open",
                _ => "↵ Open",
            };
            Line::from(self.error.as_deref().unwrap_or(help))
                .fg(MUTED)
                .render(area.rows().next_back().unwrap(), buf);
        }
        let body = Rect::new(area.x, area.y + 1, area.width, height);
        let label_width = self
            .entries
            .iter()
            .map(|e| e.name.len() as u16)
            .max()
            .unwrap_or(0);
        let stacked = area.width < label_width + 36;
        let column = if stacked { 0 } else { label_width + 2 };
        let mut rows = std::mem::take(&mut self.rows);
        let choices: Vec<_> = self
            .choices()
            .map(|entry| Choice::new(entry, area.width, column))
            .collect();
        if choices.is_empty() {
            Line::from("No matches").fg(MUTED).render(body, buf);
            return;
        }
        // Scroll by whole entries, including every wrapped line of the selection.
        let mut offset = self.offset.min(self.selected);
        let mut used = choices[offset..=self.selected]
            .iter()
            .map(|row| row.height)
            .sum::<u16>();
        while used > height && offset < self.selected {
            used -= choices[offset].height;
            offset += 1;
        }
        // A wider or taller pane may now have room for previously hidden entries.
        let mut total = choices[offset..].iter().map(|row| row.height).sum::<u16>();
        while offset > 0 && total + choices[offset - 1].height <= height {
            offset -= 1;
            total += choices[offset].height;
        }
        let mut y = body.y;
        for (i, choice) in choices.into_iter().enumerate().skip(offset) {
            let left = body.bottom() - y;
            if left == 0 || (choice.height > left && i != self.selected) {
                break;
            }
            let row = Rect::new(body.x, y, body.width, choice.height.min(left));
            choice.draw(buf, row, column, i == self.selected);
            rows.push(row);
            y += row.height;
        }
        self.rows = rows;
        self.offset = offset;
    }

    fn event(&mut self, event: Event) -> bool {
        let last = self.choices().count().saturating_sub(1);
        self.error = None;
        match event {
            Event::Key(key) if key.kind != crossterm::event::KeyEventKind::Release => {
                match (key.code, &mut self.query) {
                    (KeyCode::Char('/'), None) => self.query = Some(String::new()),
                    (KeyCode::Esc, Some(_)) => self.cancel_search(),
                    (KeyCode::Esc | KeyCode::Char('h'), None) => std::process::exit(0),
                    (KeyCode::Char('k'), None) | (KeyCode::BackTab, _) => {
                        self.selected = self.selected.saturating_sub(1);
                    }
                    (KeyCode::Tab, Some(_)) if self.selected == last => self.selected = 0,
                    (KeyCode::Char('j'), None) | (KeyCode::Tab, _) => {
                        self.selected = (self.selected + 1).min(last);
                    }
                    (KeyCode::Char('l'), None) | (KeyCode::Enter, _) => self.choose(),
                    (KeyCode::Backspace, Some(query)) => {
                        query.pop();
                        self.selected = 0;
                    }
                    (KeyCode::Char(c), Some(query)) if query.len() < 96 => {
                        query.extend(c.to_lowercase());
                        self.selected = 0;
                    }
                    _ => return false,
                }
            }
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => {
                    let point = (mouse.column, mouse.row).into();
                    let Some(index) = self.choice_at(point) else {
                        return false;
                    };
                    self.selected = index;
                    self.choose();
                }
                MouseEventKind::ScrollUp => self.selected = self.selected.saturating_sub(1),
                MouseEventKind::ScrollDown => self.selected = (self.selected + 1).min(last),
                _ => return false,
            },
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picker() -> Picker {
        Picker {
            entries: ["explorer", "activity", "worktrees"]
                .map(|name| Entry {
                    name: name.into(),
                    description: String::new(),
                })
                .into(),
            ..Default::default()
        }
    }

    #[test]
    fn descriptions_wrap_and_scroll_as_whole_clickable_entries() {
        let mut picker = picker();
        picker.entries[1].description = "Review approvals, attention requests and progress".into();
        picker.selected = 1;
        for width in [24, 56, 80] {
            let mut buf = Buffer::empty(Rect::new(0, 0, width, 6));
            picker.render(&mut buf);
            let area = picker.rows[picker.selected - picker.offset];
            let text = area
                .rows()
                .map(|row| {
                    assert_eq!(buf[(row.x, row.y)].bg, SELECTED);
                    (row.x..row.right())
                        .map(|x| buf[(x, row.y)].symbol())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join(" ");
            assert!(text.starts_with("activity"));
            assert_eq!(
                text.split_whitespace().collect::<Vec<_>>().join(" "),
                "activity Review approvals, attention requests and progress"
            );
            assert_eq!(buf[(0, 0)].symbol(), "/");
            assert_eq!(picker.choice_at((0, area.bottom() - 1).into()), Some(1));
            assert_eq!(picker.choice_at((0, 0).into()), None);
            assert_eq!(picker.choice_at((0, 5).into()), None);
            if width == 80 {
                assert_eq!(picker.offset, 0);
                assert_eq!(area.height, 1);
            }
        }
    }

    #[test]
    fn navigation_keys_only_type_after_slash() {
        let mut picker = picker();
        let key = |c| Event::Key(KeyCode::Char(c).into());
        assert!(!picker.event(key('a')));
        picker.event(key('j'));
        assert_eq!(picker.selected, 1);
        picker.event(key('k'));
        assert_eq!(picker.selected, 0);
        assert!(picker.query.is_none());
        for c in "/hjkl".chars() {
            picker.event(key(c));
        }
        assert_eq!(picker.query.as_deref(), Some("hjkl"));
        assert_eq!(picker.choices().count(), 0);
        picker.event(Event::Key(KeyCode::Esc.into()));
        assert!(picker.query.is_none());
        assert_eq!(picker.choices().count(), 3);
    }

    #[test]
    fn leaving_search_keeps_the_highlighted_component() {
        let mut picker = picker();
        for c in "/OR".chars() {
            picker.event(Event::Key(KeyCode::Char(c).into()));
        }
        assert_eq!(picker.choices().count(), 2);
        picker.event(Event::Key(KeyCode::Tab.into()));
        picker.event(Event::Key(KeyCode::Esc.into()));
        assert_eq!(picker.entries[picker.selected].name, "worktrees");
    }
}
