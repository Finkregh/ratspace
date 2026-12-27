use super::*;
use ratatui::widgets::{Paragraph, Wrap};

impl Remotes {
    pub(super) fn draw(&mut self, buf: &mut Buffer) {
        if buf.area.is_empty() {
            return;
        }
        let theme = &self.theme;
        theme.ui.sky(buf, self.tick);
        if let Some(editor) = &mut self.editor {
            editor.render(buf, theme, &self.message);
            return;
        }
        if let Some(ticket) = &self.ticket {
            ratatui::widgets::Clear.render(buf.area, buf);
            Paragraph::new(format!(
                "One use · 5 minutes · Esc to hide\n\nratspace join {ticket}"
            ))
            .style(Style::new().fg(theme.ui.text).bg(theme.ui.background()))
            .wrap(Wrap { trim: false })
            .render(buf.area, buf);
            return;
        }

        let current = self.rows.get(self.selected);
        let actions = self.actions(current);
        if let Some(offset) = &mut self.help_offset {
            let Panel { table, footer } =
                theme.panel(buf, "Remote shortcuts", 48, actions.len(), *offset, 3);
            *offset = (*offset).min(actions.len().saturating_sub(table.height.into()));
            for ((key, label), row) in actions.iter().skip(*offset).zip(table.rows()) {
                Line::from(vec![
                    format!("{key:>6}  ").fg(theme.accent),
                    (*label).fg(theme.ui.text),
                ])
                .render(row, buf);
            }
            super::super::scrollbar(buf, table, actions.len(), table.height.into(), *offset);
            let mut hints = Line::default();
            theme.hint(&mut hints, footer.width, "Esc", "Back");
            if actions.len() > usize::from(table.height) {
                theme.hint(&mut hints, footer.width, "↑↓", "Scroll");
            }
            hints.centered().render(footer, buf);
            return;
        }

        let Panel { table, footer } =
            theme.panel(buf, "Remotes", 60, self.rows.len(), self.selected, 3);
        self.list = table;
        self.offset = self
            .offset
            .min(self.selected)
            .min(self.rows.len().saturating_sub(table.height.into()))
            .max((self.selected + 1).saturating_sub(table.height.into()));
        for (i, (r, row)) in self
            .rows
            .iter()
            .skip(self.offset)
            .zip(table.rows())
            .enumerate()
        {
            r.draw(buf, row, theme, i + self.offset == self.selected);
        }
        if self.rows.is_empty() {
            Line::from("No remotes yet")
                .fg(theme.ui.muted)
                .centered()
                .render(table, buf);
        }
        super::super::scrollbar(
            buf,
            table,
            self.rows.len(),
            table.height.into(),
            self.offset,
        );
        if let Some((key, text)) = &self.editing {
            let footer = if footer.is_empty() {
                Rect::new(table.x, table.bottom() - 1, table.width, 1)
            } else {
                footer
            };
            let label = match key {
                'n' => "Browse host:session",
                'f' => "Local:remote port",
                's' => "Stop local port",
                '+' => "Paste invitation",
                'C' => "Host clipboard on/off",
                'g' => "Allow port (+) or deny (-)",
                _ => "Revoke device by name",
            };
            let value = if *key == '+' && !text.is_empty() {
                "••••"
            } else {
                text.as_str()
            };
            let prompt = Line::from(vec![
                format!("{label}  ").fg(theme.ui.muted),
                value.fg(theme.ui.text),
                "▌".fg(theme.accent),
            ]);
            let shift = prompt.width().saturating_sub(footer.width as usize);
            Paragraph::new(prompt)
                .scroll((0, shift as u16))
                .bg(theme.ui.selected)
                .render(footer, buf);
        } else if !self.message.is_empty() {
            let line = Line::from(self.message.as_str()).fg(theme.accent);
            if line.width() <= usize::from(footer.width) {
                line.centered().render(footer, buf);
            } else {
                line.render(footer, buf);
            }
        } else {
            let mut hints = Line::default();
            // Reserve room for help once the primary action fits.
            for (key, action) in actions {
                let key = if key == "Enter" && footer.width < 27 {
                    "↵"
                } else {
                    key
                };
                let action = if action == "Import tab" && footer.width < 22 {
                    "Import"
                } else {
                    action
                };
                let width = if hints.spans.is_empty() {
                    footer.width
                } else {
                    footer.width.saturating_sub(9)
                };
                theme.hint(&mut hints, width, key, action);
            }
            theme.hint(&mut hints, footer.width, "?", "More");
            hints.centered().render(footer, buf);
        }
    }

    fn actions(&self, current: Option<&Row>) -> Vec<(&'static str, &'static str)> {
        let link = current
            .map(|r| connection(&self.imports, &r.target))
            .unwrap_or(&Value::Null);
        let mut keys = Vec::with_capacity(16);
        match current.map(|r| &r.item) {
            Some(Item::Machine(_)) => keys.push(("Enter", "Sessions")),
            Some(Item::Session) if link["connected"] == false => keys.push(("r", "Retry")),
            Some(Item::Session) => keys.extend([
                ("Enter", "Tabs"),
                ("i", "Import workspace"),
                ("a", "Attach"),
            ]),
            Some(Item::Tab(_)) => keys.extend([
                ("i", "Import tab"),
                ("Enter", "Panes"),
                ("w", "Import workspace"),
            ]),
            Some(Item::Pane(id)) => {
                let action = if link["panes"][id].is_string() {
                    "Focus pane"
                } else {
                    "Import pane"
                };
                keys.extend([("Enter", action), ("w", "Import workspace")]);
            }
            None => (),
        }
        if current.is_some() {
            keys.push(("e", "Edit"));
        }
        keys.push(("n", "Browse"));
        if cfg!(feature = "p2p") {
            keys.extend([("p", "Pair"), ("+", "Join")]);
            if matches!(current.map(|r| &r.item), Some(Item::Machine(true))) {
                keys.extend([("g", "Grant port"), ("x", "Revoke")]);
            }
        }
        if matches!(current.map(|r| &r.item), Some(Item::Session)) && !link.is_null() {
            keys.extend([
                ("d", "Disconnect"),
                ("c", "Clipboard"),
                ("f", "Forward port"),
                ("s", "Stop forwarding"),
            ]);
        }
        if link["connected"] != false {
            keys.push(("r", "Refresh"));
        }
        keys.push(("C", "Host clipboard"));
        if current.is_some() {
            keys.extend([("←→", "Fold / expand"), ("↑↓", "Select")]);
        }
        keys
    }
}

impl Row {
    fn draw(&self, buf: &mut Buffer, row: Rect, theme: &PickerTheme, active: bool) {
        let muted = theme.ui.muted;
        let color = self.accent.fg();
        let machine = matches!(self.item, Item::Machine(_));
        let mut line = Line::default();
        if active {
            buf.set_style(row, Style::new().bg(theme.ui.selected));
        }
        if row.width >= 26 {
            line.push_span(if active { " ▸ " } else { "   " }.fg(theme.accent));
        }
        if row.width >= 16 {
            line.push_span(self.prefix.as_str().fg(muted));
        }
        if !matches!(self.item, Item::Pane(_)) {
            line.push_span(if self.expanded { "▾ " } else { "▸ " }.fg(color));
        }
        let label = self.label.as_str();
        line.push_span(if active {
            label.fg(theme.accent).bold()
        } else if machine {
            label.fg(color).bold()
        } else {
            label.fg(theme.ui.text)
        });

        let mut fields = self.detail.split(" · ");
        let kind = fields.next().unwrap_or_default();
        let mut name = row;
        if row.width >= 30 && !kind.is_empty() && line.width() + 14 <= usize::from(row.width) {
            name.width -= 14;
            let status = Rect::new(name.right() + 1, row.y, 12, 1);
            let dot = match self.item {
                Item::Machine(_) => "● ".fg(color),
                Item::Session if kind == "online" => "● ".fg(theme.available),
                Item::Session if kind == "offline" => "○ ".fg(muted),
                _ => "  ".fg(muted),
            };
            Line::from(vec![
                dot,
                kind.fg(if active { theme.ui.text } else { muted }),
            ])
            .render(status, buf);
        }
        for detail in fields {
            if line.width() + 2 + ratatui::text::Span::raw(detail).width() > usize::from(name.width)
            {
                break;
            }
            line.push_span("  ");
            line.push_span(detail.fg(muted));
        }
        line.render(name, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyModifiers, MouseEvent};

    fn tree() -> Remotes {
        let mut ui = Remotes::default();
        ui.tree.hosts.insert("server".into());
        ui.tree.open.insert("server:work".into());
        ui.tree.catalogs.insert(
            "server:work".into(),
            json!({"tabs":[{"id":"tab-1","number":"1","panes":[
                {"id":"pane-1","title":"logs","kind":"terminal"}
            ]}]}),
        );
        ui.imports = json!([{"target":"server:work","connected":true,"panes":{"pane-1":"pane-3"}}]);
        ui.rebuild();
        ui
    }

    #[test]
    fn imported_name_fits_beside_scrollbar_in_a_small_split() {
        let mut ui = tree();
        ui.selected = 3;
        let mut buf = Buffer::empty(Rect::new(0, 0, 8, 4));
        ui.draw(&mut buf);
        let last = (0..8).map(|x| buf[(x, 2)].symbol()).collect::<String>();
        assert!(last.starts_with("✓ logs"), "{last}");
    }

    #[test]
    fn centered_picker_keeps_mouse_targets_and_selection_after_help() {
        let mut ui = tree();
        let mut buf = Buffer::empty(Rect::new(0, 0, 92, 28));
        ui.draw(&mut buf);
        assert!(ui.list.x > 0 && ui.list.y > 0);
        let click = |x, y| {
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: x,
                row: y,
                modifiers: KeyModifiers::NONE,
            })
        };
        let (x, y) = (ui.list.x, ui.list.y + 3);
        assert!(!ui.event(click(x - 1, y)));
        assert!(ui.event(click(x + 12, y)));
        assert_eq!(ui.selected, 3);
        ui.key(KeyCode::Char('?')).unwrap();
        ui.draw(&mut buf);
        assert!(!ui.event(click(x + 12, y)));
        ui.key(KeyCode::Esc).unwrap();
        assert_eq!(ui.selected, 3);
        ui.draw(&mut buf);
        assert_eq!(buf[(x + 1, y)].symbol(), "▸");
        assert_eq!(buf[(x + 1, y)].bg, ui.theme.ui.selected);
    }
}
