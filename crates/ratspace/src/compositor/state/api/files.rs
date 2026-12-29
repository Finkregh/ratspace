//! Resolve pane ownership on the compositor thread. File and socket I/O stays on workers.
use super::{PaneId, State};
use crate::api::server::files::{Event, Host, Request, Selection, Target};
use anyhow::{Context, Result, ensure};

impl State {
    pub(super) fn file_event(&mut self, event: Event) {
        match event {
            Event::Resolve(request, reply) => {
                let _ = reply.send(self.file_target(request));
            }
            Event::Deliver(id, app, path, offer, reply) => {
                let result = (|| {
                    let pane = self
                        .multiplexer
                        .as_ref()
                        .and_then(|m| m.pane(id))
                        .context("pane closed")?;
                    ensure!(
                        pane.is_open()
                            && pane.remote().is_none()
                            && !self.closing_panes.contains(&id),
                        "pane closed"
                    );
                    let surface = self.visible_app(id).cloned();
                    ensure!(
                        app == surface.as_ref().map(|s| self.api.app_number(s)),
                        "paste destination changed"
                    );
                    if let (Some(surface), Some(app), Some(offer)) = (surface, app, offer) {
                        self.stage_paste(app, offer)?;
                        self.try_paste_app(id, surface, false);
                    } else {
                        ensure!(
                            pane.terminal().is_some(),
                            "drop onto a terminal or graphical app"
                        );
                        self.stream_input(id, crossterm::event::Event::Paste(path));
                    }
                    Ok(())
                })();
                let _ = reply.send(result);
            }
        }
    }

    fn file_target(&self, request: Request) -> Result<Target> {
        let id = PaneId::from_external(request.pane).context("invalid pane")?;
        let inbound = request.generation.is_some();
        if let Some(generation) = request.generation {
            let socket = &self.lease.as_ref().context("missing session")?.info.socket;
            ensure!(
                socket.file_name().and_then(|s| s.to_str()) == Some(&generation),
                "session changed"
            );
        }
        let pane = self
            .multiplexer
            .as_ref()
            .and_then(|m| m.pane(id))
            .filter(|p| p.is_open() && !self.closing_panes.contains(&id))
            .context("pane closed")?;
        if let Some(remote) = pane.remote() {
            ensure!(!inbound && !remote.dimmed(), "remote pane unavailable");
            let link = self
                .api
                .imports
                .get(&remote.key)
                .context("missing workspace")?;
            return Ok(Target::Remote(Host {
                key: remote.key.clone(),
                generation: remote.generation.clone(),
                pane: remote.id,
                paired: link.paired,
            }));
        }
        if inbound && request.selection.is_some() {
            ensure!(
                self.host
                    .components
                    .remote_reads
                    .contains(&crate::config::RemoteRead::ReadFile),
                "Enable read-file in components.remote_reads on the source host"
            );
        }
        let source = match request.selection {
            Some(Selection::Relative(_)) => Some(
                pane.working_directory()
                    .context("pane has no working directory")?,
            ),
            Some(Selection::Explorer) => {
                ensure!(
                    pane.component_name() == Some("explorer"),
                    "select a file in Explorer"
                );
                Some(
                    self.api.ports.state(id)["file"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .context("select a file in Explorer")?
                        .into(),
                )
            }
            None => None,
        };
        Ok(Target::Local {
            id,
            source,
            app: self.visible_app(id).map(|s| self.api.app_number(s)),
        })
    }
}
