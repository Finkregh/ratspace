use super::{Pos, Vi, continuation, height, last_col};
use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers as Mods};
use fux_vt::Screen;

fn glyph(screen: &Screen, pos: Pos) -> char {
    screen
        .rows()
        .nth(pos.0)
        .and_then(|row| row.cell(pos.1 as usize))
        .filter(|cell| !cell.attributes().hidden())
        .and_then(|cell| cell.shown().chars().next())
        .unwrap_or(' ')
}

fn class(c: char, big: bool) -> u8 {
    if c.is_whitespace() {
        0
    } else if big || c.is_alphanumeric() || c == '_' {
        1
    } else {
        2
    }
}

/// Step by a complete displayed character, crossing soft wraps as one line.
fn step(screen: &Screen, mut p: Pos, forward: bool, cross_lines: bool) -> Option<Pos> {
    let width = screen.window().cols();
    loop {
        if forward {
            if p.1 + 1 < width {
                p.1 += 1;
            } else if p.0 + 1 < screen.rows().len()
                && (cross_lines || screen.rows().nth(p.0)?.continues())
            {
                p = (p.0 + 1, 0);
            } else {
                return None;
            }
        } else if p.1 > 0 {
            p.1 -= 1;
        } else if p.0 > 0 && (cross_lines || screen.rows().nth(p.0 - 1)?.continues()) {
            p = (p.0 - 1, width - 1);
        } else {
            return None;
        }
        if !continuation(screen, p) {
            return Some(p);
        }
    }
}

pub(super) fn word_edge(screen: &Screen, mut p: Pos, forward: bool) -> Pos {
    let kind = class(glyph(screen, p), false);
    while let Some(next) = step(screen, p, forward, false) {
        if class(glyph(screen, next), false) != kind {
            break;
        }
        p = next;
    }
    p
}

impl Vi {
    pub(super) fn motion(&mut self, screen: &Screen, offset: &mut usize, event: KeyEvent) -> bool {
        let ctrl = event.modifiers.contains(Mods::CONTROL);
        let rows = height(screen);
        let top = screen.history_len().saturating_sub(*offset);
        let last = screen.rows().len() - 1;
        let (y, x) = self.cursor;
        let page = (rows as isize - 1).max(1);
        let half = (rows as isize / 2).max(1);
        let scroll = match event.code {
            PageUp => page,
            PageDown => -page,
            Char(c) if ctrl => match c {
                'b' => page,
                'f' => -page,
                'u' => half,
                'd' => -half,
                'y' => 1,
                'e' => -1,
                _ => return false,
            },
            _ => 0,
        };
        if scroll != 0 {
            *offset = offset
                .saturating_add_signed(scroll)
                .min(screen.history_len());
            if !matches!(event.code, Char('y' | 'e')) {
                self.cursor.0 = y.saturating_add_signed(-scroll).min(last);
            }
            self.clamp_to_view(screen, *offset);
            return true;
        }
        self.cursor = match event.code {
            Left | Char('h') => step(screen, self.cursor, false, false).unwrap_or(self.cursor),
            Right | Char('l') => step(screen, self.cursor, true, false).unwrap_or(self.cursor),
            Up | Char('k') => (y.saturating_sub(1), x),
            Down | Char('j') => ((y + 1).min(last), x),
            Char('g') => (0, 0),
            Char('G') => (last, 0),
            Char('H') => (top, 0),
            Char('M') => (top + rows / 2, 0),
            Char('L') => (top + rows - 1, 0),
            Home | Char('0') => (y, 0),
            End | Char('$') => (y, last_col(screen, y)),
            Char('^') => (
                y,
                (0..screen.window().cols())
                    .find(|&col| !glyph(screen, (y, col)).is_whitespace())
                    .unwrap_or(0),
            ),
            Char(c @ ('w' | 'b' | 'e' | 'W' | 'B' | 'E')) => self.word(screen, c),
            _ => return false,
        };
        true
    }

    fn word(&self, screen: &Screen, command: char) -> Pos {
        let big = command.is_uppercase();
        let command = command.to_ascii_lowercase();
        let forward = command != 'b';
        let mut p = self.cursor;
        let mut kind = class(glyph(screen, p), big);
        let mut started = command == 'w';
        while let Some(next) = step(screen, p, forward, true) {
            let next_kind = class(glyph(screen, next), big);
            let boundary = kind != next_kind
                || (next.0 != p.0
                    && !screen
                        .rows()
                        .nth(next.0.min(p.0))
                        .is_some_and(|row| row.continues()));
            if started && boundary {
                if command == 'w' && next_kind != 0 {
                    return next;
                }
                if command != 'w' && kind != 0 {
                    return p;
                }
            }
            started = true;
            kind = next_kind;
            p = next;
        }
        p
    }

    pub(super) fn find_char(
        &mut self,
        screen: &Screen,
        command: char,
        target: char,
        reverse: bool,
    ) {
        let forward = command.is_lowercase() ^ reverse;
        let mut p = self.cursor;
        while let Some(next) = step(screen, p, forward, false) {
            if glyph(screen, next) == target {
                self.cursor = if matches!(command, 't' | 'T') {
                    p
                } else {
                    next
                };
                break;
            }
            p = next;
        }
    }
}
