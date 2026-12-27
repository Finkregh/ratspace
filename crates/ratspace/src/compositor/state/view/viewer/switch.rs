//! Hand the same output between live sessions.
use super::{State, Viewer};
use crate::session::wire::Request;
use anyhow::{Context, Result};
use smithay::reexports::calloop::{
    LoopHandle,
    timer::{TimeoutAction, Timer},
};
use std::{io, os::unix::net::UnixStream};

impl State {
    pub(crate) fn viewing_session(&self) -> bool {
        self.viewer.is_some()
    }

    pub(in crate::compositor::state::view) fn adopt_viewer(
        &mut self,
        handle: &LoopHandle<'static, State>,
        socket: UnixStream,
    ) -> Result<()> {
        let mut next = Viewer::new(socket, handle);
        let output = self.output.as_ref().context("no active display")?;
        next.resize(
            self.output_size,
            output.current_scale().fractional_scale(),
            self.tty_pointer.is_some(),
            self.render_node,
            output.current_mode(),
        )?;
        let focus = self.host_clipboard_focus();
        if let Some(focused) = focus {
            next.send(Request::Clipboard)?;
            next.send(Request::Focus(focused))?;
        }
        if let Some(keyboard) = self.seat.get_keyboard() {
            next.send(Request::CapsLock(keyboard.modifier_state().caps_lock))?;
        }
        next.switching = true;
        let next = next.watch()?;
        self.viewer = Some(next);
        #[cfg(feature = "tty")]
        self.activate_tty_portals();
        if let Some(focused) = focus {
            self.clipboard_focus(focused);
        }
        self.request_redraw();
        Ok(())
    }

    pub(super) fn fade_in_session(&mut self) {
        let Some(viewer) = self.viewer.as_mut() else {
            return;
        };
        if !std::mem::take(&mut viewer.switching) || self.animations.tab.is_zero() {
            return;
        }
        viewer.fade = Some(crate::compositor::animation::Animation::new(
            std::time::Instant::now(),
            self.animations.tab,
        ));
        if viewer
            .handle
            .insert_source(Timer::immediate(), |_, _, state| {
                let Some(alpha) = state.session_opacity() else {
                    return TimeoutAction::Drop;
                };
                state.request_redraw();
                if alpha >= 1. {
                    if let Some(viewer) = state.viewer.as_mut() {
                        viewer.fade = None;
                    }
                    TimeoutAction::Drop
                } else {
                    TimeoutAction::ToDuration(std::time::Duration::from_millis(16))
                }
            })
            .is_err()
        {
            viewer.fade = None;
        }
    }

    pub(crate) fn session_opacity(&self) -> Option<f32> {
        let t = self
            .viewer
            .as_ref()?
            .fade?
            .progress(std::time::Instant::now()) as f32;
        Some(1. - (1. - t).powi(3))
    }

    pub(super) fn viewer_disconnected(&mut self, e: io::Error) {
        let closed = matches!(
            e.kind(),
            io::ErrorKind::UnexpectedEof
                | io::ErrorKind::BrokenPipe
                | io::ErrorKind::ConnectionReset
        );
        // The host has already released its output. Animate the last local
        // frame without delaying another viewer or sending any more input.
        if closed
            && !self.animations.close.is_zero()
            && let Some(viewer) = &mut self.viewer
            && viewer.frame.is_some()
        {
            viewer.collapse = Some(crate::compositor::animation::Animation::new(
                std::time::Instant::now(),
                self.animations.close,
            ));
            viewer.cursor = smithay::input::pointer::CursorImageStatus::Hidden;
            // Standalone viewers block indefinitely on Wayland or DRM events
            // while idle. Wake only for the lifetime of this transition.
            if viewer
                .handle
                .insert_source(Timer::immediate(), |_, _, state| {
                    match state.detach_progress() {
                        Some(t) if t < 1. => {
                            state.request_redraw();
                            TimeoutAction::ToDuration(std::time::Duration::from_millis(8))
                        }
                        Some(_) => {
                            state.leave_viewer(None);
                            TimeoutAction::Drop
                        }
                        None => TimeoutAction::Drop,
                    }
                })
                .is_ok()
            {
                return;
            }
        }
        self.leave_viewer((!closed).then(|| e.into()));
    }

    pub(crate) fn detach_progress(&self) -> Option<f64> {
        Some(
            self.viewer
                .as_ref()?
                .collapse?
                .progress(std::time::Instant::now()),
        )
    }

    pub(crate) fn close_output(&mut self) {
        // A second close can still exit if the host is unresponsive.
        if self
            .viewer
            .as_ref()
            .is_none_or(|v| v.closing || v.collapse.is_some())
        {
            self.leave_viewer(None);
            return;
        }
        // Keep the socket alive until the host receives the close, even if
        // earlier input is queued behind a full socket.
        self.forward(Request::Close);
    }

    pub(super) fn leave_viewer(&mut self, error: Option<anyhow::Error>) {
        self.viewer = None;
        match error {
            Some(e) => self.stop_with_error(e),
            None => self.stop(),
        }
    }
}
