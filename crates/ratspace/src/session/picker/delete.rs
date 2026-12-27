use super::{Action, Picker};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};

impl Picker {
    pub(super) fn confirm_delete(&mut self, event: Event) -> Action {
        let key = match event {
            Event::Resize(..) => return Action::Redraw,
            Event::Key(key) if key.kind == KeyEventKind::Press => key,
            _ => return Action::Ignore,
        };
        match key.code {
            KeyCode::Char('y' | 'Y')
                if self.confirmation_visible
                    && (key.modifiers - KeyModifiers::SHIFT).is_empty() =>
            {
                let delete = self.deleting.take().unwrap();
                match delete.delete() {
                    Ok(()) => {
                        self.sessions.remove(self.selected);
                        self.selected = self.selected.min(self.count().saturating_sub(1));
                    }
                    Err(e) => self.message = Some(e.to_string()),
                }
            }
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('n' | 'N') => self.deleting = None,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.deleting = None
            }
            _ => return Action::Ignore,
        }
        Action::Redraw
    }
}
