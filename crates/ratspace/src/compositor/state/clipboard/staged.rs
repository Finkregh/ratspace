//! A one-shot offer sent only to the client handling Ctrl+V. Smithay retains
//! ownership of the ordinary seat selection, including foreign clipboard owners.
use super::{Destination, Input, State};
use crate::api::server::Paste;
use rustc_hash::FxHashMap;
use smithay::{
    reexports::wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, Resource,
        protocol::{
            wl_data_device::WlDataDevice,
            wl_data_offer::{self, WlDataOffer},
        },
    },
    wayland::selection::data_device::set_data_device_focus,
};
use std::sync::{Arc, Weak};

#[derive(Default)]
pub(super) struct Staged {
    pending: FxHashMap<u64, Arc<Paste>>,
    // The app may ignore the offered MIME type. Never override a second Ctrl+V.
    offered: Option<(u64, Arc<Paste>)>,
}

struct PrivateOffer(Weak<Paste>);

impl State {
    pub(in crate::compositor::state) fn can_auto_paste(&self) -> bool {
        self.clipboard.staged.offered.is_none()
            && (self.clipboard.host_focused
                || (self.clipboard.backend.is_none() && !self.clipboard.viewer))
    }

    pub(in crate::compositor::state) fn stage_paste(
        &mut self,
        app: u64,
        paste: Paste,
    ) -> anyhow::Result<()> {
        let pending = &mut self.clipboard.staged.pending;
        let queued: usize = pending
            .iter()
            .filter(|(id, _)| **id != app)
            .map(|(_, p)| p.bytes.len())
            .sum();
        let in_flight = self
            .clipboard
            .staged
            .offered
            .as_ref()
            .map_or(0, |(_, p)| p.bytes.len());
        anyhow::ensure!(
            queued + in_flight + paste.bytes.len() <= 32 * 1024 * 1024,
            "pending pastes exceed 32 MiB"
        );
        pending.insert(app, Arc::new(paste));
        Ok(())
    }

    pub(in crate::compositor::state) fn drop_staged_paste(&mut self, app: u64) {
        self.clipboard.staged.pending.remove(&app);
        if self
            .clipboard
            .staged
            .offered
            .as_ref()
            .is_some_and(|(id, _)| *id == app)
        {
            self.end_private_offer();
        }
    }

    pub(in crate::compositor::state) fn end_private_offer(&mut self) {
        if self.clipboard.staged.offered.take().is_some() {
            set_data_device_focus(&self.display_handle, &self.seat, None);
        }
    }

    pub(in crate::compositor::state) fn offer_staged_paste(&mut self) -> bool {
        if self.clipboard.staged.offered.is_some() {
            self.end_private_offer();
            let client = self.app_focus.as_ref().and_then(Resource::client);
            set_data_device_focus(&self.display_handle, &self.seat, client);
        }
        if self.clipboard.staged.pending.is_empty() {
            return false;
        }
        let Some(focus) = &self.app_focus else {
            return false;
        };
        let app = self.api.app_number(&self.app_root_surface(focus));
        let Some(paste) = self.clipboard.staged.pending.remove(&app) else {
            return false;
        };
        let Some(client) = focus.client() else {
            return false;
        };
        let display = &self.display_handle;
        let mut devices = Vec::new();
        // The backend holds its lock during enumeration. Resolve resources afterwards.
        let _ = display
            .backend_handle()
            .with_all_objects_for(client.id(), |id| {
                if id.interface().name == WlDataDevice::interface().name {
                    devices.push(id);
                }
            });
        for id in devices {
            let Ok(device) = WlDataDevice::from_id(display, id) else {
                continue;
            };
            let Ok(offer) = client.create_resource::<WlDataOffer, _, State>(
                display,
                device.version(),
                PrivateOffer(Arc::downgrade(&paste)),
            ) else {
                continue;
            };
            device.data_offer(&offer);
            offer.offer(paste.mime.to_owned());
            if paste.mime.starts_with("text/plain") {
                offer.offer("text/plain".into());
            }
            device.selection(Some(&offer));
            self.clipboard.staged.offered = Some((app, paste.clone()));
        }
        if self.clipboard.staged.offered.is_none() {
            self.clipboard.staged.pending.insert(app, paste);
            return false;
        }
        true
    }
}

impl Dispatch<WlDataOffer, PrivateOffer> for State {
    fn request(
        state: &mut Self,
        client: &Client,
        _: &WlDataOffer,
        request: wl_data_offer::Request,
        data: &PrivateOffer,
        display: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
        let wl_data_offer::Request::Receive { mime_type, fd } = request else {
            return;
        };
        let Some(focus) = &state.app_focus else {
            return;
        };
        let app = state.api.app_number(&state.app_root_surface(focus));
        let Some((owner, paste)) = &state.clipboard.staged.offered else {
            return;
        };
        if *owner != app
            || !data.0.ptr_eq(&Arc::downgrade(paste))
            || !(mime_type == paste.mime
                || (mime_type == "text/plain" && paste.mime.starts_with("text/plain")))
        {
            return;
        }
        state
            .clipboard
            .worker
            .transfer(Input::Bytes(paste.bytes.clone()), Destination::Client(fd));
        // Re-advertise the unmodified clipboard to this client for its next paste.
        state.end_private_offer();
        set_data_device_focus(display, &state.seat, Some(client.clone()));
    }
}
