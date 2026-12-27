//! Web links and local file references in the terminal viewport.
mod files;
use super::Terminal;
pub(crate) use files::{FilePosition, FileReference};
use fux_vt::Hyperlink;

pub(super) fn is_web_link(link: &Hyperlink) -> bool {
    let uri = link.uri();
    // Bound the work per cell even for long, non-web OSC 8 destinations.
    ["https://", "http://"].iter().any(|prefix| {
        uri.get(..prefix.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
            && uri
                .as_bytes()
                .get(prefix.len())
                .is_some_and(|b| !matches!(b, b'/' | b'?' | b'#' | b' '))
    })
}

impl Terminal {
    pub(crate) fn web_link(&self, row: u16, col: u16) -> Option<&Hyperlink> {
        let screen = self.screen();
        let start = screen.history_len() - self.scroll_offset();
        let line = screen.rows().nth(start + usize::from(row))?;
        let col = usize::from(col);
        let link = line.link(col)?;
        if line.cell(col)?.attributes().hidden() || !is_web_link(link) {
            return None;
        }
        Some(link)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::buffer::render_clipped;
    use ratatui::{buffer::Buffer, layout::Rect, style::Modifier};

    #[test]
    fn links_follow_wide_glyphs_and_scrollback() {
        let mut term = Terminal::new(8, 2).unwrap();
        term.process_output(
            "\x1b]8;;https://example.org\x1b\\界x\x1b]8;;\x1b\\!\r\nnow\r\nlater".as_bytes(),
        )
        .unwrap();
        assert!(term.web_link(0, 0).is_none());
        term.scroll(1);
        for col in 0..3 {
            assert_eq!(term.web_link(0, col).unwrap().uri(), "https://example.org");
        }
        assert!(term.web_link(0, 3).is_none());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
        render_clipped(&term, (-2, 0), (8, 2), &mut buffer);
        assert!(buffer[(0, 0)].modifier.contains(Modifier::UNDERLINED));
        assert!(!buffer[(1, 0)].modifier.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn concealed_links_and_other_schemes_are_inert() {
        let mut term = Terminal::new(40, 1).unwrap();
        term.process_output(
            concat!(
                "\x1b]8;;file:///tmp/test\x07a",
                "\x1b]8;;javascript:alert(1)\x07b",
                "\x1b]8;;https://example.org\x07\x1b[8mc\x1b[28m",
                "\x1b]8;;\x07https://example.org",
            )
            .as_bytes(),
        )
        .unwrap();
        for col in 0..20 {
            assert!(term.web_link(0, col).is_none());
        }
    }
}
