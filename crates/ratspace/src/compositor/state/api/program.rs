//! CLI, OSC and interactive approvals share one attention and component path.
use super::{PaneId, Request, RpcError, State, Value, json};
use crate::terminal::status::{Report, State as Status};
use ratspace_component::ports::{PROGRAM_ATTENTION, PROGRAM_COMPLETED, PROGRAM_STATUS};

impl State {
    pub(super) fn api_report_status(&mut self, request: &Request) -> Result<Value, RpcError> {
        let id = PaneId::from_external(request.numeric_id("pane")?)
            .ok_or_else(|| RpcError::invalid("invalid pane id"))?;
        let mut report: Report = serde::Deserialize::deserialize(&request.params["status"])
            .map_err(|e| RpcError::new(-32602, format!("invalid status: {e}")))?;
        if let Some(args) = request.params.get("resume") {
            report.resume = serde::Deserialize::deserialize(args)
                .map_err(|_| RpcError::invalid("expected resume argument list"))?;
        }
        report.validate().map_err(RpcError::invalid)?;
        let pane = self
            .multiplexer
            .as_mut()
            .and_then(|mux| mux.pane_mut(id))
            .ok_or_else(|| RpcError::not_found("pane"))?;
        if !pane.is_open() || self.closing_panes.contains(&id) {
            return Err(RpcError::new(-32000, "pane is closing"));
        }
        if !report.resume.is_empty() && pane.terminal().is_none() {
            return Err(RpcError::invalid("resume requires a terminal pane"));
        }
        let statuses = pane.statuses_mut();
        let marker = |r: &Report| (r.state, r.progress);
        let before = statuses.indicator().map(marker);
        let save = !report.resume.is_empty() || statuses.resume().is_some();
        let changed = statuses.report(report);
        if changed {
            if before != statuses.indicator().map(marker) {
                self.queue_terminal_redraw();
            }
            if save {
                self.schedule_save();
            }
            self.publish_status(id);
        }
        Ok(json!({"changed": changed}))
    }

    pub(in crate::compositor::state) fn publish_status(&mut self, id: PaneId) {
        let Some(pane) = self.multiplexer.as_mut().and_then(|mux| mux.pane_mut(id)) else {
            return;
        };
        let statuses = pane.statuses_mut();
        if let Some((state, detail)) = statuses.take_change() {
            self.api.record(id, &format!("{state:?}"), detail);
        }
        let signals = statuses.signals();
        let current = json!(statuses.current());
        self.program_output(id, PROGRAM_STATUS, current);
        for report in signals {
            let port = if report.state == Status::Done {
                PROGRAM_COMPLETED
            } else {
                PROGRAM_ATTENTION
            };
            self.program_output(id, port, json!(report));
        }
    }

    pub(super) fn approval_changed(&mut self, id: PaneId, question: Option<&str>) {
        let Some(pane) = self.multiplexer.as_mut().and_then(|mux| mux.pane_mut(id)) else {
            return;
        };
        pane.statuses_mut().set_approval(question);
        self.publish_status(id);
        self.queue_terminal_redraw();
    }
}
