use super::{Action, Entry, Name, Picker, Target};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};

pub(super) struct Rename {
    pub target: Target,
    pub draft: String,
}

impl Rename {
    pub fn new(target: Target) -> Self {
        Self {
            target,
            draft: String::new(),
        }
    }
}

impl Picker {
    pub(super) fn edit_name(&mut self, event: Event) -> Action {
        let key = match event {
            Event::Resize(..) => return Action::Redraw,
            Event::Key(key) if key.kind != KeyEventKind::Release => key,
            _ => return Action::Ignore,
        };
        let edit = self.renaming.as_mut().unwrap();
        self.message = None;
        match key.code {
            KeyCode::Esc => self.renaming = None,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.renaming = None
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                edit.draft.clear()
            }
            KeyCode::Backspace => {
                edit.draft.pop();
            }
            KeyCode::Char(c)
                if (key.modifiers - KeyModifiers::SHIFT).is_empty()
                    && c.is_ascii()
                    && !c.is_ascii_control() =>
            {
                // Keep invalid input visible so Enter never silently submits a
                // shortened name, even when pasting a long string.
                if edit.draft.len() < 128 {
                    edit.draft.push(c);
                }
            }
            KeyCode::Enter if key.kind == KeyEventKind::Press => {
                let Ok(name) = edit.draft.parse::<Name>() else {
                    self.message = Some(
                        if edit.draft.is_empty() {
                            "Enter a new name"
                        } else if edit.draft.len() > 32 {
                            "Max 32 characters"
                        } else {
                            "Invalid session name"
                        }
                        .into(),
                    );
                    return Action::Redraw;
                };
                if let Err(error) = edit.target.rename(&name) {
                    self.message = Some(error.to_string());
                    return Action::Redraw;
                }
                let row = &mut self.sessions[self.selected];
                if self.current.as_ref() == Some(row.name()) {
                    self.current = Some(name.clone());
                }
                match row {
                    Entry::Live(info) => info.name = name,
                    Entry::Saved(old) => *old = name,
                }
                self.renaming = None;
            }
            _ => return Action::Ignore,
        }
        Action::Redraw
    }
}
