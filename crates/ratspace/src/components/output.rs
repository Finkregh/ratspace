//! Private one-shot transfers. Keep file I/O in the existing API worker.
use anyhow::{Context, Result};
use ratspace_component::prelude::*;
use serde_json::json;

#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub(super) struct Destination {
    pub pane: String,
    pub app: Option<String>,
}

impl Destination {
    pub fn paste(&self, value: &str, file: bool, manual: bool) -> Result<String> {
        let origin = std::env::var("RATSPACE_PANE")?;
        if let Some(app) = &self.app {
            let mut params = json!({"id":app,"pane":self.pane,"output_from":origin,"auto_paste":true,"handoff":manual});
            params[if file { "path" } else { "text" }] = json!(value);
            let result = workspace::call("app.stage", &params)?;
            return Ok(if result["paste_requested"] == true {
                "Pasted into app"
            } else {
                "Press Ctrl+V in the connected app"
            }
            .into());
        }
        let text = value.replace('\t', "    ");
        workspace::call(
            "pane.send",
            &json!({"id":self.pane,"output_from":origin,"text":text,"paste":true,"visible":true}),
        )?;
        Ok("Pasted into terminal".into())
    }
}

// Use the last published value, so moving a selection or streaming logs never types by itself.
pub(super) fn shortcut(event: &Event, keys: &[&str]) -> bool {
    let Event::Key(key) = event else { return false };
    if key.code != KeyCode::Char('y') || key.modifiers != KeyModifiers::CONTROL {
        return false;
    }
    if key.kind != crossterm::event::KeyEventKind::Press {
        return true;
    }
    match send_latest(keys) {
        Ok(note) => super::automation::status("output", "done", &note),
        Err(e) => super::automation::status("output", "error", &e.to_string()),
    }
    true
}

fn send_latest(keys: &[&str]) -> Result<String> {
    let ports = workspace::call(
        "component.ports",
        &json!({"id":std::env::var("RATSPACE_PANE")?}),
    )?;
    let dest: Destination = serde_json::from_value(ports["destination"].clone())
        .context("Connect an output pane first")?;
    let (key, value) = keys
        .iter()
        .find_map(|&key| {
            ports["state"][key]
                .as_str()
                .filter(|v| !v.is_empty())
                .map(|v| (key, v))
        })
        .context("No output yet")?;
    dest.paste(value, matches!(key, "file" | "screenshot"), true)
}

pub(super) fn inputs() -> Result<(Vec<workspace::Input>, Option<Destination>)> {
    let mut result = workspace::call(
        "component.inputs",
        &json!({"id":std::env::var("RATSPACE_PANE")?,"route":true}),
    )?;
    if result.is_array() {
        return Ok((serde_json::from_value(result)?, None));
    }
    Ok((
        serde_json::from_value(result["inputs"].take())?,
        serde_json::from_value(result["destination"].take())?,
    ))
}
