//! Authorize the requesting component and route only its current inputs.
use super::{PaneId, State};
use crate::{
    api::server::source::{Lookup, Pending, Route},
    config::RemoteRead,
};
use anyhow::{Context, Result, ensure};
use ratspace_protocol::{COMPONENTS, INPUT, Kind, SOURCE_READS};
use std::{path::PathBuf, time::Instant};

const REQUIRED: u32 = SOURCE_READS | INPUT | COMPONENTS;

impl State {
    pub(super) fn resolve_input(&mut self, lookup: Lookup) {
        let answer = lookup.answer.clone();
        if let Err(e) = self.route_input(lookup) {
            let _ = answer.try_send(Err(e));
        }
    }

    fn route_input(&mut self, lookup: Lookup) -> Result<()> {
        let now = Instant::now();
        ensure!(now < lookup.deadline, "source request expired");
        let mux = self.multiplexer.as_ref().context("workspace unavailable")?;
        let component = PaneId::from_external(lookup.component)
            .and_then(|id| mux.pane(id))
            .filter(|p| {
                p.is_open() && p.component_name().is_some() && p.process_id() == Some(lookup.pid)
            })
            .context("only the running component can inspect its inputs")?;
        let pane = component
            .sources
            .iter()
            .find(|id| id.external() == lookup.source)
            .and_then(|id| mux.pane(*id))
            .filter(|p| p.is_open())
            .context("source is no longer connected")?;
        let Some(remote) = pane.remote() else {
            let dir = pane
                .working_directory()
                .context("source directory unavailable")?;
            let _ = lookup
                .answer
                .try_send(Ok(Route::Local(dir, lookup.read.query)));
            return Ok(());
        };
        ensure!(!remote.dimmed(), "source is offline");
        let host = remote.key.split_once(':').context("invalid host")?.0;
        let mut active = 0;
        for (key, link) in &mut self.api.imports {
            if key.split_once(':').is_some_and(|(other, _)| host == other) {
                link.reads.retain(|p| p.deadline > now);
                active += link.reads.len();
            }
        }
        ensure!(
            active < crate::session::SOURCE_LIMIT,
            "Source host busy, retry shortly"
        );
        let link = self
            .api
            .imports
            .get_mut(&remote.key)
            .context("source unavailable")?;
        ensure!(
            link.capabilities & REQUIRED == REQUIRED,
            "update Ratspace on the source host to read component inputs"
        );
        link.sender.as_ref().context("source is offline")?.send(
            Kind::Source,
            remote.id,
            &lookup.read,
        )?;
        link.reads.push(Pending {
            token: lookup.read.token,
            deadline: lookup.deadline,
            answer: lookup.answer,
        });
        Ok(())
    }

    pub(super) fn authorize_read(
        &self,
        caps: u32,
        id: u64,
        permission: RemoteRead,
    ) -> Result<PathBuf> {
        ensure!(
            caps & REQUIRED == REQUIRED && self.host.components.remote_reads.contains(&permission),
            "source host has not enabled this operation in components.remote_reads"
        );
        let pane = PaneId::from_external(id)
            .and_then(|id| self.multiplexer.as_ref()?.pane(id))
            .filter(|p| p.remote().is_none() && p.is_open())
            .context("source pane unavailable")?;
        pane.working_directory()
            .context("source directory unavailable")
    }
}
