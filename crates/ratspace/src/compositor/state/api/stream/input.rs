use super::{PaneId, State};
use crossterm::event::{Event, MouseEventKind};

impl State {
    pub(super) fn stream_input(&mut self, id: PaneId, event: Event) {
        if self.visible_app(id).is_some() {
            return;
        }
        let Some(pane) = self.multiplexer.as_mut().and_then(|mux| mux.pane_mut(id)) else {
            return;
        };
        let Some(t) = pane.terminal_mut() else {
            if matches!(event, Event::Key(_) | Event::Mouse(_) | Event::Paste(_)) {
                pane.component_event(event);
            }
            return;
        };
        let bytes = match event {
            Event::Key(key) => crate::terminal::input::encode_key(key, t),
            Event::Paste(text) => {
                let mut bytes = Vec::new();
                fux_vt::keys::encode::paste(
                    &text,
                    t.screen().mode(fux_vt::Mode::BracketedPaste),
                    &mut bytes,
                );
                Some(bytes)
            }
            Event::Mouse(mouse) => {
                match mouse.kind {
                    MouseEventKind::ScrollUp => t.scroll(3),
                    MouseEventKind::ScrollDown => t.scroll(-3),
                    _ => return,
                }
                self.queue_terminal_redraw();
                return;
            }
            _ => None,
        };
        if let Some(bytes) = bytes {
            t.scroll_to_bottom();
            let _ = pane.write_to_shell(&bytes);
        }
    }
}
