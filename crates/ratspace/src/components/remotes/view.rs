use super::*;

impl Remotes {
    pub(super) fn draw(&mut self, buf: &mut Buffer) {
        let area = buf.area;
        if area.is_empty() {
            return;
        }
        buf.set_style(area, Style::new().bg(PANEL).fg(TEXT));
        if let Some(editor) = &mut self.editor {
            editor.render(buf, &self.message);
            return;
        }
        if let Some(ticket) = &self.ticket {
            ratatui::widgets::Paragraph::new(format!(
                "One use · 5 minutes · Esc to hide\n\nratspace join {ticket}"
            ))
            .wrap(ratatui::widgets::Wrap { trim: false })
            .render(area, buf);
            return;
        }
        let current = self.rows.get(self.selected);
        let link = current
            .map(|r| connection(&self.imports, &r.target))
            .unwrap_or(&Value::Null);
        let hint = match current.map(|r| &r.item) {
            Some(Item::Machine(true)) => "↵ Sessions  x Revoke  g Grant port",
            Some(Item::Machine(false)) => "↵ Sessions",
            Some(Item::Session) if link["connected"] == false => "r Retry  d Disconnect",
            Some(Item::Session) if !link.is_null() => {
                "↵ Tabs  a Attach  d Disconnect  c Clipboard  f Forward  s Stop"
            }
            Some(Item::Session) => "↵ Tabs  i Import workspace  a Attach",
            Some(Item::Tab(_)) => "i Import tab  w Import workspace",
            Some(Item::Pane(id)) if link["panes"][id].is_string() => {
                "↵ Focus pane  w Import workspace"
            }
            Some(Item::Pane(_)) => "↵ Import pane  w Import workspace",
            None => "",
        };
        let wrap = |text| {
            ratatui::widgets::Paragraph::new(text).wrap(ratatui::widgets::Wrap { trim: true })
        };
        let actions_text = wrap(hint);
        let help_text = wrap(
            if cfg!(feature = "p2p")
                && (current.is_none()
                    || current.is_some_and(|r| matches!(r.item, Item::Machine(_))))
            {
                "n Browse  p Pair  + Join  e Edit  r Refresh  C Clipboard"
            } else {
                "e Edit  n Browse  r Refresh  ← Back"
            },
        )
        .fg(MUTED);
        // A short split must always keep its current selection on screen.
        let actions_height = actions_text.line_count(area.width) as u16;
        let help_height = help_text.line_count(area.width) as u16;
        let compact = area.width < 32 || area.height < 6 + actions_height + help_height;
        let status_height = u16::from(
            area.height > 1 && (!compact || self.editing.is_some() || !self.message.is_empty()),
        );
        let action_rows = if compact {
            u16::from(area.height > 1 + status_height)
        } else {
            actions_height
        };
        let header_height = u16::from(!compact || area.height >= 5);
        let help_rows = if compact {
            u16::from(area.height >= 6)
        } else {
            help_height
        };
        let [header, list, status, actions, help] = Layout::vertical([
            Constraint::Length(header_height),
            Constraint::Fill(1),
            Constraint::Length(status_height),
            Constraint::Length(action_rows),
            Constraint::Length(help_rows),
        ])
        .areas(area);
        let heading = if let Some(row) = current {
            let mut line = Line::from(format!(" {}", row.target)).fg(MUTED);
            if let Some(profile) = self.profiles.get(row.host()).filter(|p| !p.name.is_empty()) {
                line.push_span(format!(" · {}", profile.name).fg(profile.color.fg()));
            }
            line
        } else {
            Line::from(" Remotes").fg(MUTED)
        };
        heading.render(header, buf);
        self.list = list;
        self.offset = self
            .offset
            .min(self.selected)
            .min(self.rows.len().saturating_sub(list.height as usize))
            .max((self.selected + 1).saturating_sub(list.height as usize));
        for (i, (r, row)) in self
            .rows
            .iter()
            .skip(self.offset)
            .zip(list.rows())
            .enumerate()
        {
            let active = i + self.offset == self.selected;
            if active {
                buf.set_style(row, Style::new().bg(SELECTED));
            }
            let mut line = Line::default();
            let color = r.accent.fg();
            if row.width >= 18 {
                line.push_span(r.prefix.as_str().fg(MUTED));
            }
            if !matches!(r.item, Item::Pane(_)) {
                line.push_span(if r.expanded { "▾ " } else { "▸ " }.fg(color));
            }
            let fg = if active || matches!(r.item, Item::Machine(_)) {
                color
            } else {
                TEXT
            };
            line.push_span(r.label.as_str().fg(fg));
            // Keep port mappings and machine aliases whole on narrow splits.
            for (i, detail) in r.detail.split(" · ").enumerate() {
                let separator = if i == 0 { "  " } else { " · " };
                if detail.is_empty()
                    || line.width() + separator.chars().count() + Line::from(detail).width()
                        >= usize::from(row.width)
                {
                    break;
                }
                line.push_span(separator.fg(MUTED));
                line.push_span(detail.fg(MUTED));
            }
            line.render(row, buf);
        }
        if self.rows.is_empty() {
            Line::from(" n Browse host:session")
                .fg(MUTED)
                .render(list, buf);
        }
        super::super::scrollbar(
            buf,
            list,
            self.rows.len(),
            list.height as usize,
            self.offset,
        );
        if let Some((key, text)) = &self.editing {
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
            let prompt = format!(" {label} › {value}█");
            let shift = Line::from(prompt.as_str())
                .width()
                .saturating_sub(status.width as usize);
            ratatui::widgets::Paragraph::new(prompt)
                .scroll((0, shift as u16))
                .fg(BLUE)
                .render(status, buf);
        } else {
            Line::from(format!(" {}", self.message))
                .fg(BLUE)
                .render(status, buf);
        }
        if compact {
            let short = match current.map(|r| &r.item) {
                Some(Item::Tab(_)) if area.width < 22 => "i Import",
                Some(Item::Tab(_)) => "i Import tab  ↵ Panes",
                Some(_) => hint.split("  ").next().unwrap_or_default(),
                None => "n Browse",
            };
            let mut action = Line::from(short);
            if help_rows == 0
                && current.is_some()
                && action.width() + 8 <= usize::from(actions.width)
            {
                action.push_span("  e Edit".fg(MUTED));
            }
            action.render(actions, buf);
            let short_help = match current {
                None if cfg!(feature = "p2p") => "p Pair  + Join",
                None => "r Refresh",
                Some(_) if help.width < 16 => "e Edit",
                _ => "e Edit  n Browse",
            };
            Line::from(short_help).fg(MUTED).render(help, buf);
        } else {
            actions_text.render(actions, buf);
            help_text.render(help, buf);
        }
    }
}
