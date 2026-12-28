//! Clipboard copies requested by programs with OSC 52.
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use fux_vt::Kept;

/// A clipboard copy requested by a program.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Copied {
    Text(String),
    TooLarge,
}

/// Decodes an OSC 52 set request, or returns `None` when it should be ignored.
// https://invisible-island.net/xterm/ctlseqs/ctlseqs.html
pub(super) fn decode(selection: &[u8], data: Kept<'_>) -> Option<Copied> {
    let is_clipboard = selection.is_empty() || selection.contains(&b'c');
    if !is_clipboard {
        return None;
    }
    if data.cut {
        return Some(Copied::TooLarge);
    }
    let engine = if data.bytes.ends_with(b"=") {
        STANDARD
    } else {
        STANDARD_NO_PAD
    };
    let decoded = engine.decode(data.bytes).ok()?;
    let text = String::from_utf8(decoded).ok()?;
    if text.is_empty() {
        return None;
    }
    Some(Copied::Text(text))
}
