//! Assemble a draft, freeze it for inspection, then paste without submitting.
mod context;
mod templates;
use super::{
    DIFF, TEXT_INPUT,
    automation::{ERRORS, LATEST},
};
use super::{
    FILE, SCREENSHOT,
    monitor::{BLUE, GREEN, MUTED, PANEL, TEXT},
};
use ratspace_component::prelude::*;
use serde_json::json;

const PROMPT: Port<String> = Port::state("prompt");

#[derive(PartialEq)]
enum Source {
    File(String),
    Image(String),
    Terminal(String),
    Text(&'static str, String),
}

#[derive(Default)]
struct Builder {
    draft: String,
    original: Option<String>,
    template: usize,
    cursor: usize,
    sources: Vec<Source>,
    destinations: Vec<String>,
    target: Option<String>,
    review: Option<String>,
    scroll: u16,
    feedback: String,
}

pub(super) fn run() -> anyhow::Result<()> {
    let mut builder = Builder::default();
    builder.refresh();
    ratspace_component::run(builder)?;
    Ok(())
}

impl Builder {
    fn refresh(&mut self) -> bool {
        let Ok(inputs) = workspace::inputs() else {
            return false;
        };
        let mut sources = vec![];
        let mut destinations = vec![];
        for input in inputs {
            if input.component.is_none() && !input.dialog {
                destinations.push(input.id.clone());
                sources.push(Source::Terminal(input.id));
            }
            for key in ["errors", "diff", "latest", "text"] {
                if let Some(value) = input
                    .state
                    .get(key)
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                {
                    sources.push(Source::Text(key, value.into()));
                }
            }
            for key in ["file", "screenshot"] {
                if key == "file"
                    && input
                        .state
                        .get("diff")
                        .is_some_and(|v| v.as_str().is_some_and(|s| !s.is_empty()))
                {
                    continue;
                }
                let Some(path) = input
                    .state
                    .get(key)
                    .or_else(|| input.data.get(key))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                else {
                    continue;
                };
                let png = std::path::Path::new(path)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("png"));
                let item = if key == "file" && !png {
                    Source::File(path.into())
                } else {
                    Source::Image(path.into())
                };
                if !sources.contains(&item) {
                    sources.push(item)
                }
            }
        }
        if sources == self.sources && destinations == self.destinations {
            return false;
        }
        if self.destinations.is_empty()
            || self
                .target
                .as_ref()
                .is_some_and(|id| !destinations.contains(id))
        {
            self.target = destinations.first().cloned();
        }
        self.sources = sources;
        self.destinations = destinations;
        if self.review.take().is_some() {
            self.feedback = "Inputs changed. Review again".into()
        }
        true
    }

    fn confirm(&mut self) -> anyhow::Result<()> {
        self.refresh();
        self.scroll = 0;
        if let Some(text) = &self.review {
            let inputs = workspace::inputs()?;
            if let Some(id) = &self.target {
                anyhow::ensure!(
                    inputs
                        .iter()
                        .any(|i| i.component.is_none() && !i.dialog && i.id == *id),
                    "Destination disconnected"
                );
            }
            PROMPT.send(text)?;
            self.feedback = if let Some(id) = &self.target {
                workspace::call("pane.send", &json!({"id":id,"text":text,"paste":true}))?;
                format!("Pasted in {id} · review there to submit")
            } else {
                "Published on prompt".into()
            };
            self.review = None;
        } else {
            self.review = Some(context::compose(&self.draft, &self.sources)?);
            self.feedback.clear();
        }
        Ok(())
    }

    fn cycle(&mut self) -> anyhow::Result<()> {
        let choices = templates::choices()?;
        let original = self.original.get_or_insert_with(|| self.draft.clone());
        self.draft = choices.get(self.template).unwrap_or(original).clone();
        self.cursor = self.draft.len();
        self.scroll = 0;
        self.template = (self.template + 1) % (choices.len() + 1);
        Ok(())
    }

    fn insert(&mut self, text: &str) {
        let clean: String = text
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .collect();
        if self.draft.len() + clean.len() > 4096 {
            self.feedback = "Draft limit is 4 KiB".into();
            return;
        }
        self.original = None;
        self.template = 0;
        self.draft.insert_str(self.cursor, &clean);
        self.cursor += clean.len();
    }
}

impl Component for Builder {
    fn ports(&self) -> Ports {
        Ports::new()
            .input(FILE)
            .input(SCREENSHOT)
            .input(ERRORS)
            .input(LATEST)
            .input(DIFF)
            .input(TEXT_INPUT)
            .output(PROMPT)
    }
    fn message(&mut self, _: &PortMessage) -> bool {
        self.refresh()
    }
    fn disconnected(&mut self, _: &str) -> bool {
        self.refresh()
    }
    fn tick(&mut self) -> bool {
        self.refresh()
    }
    fn event(&mut self, event: Event) -> bool {
        let key = match event {
            Event::FocusGained => return self.refresh(),
            Event::Paste(text) if self.review.is_none() => {
                self.insert(&text);
                return true;
            }
            Event::Key(key)
                if key.kind == crossterm::event::KeyEventKind::Release
                    || (key.code == KeyCode::Enter
                        && key.kind == crossterm::event::KeyEventKind::Repeat) =>
            {
                return false;
            }
            Event::Key(key) => key,
            Event::Mouse(m) if m.kind == MouseEventKind::ScrollDown => {
                KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)
            }
            Event::Mouse(m) if m.kind == MouseEventKind::ScrollUp => {
                KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)
            }
            _ => return false,
        };
        self.feedback.clear();
        match key.code {
            KeyCode::Enter
                if key.modifiers.contains(KeyModifiers::SHIFT) && self.review.is_none() =>
            {
                self.insert("\n")
            }
            KeyCode::Enter => {
                if let Err(e) = self.confirm() {
                    self.feedback = e.to_string()
                }
            }
            KeyCode::Esc => {
                self.review = None;
                self.scroll = 0
            }
            KeyCode::Tab if !self.destinations.is_empty() => {
                let i = self
                    .destinations
                    .iter()
                    .position(|d| Some(d) == self.target.as_ref());
                self.target = i
                    .map_or_else(
                        || self.destinations.first(),
                        |i| self.destinations.get(i + 1),
                    )
                    .cloned();
            }
            KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
            KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            _ if self.review.is_some() => return false,
            KeyCode::Char('t') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Err(e) = self.cycle() {
                    self.feedback = e.to_string()
                }
            }
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.feedback = match templates::save(&self.draft) {
                    Ok(()) => "Template saved".into(),
                    Err(e) => e.to_string(),
                };
                self.original = None;
                self.template = 0;
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.insert(&c.to_string())
            }
            KeyCode::Home => {
                self.cursor = 0;
                self.scroll = 0
            }
            KeyCode::End => self.cursor = self.draft.len(),
            KeyCode::Left => {
                self.cursor = self
                    .draft
                    .floor_char_boundary(self.cursor.saturating_sub(1))
            }
            KeyCode::Right => self.cursor = self.draft.ceil_char_boundary(self.cursor + 1),
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor = self.draft.floor_char_boundary(self.cursor - 1);
                self.draft.remove(self.cursor);
            }
            KeyCode::Delete if self.cursor < self.draft.len() => {
                self.draft.remove(self.cursor);
            }
            _ => return false,
        }
        true
    }

    fn render(&mut self, buf: &mut Buffer) {
        let area = buf.area;
        buf.set_style(area, Style::default().bg(PANEL).fg(TEXT));
        let [title, context, body, feedback, hint] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(area);
        let reviewing = self.review.is_some();
        let label = if reviewing { "Review" } else { "Compose" };
        Line::from(format!(
            " {label} → {}",
            self.target.as_deref().unwrap_or("publish only")
        ))
        .bold()
        .fg(BLUE)
        .render(title, buf);
        let labels = self
            .sources
            .iter()
            .map(|s| match s {
                Source::Terminal(id) => id.clone(),
                Source::Text(name, _) => name.to_string(),
                Source::Image(_) => "PNG".to_owned(),
                Source::File(path) => std::path::Path::new(path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .replace(char::is_control, ""),
            })
            .collect::<Vec<_>>();
        let summary = if labels.is_empty() {
            "Connect a terminal, file or capture".to_owned()
        } else {
            labels.join(" · ")
        };
        Line::from(format!(" {summary}"))
            .fg(MUTED)
            .render(context, buf);
        let mut draft;
        let text = if let Some(review) = &self.review {
            review.as_str()
        } else {
            draft = self.draft.clone();
            draft.insert(self.cursor, '▏');
            &draft
        };
        let paragraph = Paragraph::new(text).wrap(widgets::Wrap { trim: false });
        if !body.is_empty() {
            let end = paragraph
                .line_count(body.width)
                .saturating_sub(body.height.into()) as u16;
            if !reviewing && self.cursor == self.draft.len() {
                self.scroll = end
            }
            self.scroll = self.scroll.min(end);
            paragraph.scroll((self.scroll, 0)).render(body, buf);
        }
        Line::from(format!(" {}", self.feedback))
            .fg(GREEN)
            .render(feedback, buf);
        let hint_text = match (reviewing, self.target.is_some()) {
            (true, true) => " ↵ paste + publish   esc edit",
            (true, false) => " ↵ publish   esc edit",
            _ => " ↵ review   tab target   ctrl+t templates   ctrl+s save",
        };
        Line::from(hint_text).fg(MUTED).render(hint, buf);
    }
}
