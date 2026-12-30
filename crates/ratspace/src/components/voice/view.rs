use super::{Backend, Mode, Voice};
use crate::components::monitor::{BLUE, GREEN, MUTED, PANEL, TEXT};
use ratspace_component::prelude::*;

const GOLD: Color = Color::Rgb(246, 196, 83);

impl Voice {
    pub(super) fn draw(&mut self, buf: &mut Buffer) {
        let area = buf.area;
        buf.set_style(area, Style::default().bg(PANEL).fg(TEXT));
        let area = area.inner(Margin::new(u16::from(area.width > 8), 0));
        if area.is_empty() {
            return;
        }
        if matches!(self.mode, Mode::Setup | Mode::Downloading) {
            let [header, body, note, footer] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Fill(1),
                Constraint::Length(if self.note.is_empty() { 0 } else { 2 }),
                Constraint::Length(if area.width < 37 { 2 } else { 1 }),
            ])
            .areas(area);
            Line::from(format!("{} · Model setup", self.settings.label()))
                .fg(GOLD)
                .bold()
                .render(header, buf);
            let wrap = widgets::Wrap { trim: false };
            if let Some(setup) = &self.setup {
                Paragraph::new(setup.description.as_str())
                    .wrap(wrap)
                    .render(body, buf);
            }
            Paragraph::new(self.note.as_str())
                .fg(GREEN)
                .wrap(wrap)
                .render(note, buf);
            let hint = if self.mode == Mode::Downloading {
                "Esc cancel"
            } else if self.setup.as_ref().is_some_and(|s| s.download) {
                "Enter download   b backend   Esc back"
            } else {
                "b backend   Esc back"
            };
            Paragraph::new(hint)
                .wrap(widgets::Wrap { trim: true })
                .fg(BLUE)
                .render(footer, buf);
            return;
        }
        let editing = self.draft.editing();
        let recording = self.mode == Mode::Recording;
        let waiting = recording || self.mode == Mode::Transcribing;
        let label = match self.mode {
            Mode::Setup | Mode::Downloading => unreachable!(),
            Mode::Recording => "● Recording",
            Mode::Transcribing => "Transcribing",
            Mode::Reading => "Reading aloud",
            Mode::Ready if editing => "Edit draft",
            Mode::Ready if self.draft.text.is_empty() => "Ready",
            Mode::Ready => "Review",
        };
        let mut keys = match self.mode {
            Mode::Ready if editing => "Enter keep   Esc undo",
            Mode::Setup | Mode::Downloading => unreachable!(),
            Mode::Ready => "Space record   e edit   Enter publish   b backend   d setup   s read   Tab source   a signals",
            Mode::Recording => "Space stop   Esc discard",
            Mode::Transcribing | Mode::Reading => "Esc cancel",
        }.to_owned();
        if !editing && self.mode == Mode::Ready && self.settings.backend == Backend::Whisper {
            keys.push_str("   l language");
        }
        if self.settings.history > 0 && !editing && self.mode == Mode::Ready {
            keys.push_str("   ↑↓ history");
        }
        let wrap = widgets::Wrap { trim: true };
        // Keep each shortcut together when a split wraps the footer.
        let keys = keys
            .split("   ")
            .map(|label| label.replace(' ', "\u{a0}"))
            .collect::<Vec<_>>()
            .join("   ");
        let hint = Paragraph::new(keys).fg(BLUE).wrap(wrap);
        let note = Paragraph::new(self.note.as_str()).fg(MUTED).wrap(wrap);
        let rows = |p: &Paragraph| {
            (p.line_count(area.width) as u16).min(area.height.saturating_sub(3) / 2)
        };
        let [title, meter, body, feedback, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(u16::from(waiting && area.height > 3)),
            Constraint::Fill(1),
            Constraint::Length(if self.note.is_empty() { 0 } else { rows(&note) }),
            Constraint::Length(rows(&hint).max(1)),
        ])
        .areas(area);
        let mut heading = vec![label.fg(if waiting { GOLD } else { GREEN }).bold()];
        if waiting {
            let time = self.started.elapsed().as_secs();
            heading.push(format!("  {:02}:{:02}", time / 60, time % 60).fg(TEXT));
        }
        if self.signals && title.width < 29 {
            heading.push(" • signals on".fg(GOLD));
        } else {
            heading.push(format!("  {}", self.settings.label()).fg(BLUE));
            if self.settings.backend == Backend::Whisper {
                heading.push(format!("  {}", self.settings.languages[self.language]).fg(MUTED));
            }
            if self.signals {
                heading.push("   signals on".fg(GOLD));
            }
        }
        Line::from(heading).render(title, buf);
        if waiting {
            Line::from(self.wave.line(meter.width as usize))
                .fg(GOLD)
                .render(meter, buf);
        }

        let text = if waiting {
            &self.partial
        } else {
            &self.draft.text
        };
        let line = if editing {
            let (before, after) = text.split_at(self.draft.cursor);
            let end = after.ceil_char_boundary(1);
            let cursor = if after.is_empty() { " " } else { &after[..end] };
            Line::from(vec![
                before.into(),
                cursor.bg(GOLD).fg(PANEL),
                after[end..].into(),
            ])
        } else if text.is_empty() {
            if waiting {
                "Listening…".fg(MUTED).into()
            } else {
                "Press Space to start dictating.".fg(MUTED).into()
            }
        } else {
            Line::from(text.as_str())
        };
        let p = Paragraph::new(line).wrap(wrap);
        let count = if editing {
            Paragraph::new(format!("{}_", &text[..self.draft.cursor]))
                .wrap(wrap)
                .line_count(body.width)
        } else {
            p.line_count(body.width)
        };
        let last = count.saturating_sub(body.height as usize) as u16;
        let top = if waiting || editing {
            last
        } else {
            let step = body.height.saturating_sub(1).max(1);
            self.page = self.page.min(last.div_ceil(step));
            if last > 0 && title.width >= 40 {
                Line::from("PgUp/PgDn")
                    .right_aligned()
                    .fg(MUTED)
                    .render(title, buf);
            }
            self.page.saturating_mul(step).min(last)
        };
        p.scroll((top, 0)).render(body, buf);
        note.render(feedback, buf);
        hint.render(footer, buf);
    }
}
