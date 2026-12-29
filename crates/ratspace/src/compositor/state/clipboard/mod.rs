//! The seat owns one clipboard shared by terminals and Wayland clients.
mod screenshot;
mod staged;
mod transfer;
mod viewer;

use super::State;
use crate::multiplexer::PaneId;
use anyhow::Result;
use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use smithay::{
    backend::{renderer::gles::GlesRenderer, winit::WinitGraphicsBackend},
    input::Seat,
    reexports::{
        calloop::{EventLoop, channel},
        wayland_server::DisplayHandle,
    },
    wayland::selection::{
        SelectionHandler, SelectionSource, SelectionTarget,
        data_device::{
            current_data_device_selection_userdata, request_data_device_client_selection,
            set_data_device_selection,
        },
        ext_data_control, wlr_data_control,
    },
};
use std::{cell::RefCell, os::fd::OwnedFd, rc::Rc, sync::Arc};
use transfer::{Destination, Input, Worker};

const TEXT_TYPES: &[&str] = &[
    "text/plain;charset=utf-8",
    "text/plain",
    "UTF8_STRING",
    "TEXT",
    "STRING",
];

fn preferred_type(types: &[String]) -> Option<String> {
    TEXT_TYPES
        .iter()
        .find_map(|preferred| types.iter().find(|ty| ty.eq_ignore_ascii_case(preferred)))
        .cloned()
}

#[derive(Clone)]
pub(crate) enum Offer {
    Text(Arc<str>),
    Png(Arc<[u8]>),
    Host,
}

enum Message {
    Screenshot(u64, Result<screenshot::Encoded>),
    Export(u64),
    Share(u64, String),
    Paste(PaneId, u64, String),
    Image(PaneId, u64, Result<Arc<[u8]>>),
}

pub(super) struct Clipboard {
    wlr: wlr_data_control::DataControlState,
    ext: ext_data_control::DataControlState,
    staged: staged::Staged,
    client_type: Option<String>,
    image_type: Option<String>,
    generation: u64,
    saving_screenshot: bool,
    sender: channel::Sender<Message>,
    worker: Worker,
    // Keep the foreign Wayland display alive until the worker has joined.
    backend: Option<Rc<RefCell<WinitGraphicsBackend<GlesRenderer>>>>,
    host_focused: bool,
    viewer: bool,
}

impl Clipboard {
    pub(super) fn new(
        event_loop: &mut EventLoop<'static, State>,
        display: &DisplayHandle,
    ) -> Result<Self> {
        let (sender, receiver) = channel::channel();
        event_loop
            .handle()
            .insert_source(receiver, |event, _, state| match event {
                channel::Event::Msg(Message::Screenshot(generation, result)) => {
                    state.finish_screenshot(generation, result);
                }
                channel::Event::Msg(Message::Image(id, generation, result))
                    if state.clipboard.generation == generation
                        && state.focused_pane_id() == Some(id)
                        && !state.viewing_session()
                        && state.host_clipboard_focus() != Some(false) =>
                {
                    match result {
                        Ok(data) => {
                            state.drop_file(id, crate::api::server::files::Payload::Image(data))
                        }
                        Err(e) => state.notify(
                            crate::notifications::appearance::Kind::Warning,
                            "Paste failed",
                            e.to_string(),
                            Some(id),
                        ),
                    }
                }
                channel::Event::Msg(Message::Paste(id, generation, text))
                    if state.clipboard.generation == generation =>
                {
                    state.paste_text(id, &text)
                }
                channel::Event::Msg(Message::Share(generation, text))
                    if state.clipboard.generation == generation =>
                {
                    state.publish_clipboard(text.into())
                }
                channel::Event::Msg(Message::Export(generation))
                    if state.clipboard.generation == generation && state.sharing_clipboard() =>
                {
                    state.read_client(Destination::Share(generation));
                    if state.clipboard.host_focused {
                        state.read_client(Destination::Host);
                    }
                }
                channel::Event::Msg(Message::Export(generation))
                    if state.exports_copies() && state.clipboard.generation == generation =>
                {
                    state.read_client(Destination::Host)
                }
                _ => {}
            })
            .map_err(|error| anyhow::anyhow!("register clipboard listener: {error:?}"))?;
        Ok(Self {
            wlr: wlr_data_control::DataControlState::new::<State, _>(display, None, |_| true),
            ext: ext_data_control::DataControlState::new::<State, _>(display, None, |_| true),
            staged: Default::default(),
            client_type: None,
            image_type: None,
            generation: 0,
            saving_screenshot: false,
            worker: Worker::new(sender.clone())?,
            sender,
            backend: None,
            host_focused: false,
            viewer: false,
        })
    }
}

impl State {
    pub(crate) fn install_host_clipboard(
        &mut self,
        backend: Rc<RefCell<WinitGraphicsBackend<GlesRenderer>>>,
    ) {
        let window = backend.borrow();
        let Ok(display) = window.window().display_handle() else {
            return;
        };
        let provider: Box<dyn copypasta::ClipboardProvider> = match display.as_raw() {
            RawDisplayHandle::Wayland(handle) => {
                // SAFETY: the retained Winit backend outlives the clipboard worker.
                let (_, clipboard) = unsafe {
                    copypasta::wayland_clipboard::create_clipboards_from_external(
                        handle.display.as_ptr(),
                    )
                };
                Box::new(clipboard)
            }
            RawDisplayHandle::Xlib(_) | RawDisplayHandle::Xcb(_) => {
                let Ok(clipboard) = copypasta::ClipboardContext::new() else {
                    return;
                };
                Box::new(clipboard)
            }
            _ => return,
        };
        let focused = window.window().has_focus();
        drop(window);
        self.clipboard.backend = Some(backend);
        self.clipboard.worker.install(provider);
        self.clipboard_focus(focused);
        self.share_host_clipboard();
    }

    pub(in crate::compositor) fn share_host_clipboard(&mut self) {
        if let Some(focused) = self.host_clipboard_focus() {
            self.forward(crate::session::wire::Request::Clipboard);
            self.forward(crate::session::wire::Request::Focus(focused));
        }
    }

    pub(super) fn host_clipboard_focus(&self) -> Option<bool> {
        self.clipboard
            .backend
            .as_ref()
            .map(|_| self.clipboard.host_focused)
    }

    pub(super) fn clipboard_focus(&mut self, focused: bool) {
        if (self.clipboard.backend.is_none() && !self.clipboard.viewer)
            || self.clipboard.host_focused == focused
        {
            return;
        }
        self.clipboard.host_focused = focused;
        if focused {
            // The outer desktop may have changed ownership while we were away.
            // Read its text lazily, only on an actual paste request.
            self.offer(Offer::Host);
        }
    }

    fn offer(&mut self, offer: Offer) {
        self.clipboard.generation = self.clipboard.generation.wrapping_add(1);
        self.clipboard.client_type = None;
        self.clipboard.image_type = None;
        set_data_device_selection(
            &self.display_handle,
            &self.seat,
            match &offer {
                Offer::Png(_) => vec!["image/png".into()],
                _ => TEXT_TYPES.iter().map(|ty| ty.to_string()).collect(),
            },
            offer,
        );
    }

    pub(super) fn accept_clipboard(&mut self, text: String) {
        if text.len() > 128 * 1024 {
            return;
        }
        self.offer_text(text.into());
    }

    fn exports_copies(&self) -> bool {
        self.clipboard.host_focused && !self.viewing_session()
    }

    fn offer_text(&mut self, text: Arc<str>) {
        if self.exports_copies() {
            self.clipboard
                .worker
                .transfer(Input::Text(text.clone()), Destination::Host);
        }
        self.offer(Offer::Text(text));
    }

    pub(super) fn copy_selection(&mut self) {
        let Some(id) = self.focused_pane_id() else {
            return;
        };
        let Some(text) = self
            .multiplexer
            .as_ref()
            .and_then(|mux| mux.pane(id))
            .and_then(|pane| pane.terminal()?.selected_text())
        else {
            return;
        };
        if let Some(terminal) = self
            .multiplexer
            .as_mut()
            .and_then(|mux| mux.pane_mut(id))
            .and_then(|pane| pane.terminal_mut())
            && terminal.vi_active()
        {
            terminal.clear_vi_selection();
            self.queue_terminal_redraw();
        }
        self.copy_text(text);
    }

    pub(super) fn copy_text(&mut self, text: String) {
        let text: Arc<str> = text.into();
        self.publish_clipboard(text.clone());
        self.offer_text(text);
    }

    pub(super) fn paste_selection(&mut self) {
        let Some(id) = self.focused_pane_id() else {
            return;
        };
        let offer = current_data_device_selection_userdata(&self.seat).map(|offer| offer.clone());
        match offer {
            Some(Offer::Text(text)) => self.paste_text(id, &text),
            Some(Offer::Host) if self.clipboard.host_focused => {
                if let Some(reader) = self.viewer_paste() {
                    self.clipboard.worker.transfer(
                        Input::Client(reader),
                        Destination::Paste(id, self.clipboard.generation),
                    );
                } else {
                    self.clipboard.worker.transfer(
                        Input::Host,
                        Destination::Terminal(id, self.clipboard.generation),
                    );
                }
            }
            Some(Offer::Png(bytes)) => {
                self.drop_file(id, crate::api::server::files::Payload::Image(bytes))
            }
            None if self.clipboard.image_type.is_some() => {
                self.read_client(Destination::Image(id, self.clipboard.generation))
            }
            None => self.read_client(Destination::Terminal(id, self.clipboard.generation)),
            _ => {}
        }
    }

    fn read_client(&mut self, destination: Destination) {
        let mime = match destination {
            Destination::Image(..) => &self.clipboard.image_type,
            _ => &self.clipboard.client_type,
        };
        let Some(mime) = mime.clone() else {
            return;
        };
        let Ok((reader, writer)) = std::os::unix::net::UnixStream::pair() else {
            return;
        };
        if request_data_device_client_selection(&self.seat, mime, writer.into()).is_ok() {
            self.clipboard
                .worker
                .transfer(Input::Client(reader), destination);
            let _ = self.display_handle.flush_clients();
        }
    }

    fn paste_text(&mut self, id: PaneId, text: &str) {
        if text.is_empty()
            || self.viewing_session()
            || self.focused_pane_id() != Some(id)
            || ((self.clipboard.backend.is_some() || self.clipboard.viewer)
                && !self.clipboard.host_focused)
        {
            return;
        }
        let Some(pane) = self.multiplexer.as_mut().and_then(|mux| mux.pane_mut(id)) else {
            return;
        };
        let Some(terminal) = pane.terminal_mut() else {
            if !pane.component_event(crossterm::event::Event::Paste(text.to_owned()))
                && pane.remote().is_some()
            {
                self.notify(
                    crate::notifications::appearance::Kind::Warning,
                    "Paste failed",
                    "Check the connection or send large text as a file",
                    Some(id),
                );
            }
            return;
        };
        if terminal.vi_paste(text) {
            self.queue_terminal_redraw();
            return;
        }
        let mut bytes = Vec::with_capacity(text.len() + 12);
        let bracketed = terminal.screen().mode(fux_vt::Mode::BracketedPaste);
        fux_vt::keys::encode::paste(text, bracketed, &mut bytes);
        let redraw = terminal.scroll_to_bottom();
        if let Err(error) = pane.write_to_shell(&bytes) {
            self.stop_with_error(error.context("paste into terminal"));
        } else if redraw {
            if let Err(error) = self.redraw_terminal() {
                self.stop_with_error(error.context("redraw after paste"));
            }
            self.request_redraw();
        }
    }
}

impl SelectionHandler for State {
    type SelectionUserData = Offer;

    fn new_selection(
        &mut self,
        target: SelectionTarget,
        source: Option<SelectionSource>,
        _: Seat<Self>,
    ) {
        if target != SelectionTarget::Clipboard {
            return;
        }
        self.clipboard.generation = self.clipboard.generation.wrapping_add(1);
        let types = source.map(|s| s.mime_types()).unwrap_or_default();
        self.clipboard.client_type = preferred_type(&types);
        self.clipboard.image_type = ["image/png", "image/jpeg", "image/webp"]
            .iter()
            .find_map(|m| types.iter().find(|t| t.eq_ignore_ascii_case(m)))
            .cloned();
        if !self.viewing_session()
            && (self.clipboard.host_focused || self.sharing_clipboard())
            && self.clipboard.client_type.is_some()
        {
            // Smithay installs the new selection after returning from this callback.
            let _ = self
                .clipboard
                .sender
                .send(Message::Export(self.clipboard.generation));
        }
    }

    fn send_selection(
        &mut self,
        target: SelectionTarget,
        _: String,
        fd: OwnedFd,
        _: Seat<Self>,
        offer: &Offer,
    ) {
        if target != SelectionTarget::Clipboard {
            return;
        }
        let input = match offer {
            Offer::Host if !self.viewing_session() && self.clipboard.host_focused => Input::Host,
            Offer::Host => return,
            Offer::Text(text) => Input::Text(text.clone()),
            Offer::Png(bytes) => Input::Bytes(bytes.clone()),
        };
        self.clipboard
            .worker
            .transfer(input, Destination::Client(fd));
    }
}

impl wlr_data_control::DataControlHandler for State {
    fn data_control_state(&self) -> &wlr_data_control::DataControlState {
        &self.clipboard.wlr
    }
}

impl ext_data_control::DataControlHandler for State {
    fn data_control_state(&self) -> &ext_data_control::DataControlState {
        &self.clipboard.ext
    }
}

smithay::delegate_data_control!(State);
smithay::delegate_ext_data_control!(State);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefer_utf8_but_request_the_exact_offered_spelling() {
        let types = ["image/png", "text/plain", "text/plain;charset=UTF-8"].map(String::from);
        assert_eq!(
            preferred_type(&types).as_deref(),
            Some("text/plain;charset=UTF-8")
        );
        assert_eq!(preferred_type(&types[..1]), None);
    }
}
