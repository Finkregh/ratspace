//! Clipboard history menu, loaded once when it opens.
use super::monitor::{BLUE, MUTED, PANEL, SELECTED, TEXT};
use ratspace_component::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Entry {
    text: String,
}

#[derive(Default)]
struct Clipboard {
    entries: Vec<Entry>,
    query: String,
    selected: usize,
    offset: usize,
    visible: usize,
}

pub(super) fn run() -> anyhow::Result<()> {
    let mut entries: Vec<Entry> =
        serde_json::from_value(workspace::call("clipboard.list", &json!({}))?)?;
    for entry in &mut entries {
        entry.text = one_line(&entry.text);
    }
    ratspace_component::run(Clipboard {
        entries,
        ..Default::default()
    })?;
    Ok(())
}

fn one_line(text: &str) -> String {
    let printable = text.replace(|c: char| c.is_control() && !c.is_whitespace(), "");
    printable.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Clipboard {
    fn choices(&self) -> impl Iterator<Item = &Entry> {
        self.entries
            .iter()
            .filter(|entry| entry.text.to_lowercase().contains(&self.query))
    }

    fn render_entries(&mut self, area: Rect, buf: &mut Buffer) {
        self.visible = usize::from(area.height);
        self.offset = self
            .offset
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(self.visible));
        let entries = self.choices().enumerate().skip(self.offset);

        for (line, (index, entry)) in area.rows().zip(entries) {
            let (color, background) = if index == self.selected {
                (BLUE, SELECTED)
            } else {
                (TEXT, PANEL)
            };

            Line::from(format!(" {}", entry.text))
                .fg(color)
                .bg(background)
                .render(line, buf);
        }
    }
}

impl Component for Clipboard {
    fn render(&mut self, buf: &mut Buffer) {
        buf.set_style(buf.area, Style::default().bg(PANEL).fg(TEXT));
        let [search, list, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(buf.area);

        Line::from(format!(" {}▏", self.query))
            .fg(BLUE)
            .render(search, buf);

        self.render_entries(list, buf);

        Line::from(" Type to filter   ↵ Copy   Del Delete   Esc Cancel")
            .fg(MUTED)
            .render(footer, buf);
    }

    fn event(&mut self, event: Event) -> bool {
        let last = self.choices().count().saturating_sub(1);
        match event {
            Event::Key(key) => match key.code {
                KeyCode::Esc => std::process::exit(0),
                KeyCode::Up => self.selected = self.selected.saturating_sub(1),
                KeyCode::Down | KeyCode::Tab => self.selected = (self.selected + 1).min(last),
                KeyCode::Backspace => {
                    self.query.pop();
                    self.selected = 0;
                }
                KeyCode::Char(c) if self.query.len() < 96 => {
                    self.query.extend(c.to_lowercase());
                    self.selected = 0;
                }
                _ => return false,
            },
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::Down(MouseButton::Left)
                    if (1..=self.visible).contains(&usize::from(mouse.row)) =>
                {
                    self.selected = (self.offset + usize::from(mouse.row) - 1).min(last);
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

    fn menu<const N: usize>(texts: [&str; N]) -> Clipboard {
        Clipboard {
            entries: texts.map(|text| Entry { text: text.into() }).into(),
            ..Default::default()
        }
    }

    fn press(menu: &mut Clipboard, code: KeyCode) {
        assert!(menu.event(Event::Key(code.into())));
    }

    fn rendered(menu: &mut Clipboard, width: u16, height: u16) -> Vec<String> {
        let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
        menu.render(&mut buffer);
        buffer
            .content
            .chunks(usize::from(width).max(1))
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .map(|row| row.trim_end().to_owned())
            .collect()
    }

    #[test]
    fn one_line_collapses_whitespace_and_removes_control_characters() {
        assert_eq!(
            one_line("  fn main() {\r\n\trun();\n}\n"),
            "fn main() { run(); }"
        );
        assert_eq!(one_line("a\0b \u{1b} c\u{7f}"), "ab c");
        assert_eq!(one_line("\u{1b}\0"), "");
    }

    #[test]
    fn selected_entry_stays_visible_between_the_query_and_footer() {
        let mut menu = menu(["one", "two", "three", "four"]);
        let footer = " Type to filter";
        assert_eq!(rendered(&mut menu, 16, 4), [" ▏", " one", " two", footer]);
        menu.selected = 3;
        assert_eq!(
            rendered(&mut menu, 16, 4),
            [" ▏", " three", " four", footer]
        );
        menu.selected = 2;
        assert_eq!(
            rendered(&mut menu, 16, 4),
            [" ▏", " three", " four", footer]
        );
        for (width, height) in [(0, 0), (1, 1), (16, 2), (1, 3)] {
            rendered(&mut menu, width, height);
        }
    }
    #[test]
    fn typing_filters_without_case_and_keeps_the_newest_first() {
        let mut menu = menu(["Cargo test", "git log", "cargo build"]);
        press(&mut menu, KeyCode::Down);
        for c in "CARGO".chars() {
            press(&mut menu, KeyCode::Char(c));
        }
        let found: Vec<_> = menu.choices().map(|entry| entry.text.as_str()).collect();
        assert_eq!(found, ["Cargo test", "cargo build"]);
        assert_eq!(menu.selected, 0);
        press(&mut menu, KeyCode::Char('x'));
        assert_eq!(menu.choices().count(), 0);
        press(&mut menu, KeyCode::Down);
        assert_eq!(menu.selected, 0);
        press(&mut menu, KeyCode::Backspace);
        assert_eq!(menu.choices().count(), 2);
    }

    #[test]
    fn keys_wheel_and_clicks_stay_on_the_entries() {
        let mut menu = menu(["one", "two", "three"]);
        rendered(&mut menu, 16, 8);
        let mouse = |kind, row| {
            Event::Mouse(MouseEvent {
                kind,
                column: 0,
                row,
                modifiers: KeyModifiers::NONE,
            })
        };
        let click = MouseEventKind::Down(MouseButton::Left);
        press(&mut menu, KeyCode::Up);
        assert_eq!(menu.selected, 0);
        for _ in 0..4 {
            press(&mut menu, KeyCode::Down);
        }
        assert_eq!(menu.selected, 2);
        assert!(menu.event(mouse(MouseEventKind::ScrollUp, 1)));
        assert_eq!(menu.selected, 1);
        assert!(menu.event(mouse(click, 1)));
        assert_eq!(menu.selected, 0);
        assert!(menu.event(mouse(click, 5)));
        assert_eq!(menu.selected, 2);
        for row in [0, 7] {
            assert!(!menu.event(mouse(click, row)));
        }
    }
}
