//! Private one-shot transfers. Keep file I/O in the existing API worker.
use anyhow::Result;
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
