//! Preview the local name and accent together before applying them to every session.
use super::*;
use profiles::{Accent, Profile};

pub(super) struct Editor {
    host: String,
    draft: Profile,
    swatches: Rect,
}

impl Remotes {
    pub(super) fn edit_profile(&mut self) {
        let Some(row) = self.rows.get(self.selected) else {
            return;
        };
        let host = row.host();
        self.editor = Some(Editor {
            host: host.into(),
            draft: self.profiles.get(host).cloned().unwrap_or_default(),
            swatches: Rect::default(),
        });
    }

    pub(super) fn edit_key(&mut self, key: KeyCode) -> Result<()> {
        let Some(editor) = &mut self.editor else {
            return Ok(());
        };
        self.message.clear();
        match key {
            KeyCode::Esc => self.editor = None,
            KeyCode::Enter => {
                editor.draft.name = editor.draft.name.trim().into();
                self.profiles = profiles::save(&editor.host, editor.draft.clone())?;
                self.editor = None;
                self.rebuild();
            }
            KeyCode::Backspace => {
                editor.draft.name.pop();
            }
            KeyCode::Delete => editor.draft = Profile::default(),
            KeyCode::Char(c) => editor.append(&c.to_string()),
            KeyCode::Left | KeyCode::BackTab => editor.cycle(-1),
            KeyCode::Right | KeyCode::Tab => editor.cycle(1),
            _ => {}
        }
        Ok(())
    }
}

impl Editor {
    pub(super) fn append(&mut self, text: &str) {
        let left = 32usize.saturating_sub(self.draft.name.chars().count());
        self.draft
            .name
            .extend(text.chars().filter(|c| !c.is_control()).take(left));
    }

    fn cycle(&mut self, step: isize) {
        let colors = Accent::ALL;
        let i = colors.iter().position(|&x| x == self.draft.color).unwrap();
        self.draft.color = colors[(i as isize + step).rem_euclid(colors.len() as isize) as usize];
    }

    pub(super) fn mouse(&mut self, m: &crossterm::event::MouseEvent) -> bool {
        if m.kind == MouseEventKind::Down(MouseButton::Left)
            && self.swatches.contains((m.column, m.row).into())
        {
            self.draft.color = Accent::ALL[usize::from(m.column - self.swatches.x) / 3];
            return true;
        }
        false
    }

    pub(super) fn render(&mut self, buf: &mut Buffer, message: &str) {
        let area = buf.area;
        let color = self.draft.color.fg();
        let mut rows = area.rows();
        if area.height >= 4 {
            Line::from(format!(" Edit remote · {}", self.host))
                .fg(MUTED)
                .render(rows.next().unwrap(), buf);
        }
        let name = rows.next().unwrap();
        let prompt = Line::from(vec![
            " Name  ".fg(MUTED),
            self.draft.name.as_str().fg(TEXT),
            "▌".fg(color),
        ]);
        let shift = prompt.width().saturating_sub(usize::from(name.width));
        ratatui::widgets::Paragraph::new(prompt)
            .scroll((0, shift as u16))
            .bg(SELECTED)
            .render(name, buf);
        self.swatches = Rect::default();
        if let Some(row) = rows.next() {
            let mut line = Line::default();
            self.swatches = Rect::new(row.x, row.y, row.width.min(Accent::ALL.len() as u16 * 3), 1);
            for c in Accent::ALL {
                let symbol = if c == self.draft.color {
                    "[●]"
                } else {
                    " ● "
                };
                line.push_span(symbol.fg(c.fg()));
            }
            line.push_span(format!("  {:?}", self.draft.color).fg(color));
            line.render(row, buf);
        }
        if area.height >= 6 {
            let preview = rows.next().unwrap();
            Line::from(vec![
                "⠿ ".fg(MUTED),
                self.draft.label(&self.host).fg(color),
                " · terminal".fg(TEXT),
            ])
            .bg(SELECTED)
            .render(preview, buf);
        }
        if let Some(row) = rows.next() {
            let hint = if !message.is_empty() {
                message
            } else if area.height < 6 {
                "← → Color  ↵ Save  Esc Back"
            } else {
                "← → Color  ↵ Save  Esc Cancel  Del Reset"
            };
            let rest = Rect::new(row.x, row.y, row.width, area.bottom() - row.y);
            ratatui::widgets::Paragraph::new(hint)
                .wrap(ratatui::widgets::Wrap { trim: true })
                .fg(MUTED)
                .render(rest, buf);
        }
    }
}
