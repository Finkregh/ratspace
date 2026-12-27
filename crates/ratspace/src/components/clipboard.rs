//! Clipboard history menu, loaded once when it opens.
use super::monitor::{PANEL, TEXT};
use ratspace_component::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Entry {
    text: String,
}

struct Clipboard {
    entries: Vec<Entry>,
}

pub(super) fn run() -> anyhow::Result<()> {
    let entries = serde_json::from_value(workspace::call("clipboard.list", &json!({}))?)?;
    ratspace_component::run(Clipboard { entries })?;
    Ok(())
}

impl Component for Clipboard {
    fn render(&mut self, buf: &mut Buffer) {
        let area = buf.area;
        buf.set_style(area, Style::default().bg(PANEL).fg(TEXT));
        for (line, entry) in area.rows().zip(&self.entries) {
            Line::from(vec![" ".into(), entry.text.as_str().into()]).render(line, buf);
        }
    }
}
