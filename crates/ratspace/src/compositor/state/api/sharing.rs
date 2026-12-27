//! Text clipboard sharing is a two-sided, session-scoped opt-in. Never echo
//! received contents to other peers, and never send the pre-existing selection.
use super::{Request, RpcError, State, Value, json};
use crate::api::server::stream::Sample;
use ratspace_protocol::Kind;
use std::sync::Arc;
impl State {
    pub(super) fn configure_clipboard(&mut self, req: &Request) -> Result<Value, RpcError> {
        let enabled = req.params["enabled"]
            .as_bool()
            .ok_or_else(|| RpcError::invalid("expected enabled boolean"))?;
        if let Some(key) = req.params["target"].as_str() {
            let c = self
                .api
                .imports
                .get_mut(key)
                .ok_or_else(|| RpcError::not_found("workspace"))?;
            if let Some(s) = &c.sender {
                s.send(Kind::Clipboard, 0, &enabled)
                    .map_err(|_| RpcError::invalid("connection busy"))?;
            }
            c.clipboard = enabled;
        } else {
            self.api.share_clipboard = enabled;
        }
        Ok(json!({"enabled":enabled,"target":req.params["target"]}))
    }
    pub(in crate::compositor::state) fn sharing_clipboard(&self) -> bool {
        (self.api.share_clipboard && self.api.peers.iter().any(|p| p.clipboard))
            || self
                .api
                .imports
                .values()
                .any(|c| c.clipboard && c.sender.is_some())
    }
    pub(in crate::compositor::state) fn publish_clipboard(&self, text: Arc<str>) {
        if text.len() > 128 * 1024 || !self.sharing_clipboard() {
            return;
        }
        if self.api.share_clipboard {
            for p in &self.api.peers {
                if p.clipboard {
                    let _ = p.tx.try_send(Sample::Clipboard(text.clone()));
                }
            }
        }
        for c in self.api.imports.values().filter(|c| c.clipboard) {
            if let Some(s) = &c.sender {
                let _ = s.send(Kind::Clipboard, 0, text.as_ref());
            }
        }
    }
}
