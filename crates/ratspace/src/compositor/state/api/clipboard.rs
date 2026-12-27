//! Clipboard history methods. Entries carry previews, never the full text.
use super::{Request, RpcError, State, Value, json};
use crate::compositor::state::clipboard::Preview;
use anyhow::Result;

fn entry(preview: &Preview) -> Value {
    json!({
        "id": format!("clip-{}", preview.id),
        "text": preview.text,
        "lines": preview.lines,
    })
}

fn entry_id(request: &Request) -> Result<i64, RpcError> {
    i64::try_from(request.numeric_id("clip")?).map_err(|_| RpcError::invalid("invalid clip id"))
}

impl State {
    pub(super) fn api_list_clipboard(&self) -> Result<Value> {
        Ok(self.clipboard.entries()?.iter().map(entry).collect())
    }

    pub(super) fn api_select_clipboard(&mut self, request: &Request) -> Result<Value, RpcError> {
        if !self.select_entry(entry_id(request)?)? {
            return Err(RpcError::not_found("clipboard entry"));
        }
        Ok(json!({"selected": true}))
    }

    pub(super) fn api_delete_clipboard(&mut self, request: &Request) -> Result<Value, RpcError> {
        if !self.clipboard.delete_entry(entry_id(request)?)? {
            return Err(RpcError::not_found("clipboard entry"));
        }
        Ok(json!({"deleted": true}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_has_a_prefixed_id_and_its_preview() {
        let preview = Preview {
            id: 7,
            text: "one\ntwo".into(),
            lines: 2,
        };
        assert_eq!(
            entry(&preview),
            json!({"id": "clip-7", "text": "one\ntwo", "lines": 2})
        );
    }

    #[test]
    fn entry_id_accepts_only_ids_from_the_list() {
        let parse = |id: &str| {
            entry_id(&Request {
                jsonrpc: "2.0".into(),
                id: json!(1),
                method: "clipboard.select".into(),
                params: json!({"id": id}),
            })
        };
        assert_eq!(parse("clip-7").unwrap(), 7);
        for id in [
            "7",
            "pane-7",
            "clip-0",
            "clip--7",
            "clip-9223372036854775808",
        ] {
            assert_eq!(parse(id).unwrap_err().code, -32602, "{id}");
        }
    }
}
