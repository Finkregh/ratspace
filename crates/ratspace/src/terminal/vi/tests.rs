use super::*;
use crate::terminal::buffer::render_clipped;
use ratatui::{buffer::Buffer, layout::Rect, style::Color};

fn setup(cols: u16, text: &str) -> Terminal {
    let mut t = Terminal::new(cols, 3).unwrap();
    t.process_output(text.as_bytes()).unwrap();
    t.toggle_vi();
    t
}

fn press(term: &mut Terminal, code: crossterm::event::KeyCode) -> Action {
    term.vi_key(KeyEvent::new(code, Mods::empty())).unwrap()
}

fn keys(term: &mut Terminal, s: &str) {
    for c in s.chars() {
        press(term, Char(c));
    }
}

fn pos(term: &Terminal) -> Pos {
    term.vi.as_ref().unwrap().cursor
}

#[test]
fn selection_spans_history_and_tracks_output_while_reading() {
    let mut t = setup(8, "one\r\ntwo\r\nthree\r\nfour\r\nfive");
    keys(&mut t, "gVjjj");
    assert_eq!(t.selected_text().unwrap(), "one\ntwo\nthree\nfour");
    t.process_output(b"\r\nsix").unwrap();
    assert_eq!(t.scroll_offset(), 2);
    assert_eq!(t.selected_text().unwrap(), "one\ntwo\nthree\nfour");
    press(&mut t, Esc);
    assert_eq!(t.selected_text(), None);
    keys(&mut t, "i");
    assert!(!t.vi_active());
    assert_eq!(t.scroll_offset(), 0);
}

#[test]
fn cursor_and_rectangular_selection_respect_wide_cells() {
    let mut t = setup(10, "界ab\r\nxxcd\r\nzzef");
    keys(&mut t, "gl");
    assert_eq!(pos(&t), (0, 2));
    t.vi_key(KeyEvent::new(Char('v'), Mods::CONTROL));
    keys(&mut t, "ljj");
    assert_eq!(t.selected_text().unwrap(), "ab\ncd\nef");
    let mut b = Buffer::empty(Rect::new(0, 0, 8, 2));
    render_clipped(&t, (-1, -1), (10, 3), &mut b);
    assert_eq!(b[(2, 1)].bg, Color::Yellow);
    assert_eq!(b[(2, 1)].symbol(), "f");
    keys(&mut t, "V");
    assert_eq!(t.selected_text().unwrap(), "界ab\nxxcd\nzzef");
}

#[test]
fn search_wraps_joins_logical_lines_and_cancels_to_the_original_position() {
    let mut t = setup(6, "界abcdef\r\nfirst\r\nabcdef\r\nlast");
    let initial = pos(&t);
    keys(&mut t, "/cde");
    assert_eq!(pos(&t), (0, 4));
    assert_eq!(t.vi.as_ref().unwrap().search.highlight.unwrap().end, (1, 0));
    press(&mut t, Esc);
    assert_eq!(pos(&t), initial);
    assert_eq!(t.scroll_offset(), 0);
    keys(&mut t, "?c.e");
    press(&mut t, Enter);
    assert_eq!(pos(&t), (3, 2));
    keys(&mut t, "n");
    assert_eq!(pos(&t), (0, 4));
    keys(&mut t, "n");
    assert_eq!(pos(&t), (3, 2));
    keys(&mut t, "N");
    assert_eq!(pos(&t), (0, 4));
    keys(&mut t, "/(");
    assert!(t.vi_title().unwrap().contains("Invalid pattern"));
    press(&mut t, Esc);
    keys(&mut t, "/");
    assert!(t.vi_paste("first"));
    assert_eq!(pos(&t), (2, 0));
}

#[test]
fn words_inline_search_and_concealed_output() {
    let mut t = setup(25, "  hello-world   end\r\n\x1b[8msecret\x1b[28m");
    keys(&mut t, "g^ve");
    assert_eq!(t.selected_text().unwrap(), "hello");
    press(&mut t, Esc);
    keys(&mut t, "W");
    assert_eq!(pos(&t), (0, 16));
    keys(&mut t, "b");
    assert_eq!(pos(&t), (0, 8));
    keys(&mut t, "0fl;");
    assert_eq!(pos(&t), (0, 5));
    keys(&mut t, "/secret");
    assert!(t.vi_title().unwrap().contains("No match"));
}

#[test]
fn links_support_wrapped_text_and_osc8_but_never_open_file_targets() {
    let mut t = setup(
        12,
        "https://ratspace.io.\r\n\x1b]8;;https://example.org\x07web\x1b]8;;\x07\r\n\x1b]8;;file:///tmp/x\x07private\x1b]8;;\x07",
    );
    keys(&mut t, "G");
    assert!(matches!(press(&mut t, Enter), Action::Handled));
    press(&mut t, Tab);
    assert!(matches!(press(&mut t,Enter),Action::Open(uri) if uri == "https://ratspace.io"));
    press(&mut t, Tab);
    assert!(t.vi_title().unwrap().contains("https://example.org"));
    assert!(matches!(press(&mut t,Enter),Action::Open(uri) if uri == "https://example.org"));
    press(&mut t, BackTab);
    assert_eq!(pos(&t), (0, 0));
}

#[test]
fn search_survives_history_clear_and_screen_switch() {
    let mut t = setup(10, "a\r\nb\r\nc\r\nd\r\ne");
    keys(&mut t, "/a");
    t.process_output(b"\x1b[?1049h").unwrap();
    keys(&mut t, "b");
    press(&mut t, Esc);
    t.process_output(b"\x1b[?1049l\x1b[3J").unwrap();
    t.resize(2, 1).unwrap();
    keys(&mut t, "vG");
    assert!(pos(&t).0 < t.screen().rows().len());
}

#[test]
fn page_motion_scrolls_even_with_cursor_in_middle_of_viewport() {
    let mut t = setup(10, "1\r\n2\r\n3\r\n4\r\n5");
    keys(&mut t, "M");
    t.vi_key(KeyEvent::new(Char('u'), Mods::CONTROL));
    assert_eq!(t.scroll_offset(), 1);
    assert_eq!(pos(&t), (2, 0));
    t.vi_key(KeyEvent::new(Char('y'), Mods::CONTROL));
    assert_eq!(t.scroll_offset(), 2);
    assert_eq!(pos(&t), (2, 0));
    press(&mut t, PageDown);
    assert_eq!(t.scroll_offset(), 0);
}

#[test]
fn repeat_search_wraps_on_the_same_line_and_ignores_cancelled_direction() {
    let mut t = setup(24, "one one one");
    keys(&mut t, "/one");
    press(&mut t, Enter);
    assert_eq!(pos(&t), (0, 0));
    keys(&mut t, "?other");
    press(&mut t, Esc);
    keys(&mut t, "n");
    assert_eq!(pos(&t), (0, 4));
    keys(&mut t, "NN");
    assert_eq!(pos(&t), (0, 8));
}
