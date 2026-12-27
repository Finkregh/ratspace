//! Project remote resources into ordinary local layout leaves. Ownership stays
//! on the original host. Never re-export a projected leaf.
use super::{Kind, PaneId, State, Value, json};
use crate::{
    api::server::Dispatch,
    multiplexer::{Pane, SplitAxis},
    session::remote::{Connection, Event, Message, Opened},
};
use anyhow::{Context, Result, ensure};
use ratspace_client::{Change, model::Workspace};
use rustc_hash::FxHashMap;
use smithay::reexports::calloop::channel;

impl State {
    pub(super) fn import_workspace(
        &mut self,
        opened: Opened,
        tx: channel::Sender<Dispatch>,
    ) -> Result<Value> {
        let key = opened.key.clone();
        ensure!(
            !self.api.imports.contains_key(&key),
            "workspace already imported"
        );
        ensure!(self.api.imports.len() < 16, "too many remote workspaces");
        let meta = opened.meta.clone();
        ensure!(
            !self
                .api
                .imports
                .values()
                .any(|c| c.generation == meta.generation),
            "session already imported"
        );
        ensure!(
            self.lease
                .as_ref()
                .and_then(|l| l.info.socket.file_name())
                .and_then(|s| s.to_str())
                != Some(&meta.generation),
            "cannot import a session into itself"
        );
        self.api
            .imports
            .insert(key.clone(), Connection::start(opened, tx)?);
        if let Err(e) = self.project(&key, &meta, true) {
            let _ = self.disconnect_workspace(&key);
            return Err(e);
        }
        Ok(
            json!({"target":key,"session":meta.session,"tabs":meta.tabs.len(),"panes":meta.panes.len()}),
        )
    }

    pub(super) fn imported_workspaces(&self) -> Value {
        Value::Array(
            self.api
                .imports
                .iter()
                .map(|(key, c)| json!({"target":key,"connected":c.sender.is_some(),"clipboard":c.clipboard,"transport":if c.paired{"p2p"}else{"ssh"},"forwards":c.forwards.iter().map(|(local,f)|json!({"local":local,"remote":f.remote})).collect::<Vec<_>>()}))
                .collect(),
        )
    }

    pub(super) fn disconnect_workspace(&mut self, key: &str) -> Result<Value> {
        self.api
            .imports
            .remove(key)
            .context("workspace is not imported")?;
        for (_, id) in self.remote_ids(key) {
            self.finish_close_pane(id)?;
        }
        Ok(json!({"disconnected":key}))
    }
    fn remote_ids(&self, key: &str) -> FxHashMap<u64, PaneId> {
        self.multiplexer
            .iter()
            .flat_map(|m| m.panes())
            .filter_map(|(id, p)| {
                let r = p.remote()?;
                (r.key == key).then_some((r.id, id))
            })
            .collect()
    }
    pub(super) fn import_event(&mut self, event: Event) {
        let Event {
            key,
            epoch,
            message,
            done,
        } = event;
        let Some(c) = self.api.imports.get_mut(&key).filter(|c| c.epoch == epoch) else {
            return;
        };
        let result = match message {
            Message::Update(Change::Workspace(meta)) => self.project(&key, &meta, false),
            Message::Update(Change::Grid(id, update)) => {
                let target = self.multiplexer.as_mut().and_then(|mux| {
                    mux.panes_mut()
                        .find_map(|p| p.remote_mut().filter(|r| r.id == id && r.key == key))
                });
                if let Some(r) = target {
                    if r.update(update).is_err() {
                        return;
                    }
                }
                if let Some(tx) = &c.sender {
                    let _ = tx.ack(id);
                }
                self.queue_terminal_redraw();
                Ok(())
            }
            Message::Update(Change::Other(packet)) => {
                match packet.kind {
                    ratspace_protocol::Kind::Clipboard if c.clipboard => {
                        if let Ok(text) = serde_json::from_slice::<String>(&packet.bytes) {
                            self.accept_clipboard(text);
                        }
                    }
                    ratspace_protocol::Kind::Port => {
                        if let Some(id) = self.remote_ids(&key).get(&packet.pane)
                            && let Ok(msg) = serde_json::from_slice(&packet.bytes)
                        {
                            self.imported_output(*id, msg);
                        }
                    }
                    ratspace_protocol::Kind::Notice => {
                        use crate::notifications::{Incoming, Notification, clean};
                        if let Ok(n) = serde_json::from_slice::<Notification>(&packet.bytes) {
                            let pane = n
                                .pane
                                .as_deref()
                                .and_then(|s| s.strip_prefix("pane-")?.parse::<u64>().ok())
                                .and_then(|i| self.remote_ids(&key).get(&i).copied())
                                .map(PaneId::external);
                            let content = Notification {
                                app: format!("{} · {key}", clean(&n.app, 80)),
                                summary: clean(&n.summary, 160),
                                body: clean(&n.body, 1024),
                                kind: n.kind,
                                urgent: n.urgent,
                                pane,
                                ..Default::default()
                            };
                            self.inbox.notify(
                                Incoming {
                                    content,
                                    ..Default::default()
                                },
                                std::time::Instant::now(),
                            );
                            self.notifications_changed();
                        }
                    }
                    _ => {}
                }
                Ok(())
            }
            Message::Offline | Message::Replaced => {
                c.sender = None;
                c.forwards.clear();
                c.visible.clear();
                c.ports.clear();
                if let Some(mux) = &mut self.multiplexer {
                    for p in mux.panes_mut() {
                        if let Some(r) = p.remote_mut().filter(|r| r.key == key) {
                            r.sender = None;
                            r.fit();
                        }
                    }
                }
                self.queue_terminal_redraw();
                self.notify(
                    Kind::Warning,
                    if matches!(message, Message::Replaced) {
                        "Session replaced. Import again"
                    } else {
                        "Workspace offline"
                    },
                    &key,
                    None,
                );
                Ok(())
            }
            Message::Resumed(sender, meta) => {
                if c.clipboard {
                    let _ = sender.send(ratspace_protocol::Kind::Clipboard, 0, &true);
                }
                c.sender = Some(sender);
                self.notify(Kind::Success, "Workspace reconnected", &key, None);
                self.project(&key, &meta, false)
            }
        };
        if let Err(e) = result {
            self.notify(Kind::Warning, "Remote workspace", e.to_string(), None);
        }
        let _ = done.send(());
    }

    fn project(&mut self, key: &str, meta: &Workspace, initial: bool) -> Result<()> {
        let mut ids = self.remote_ids(key);
        let gone = ids
            .iter()
            .filter(|(n, _)| !meta.panes.iter().any(|p| p.id == **n))
            .map(|(_, i)| *i)
            .collect::<Vec<_>>();
        let link = self.api.imports.get(key).context("disconnected")?;
        let tx = link.sender.as_ref().context("disconnected")?;
        ensure!(
            meta.generation == link.generation,
            "session identity changed"
        );
        let mux = self.multiplexer.as_mut().context("workspace unavailable")?;
        let previous = mux.active_pane_id();
        let mut first = None;
        let mut added = vec![];
        for tab in &meta.tabs {
            let mut index = tab
                .panes
                .iter()
                .find_map(|n| mux.tab_for_pane(*ids.get(n)?));
            let new_tab = index.is_none();
            for n in &tab.panes {
                if link.removed.contains(n) {
                    continue;
                }
                let Some(info) = meta.panes.iter().find(|p| p.id == *n) else {
                    continue;
                };
                if let Some(id) = ids.get(n) {
                    if let Some(pane) = mux.pane_mut(*id) {
                        pane.remote_meta(info);
                        if let Some(remote) = pane.remote_mut() {
                            remote.sender = Some(tx.clone());
                        }
                    }
                    continue;
                }
                let pane = Pane::imported(key, &meta.host, &meta.generation, info, tx.clone());
                let id = if let Some(i) = index {
                    let axis = if info.area.y > 0 {
                        SplitAxis::TopBottom
                    } else {
                        SplitAxis::LeftRight
                    };
                    mux.split_tab(i, pane, axis)
                        .context("cannot split imported tab")?
                } else {
                    let id = mux.add_tab(pane);
                    index = mux.tab_for_pane(id);
                    for _ in 0..4 {
                        if mux.layout_mode().name() == tab.layout {
                            break;
                        }
                        mux.cycle_layout();
                    }
                    id
                };
                if new_tab && info.floating {
                    mux.select_pane_anywhere(id);
                    mux.toggle_active_floating();
                }
                first.get_or_insert(id);
                ids.insert(*n, id);
                added.push((id, info));
            }
        }
        for (id, info) in &added {
            if let Some(p) = mux.pane_mut(*id) {
                p.sources = info
                    .sources
                    .iter()
                    .filter_map(|n| ids.get(n).copied())
                    .filter(|p| p != id)
                    .collect();
            }
        }
        for info in &meta.panes {
            if let Some(id) = ids.get(&info.id) {
                self.api.ports.project_ports(*id, &info.ports, mux);
            }
        }
        if let Some(c) = self.api.imports.get_mut(key) {
            c.check = std::time::Instant::now();
        }
        if initial && let Some(id) = first {
            mux.select_pane_anywhere(id);
        } else if first.is_some() {
            mux.select_pane_anywhere(previous);
        }
        if !added.is_empty() {
            self.dismiss_splash();
            self.refresh_membership()?;
            if self.space.visible {
                self.pan_space_tab();
            }
        } else {
            self.queue_terminal_redraw();
        }
        for id in gone {
            self.finish_close_pane(id)?
        }
        Ok(())
    }

    pub(in crate::compositor::state) fn remove_imported(&mut self, id: PaneId) {
        if let Some(r) = self
            .multiplexer
            .as_ref()
            .and_then(|m| m.pane(id))
            .and_then(Pane::remote)
            && let Some(c) = self.api.imports.get_mut(&r.key)
        {
            c.removed.insert(r.id);
        }
    }

    pub(super) fn update_subscriptions(&mut self) {
        let Some(mux) = &self.multiplexer else { return };
        let mut imports = std::mem::take(&mut self.api.imports);
        for (key, c) in &mut imports {
            let Some(sender) = &c.sender else { continue };
            let now = std::time::Instant::now();
            if now >= c.check {
                c.check = now + std::time::Duration::from_millis(250);
                for (id, p) in mux.panes() {
                    let Some(r) = p.remote().filter(|r| &r.key == key) else {
                        continue;
                    };
                    let names = self.api.ports.subscriptions(id);
                    if c.ports.get(&r.id) != Some(&names)
                        && sender
                            .send(ratspace_protocol::Kind::Port, r.id, &names)
                            .is_ok()
                    {
                        c.ports.insert(r.id, names);
                    }
                }
            }
            let visible = || {
                mux.panes()
                    .filter_map(|(id, p)| {
                        let r = p.remote()?;
                        if &r.key != key {
                            return None;
                        }
                        let visible = if self.space.visible {
                            self.space_terminal_visible(id)
                        } else {
                            mux.pane_is_visible(id)
                        };
                        visible.then_some(r.id)
                    })
                    .take(128)
            };
            if !visible().eq(c.visible.iter().copied()) {
                let ids: Vec<_> = visible().collect();
                if sender.subscribe(ids.clone(), 1600, 960).is_ok() {
                    c.visible = ids
                }
            }
        }
        self.api.imports = imports;
    }
}
