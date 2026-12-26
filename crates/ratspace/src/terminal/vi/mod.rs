//! Keyboard review of the live VT grid. Row zero is the oldest retained row.
mod motion;
mod search;

use super::{Terminal, selection::Selection};
use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers as Mods};
use fux_vt::Screen;
use search::Search;

type Pos = (usize, u16);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Character,
    Line,
    Block,
    Word,
}

pub(crate) enum Action {
    Handled,
    Repeat,
    Exit,
    Copy,
    Open(String),
}

pub(crate) struct Vi {
    pub(super) cursor: Pos,
    pub(super) selection: Option<Selection>,
    anchor: Option<(Pos, Kind)>,
    pub(super) search: Search,
    title: String,
    find: Option<char>,
    last_find: Option<(char, char)>,
    hint: Option<String>,
}

impl Terminal {
    pub(crate) fn vi_active(&self) -> bool {
        self.vi.is_some()
    }

    pub(crate) fn vi_title(&self) -> Option<&str> {
        self.vi.as_ref().map(|vi| vi.title.as_str())
    }

    pub(crate) fn toggle_vi(&mut self) {
        self.selection = None;
        if self.vi.take().is_some() {
            self.scroll_to_bottom();
            return;
        }
        let screen = self.screen();
        let (row, col) = screen.cursor_position();
        let top = screen.history_len() - self.scroll_offset();
        let mut vi = Vi {
            cursor: (top + usize::from(row), col),
            selection: None,
            anchor: None,
            search: Search::default(),
            title: "VI".into(),
            find: None,
            last_find: None,
            hint: None,
        };
        vi.clamp_to_view(screen, self.scroll_offset());
        self.vi = Some(Box::new(vi));
    }

    pub(crate) fn vi_key(&mut self, event: KeyEvent) -> Option<Action> {
        let vi = self.vi.as_mut()?;
        let screen = self.emulator.screen();
        let action = vi.handle(screen, &mut self.scroll_offset, event);
        if matches!(action, Action::Exit) {
            self.toggle_vi();
        } else {
            vi.update(screen, &mut self.scroll_offset);
        }
        Some(action)
    }

    pub(crate) fn vi_paste(&mut self, text: &str) -> bool {
        let Some(vi) = &mut self.vi else { return false };
        if vi.search.editing() {
            let screen = self.emulator.screen();
            vi.search.insert(text, screen, &mut vi.cursor);
            vi.update(screen, &mut self.scroll_offset);
        }
        true
    }

    pub(crate) fn clear_vi_selection(&mut self) {
        if let Some(vi) = &mut self.vi {
            vi.anchor = None;
            vi.selection = None;
            vi.update_title();
        }
    }
}

fn height(screen: &Screen) -> usize {
    screen.window().rows() as usize
}

impl Vi {
    fn handle(&mut self, screen: &Screen, offset: &mut usize, event: KeyEvent) -> Action {
        self.hint = None;
        let ctrl = event.modifiers.contains(Mods::CONTROL);
        if self.search.editing() {
            self.search.key(event, screen, &mut self.cursor, offset);
            return Action::Handled;
        }
        if let Some(command) = self.find.take() {
            if let Char(c) = event.code {
                self.last_find = Some((command, c));
                self.find_char(screen, command, c, false);
            }
            return Action::Handled;
        }
        match event.code {
            Char('i') if !ctrl => return Action::Exit,
            Char('c') if ctrl => return Action::Exit,
            Esc => {
                self.anchor = None;
                self.search.clear_highlight();
            }
            Char('v' | 'V') => {
                let kind = if ctrl {
                    Kind::Block
                } else if event.modifiers.contains(Mods::ALT) {
                    Kind::Word
                } else if event.code == Char('V') {
                    Kind::Line
                } else {
                    Kind::Character
                };
                self.anchor = match self.anchor {
                    Some((_, active)) if active == kind => None,
                    Some((anchor, _)) => Some((anchor, kind)),
                    None => Some((self.cursor, kind)),
                };
            }
            Char('y' | 'Y') if !ctrl => {
                if event.code == Char('Y') {
                    self.anchor = Some((self.cursor, Kind::Character));
                    self.cursor.1 = last_col(screen, self.cursor.0);
                }
                return Action::Copy;
            }
            Char('/' | '?') => self
                .search
                .start(event.code == Char('?'), self.cursor, *offset),
            Char('n' | 'N') if !ctrl => {
                self.search
                    .next(screen, &mut self.cursor, event.code == Char('N'));
                return Action::Repeat;
            }
            Char('f' | 'F' | 't' | 'T') if !ctrl => {
                if let Char(command) = event.code {
                    self.find = Some(command);
                }
            }
            Char(';' | ',') => {
                if let Some((command, c)) = self.last_find {
                    self.find_char(screen, command, c, event.code == Char(','));
                }
                return Action::Repeat;
            }
            Tab | BackTab => {
                let reverse = event.code == BackTab || event.modifiers.contains(Mods::SHIFT);
                if self.search.jump_link(screen, &mut self.cursor, reverse) {
                    self.hint = self.search.link(screen, self.cursor);
                }
                return Action::Repeat;
            }
            Enter => {
                if let Some(uri) = self.search.link(screen, self.cursor) {
                    return Action::Open(uri);
                }
            }
            Char('z') => {
                *offset = screen
                    .history_len()
                    .saturating_sub(self.cursor.0.saturating_sub(height(screen) / 2))
            }
            _ if self.motion(screen, offset, event) => return Action::Repeat,
            _ => {}
        }
        Action::Handled
    }

    fn update(&mut self, screen: &Screen, offset: &mut usize) {
        let top = screen.history_len().saturating_sub(*offset);
        let top = top.clamp(
            self.cursor.0.saturating_sub(height(screen) - 1),
            self.cursor.0,
        );
        *offset = screen.history_len().saturating_sub(top);
        self.clamp_to_view(screen, *offset);
        self.update_title();
    }

    fn update_title(&mut self) {
        self.title.clear();
        self.title.push_str(match self.anchor {
            Some((_, Kind::Line)) => "VISUAL LINE",
            Some((_, Kind::Block)) => "VISUAL BLOCK",
            Some((_, Kind::Word)) => "VISUAL WORD",
            Some(_) => "VISUAL",
            None => "VI",
        });
        if let Some(command) = self.find {
            self.title.push(' ');
            self.title.push(command);
        }
        if let Some(uri) = &self.hint {
            self.title.push_str("  Enter  ");
            self.title
                .extend(uri.chars().filter(|c| !c.is_control()).take(256));
        }
        self.search.title(&mut self.title);
    }

    pub(super) fn clamp_to_view(&mut self, screen: &Screen, offset: usize) {
        let top = screen.history_len().saturating_sub(offset);
        self.cursor.0 = self.cursor.0.clamp(top, top + height(screen) - 1);
        self.cursor.1 = self.cursor.1.min(screen.window().cols() - 1);
        if continuation(screen, self.cursor) {
            self.cursor.1 = self.cursor.1.saturating_sub(1);
        }
        self.selection = self.anchor.map(|(anchor, kind)| {
            let mut start = anchor.min(self.cursor);
            let mut end = anchor.max(self.cursor);
            match kind {
                Kind::Line => {
                    start.1 = 0;
                    end.1 = u16::MAX;
                }
                Kind::Block => {
                    if start.1 > end.1 {
                        std::mem::swap(&mut start.1, &mut end.1);
                    }
                }
                Kind::Word => {
                    start = motion::word_edge(screen, start, false);
                    end = motion::word_edge(screen, end, true);
                }
                Kind::Character => {}
            }
            Selection {
                start,
                end,
                block: kind == Kind::Block,
            }
        });
    }

    pub(super) fn output(&mut self, screen: &Screen, offset: usize, lost: usize) {
        self.cursor.0 = self.cursor.0.saturating_sub(lost);
        if let Some((anchor, _)) = &mut self.anchor {
            anchor.0 = anchor.0.saturating_sub(lost);
        }
        if self
            .anchor
            .is_some_and(|(anchor, _)| anchor.0 >= screen.rows().len())
        {
            self.anchor = None;
            self.update_title();
        }
        if self.hint.take().is_some() {
            self.update_title();
        }
        self.search.invalidate(lost, screen);
        self.clamp_to_view(screen, offset);
    }

    pub(super) fn resized(&mut self, screen: &Screen, offset: usize) {
        self.anchor = None;
        self.search = Search::default();
        self.hint = None;
        self.clamp_to_view(screen, offset);
        self.update_title();
    }
}

fn continuation(screen: &Screen, pos: Pos) -> bool {
    screen
        .rows()
        .nth(pos.0)
        .and_then(|row| row.cell(pos.1 as usize))
        .is_some_and(|cell| cell.is_wide_continuation())
}

fn last_col(screen: &Screen, y: usize) -> u16 {
    let Some(row) = screen.rows().nth(y) else {
        return 0;
    };
    (0..screen.window().cols())
        .rev()
        .find(|&x| {
            row.cell(x as usize).is_some_and(|c| {
                !c.attributes().hidden() && !c.is_wide_continuation() && c.shown() != " "
            })
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests;
