//! Hand the same output between live sessions and restore a borrowed desktop.
use super::{State, Viewer};
use crate::session::wire::Request;
use anyhow::{Context, Result};
use smithay::{
    backend::input::KeyState,
    input::keyboard::FilterResult,
    reexports::calloop::{
        LoopHandle,
        timer::{TimeoutAction, Timer},
    },
    utils::SERIAL_COUNTER,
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
        )?;
        let focus = self.host_clipboard_focus();
        if let Some(focused) = focus {
            next.send(Request::Clipboard)?;
            next.send(Request::Focus(focused))?;
        }
        if let Some(keyboard) = self.seat.get_keyboard() {
            next.send(Request::CapsLock(keyboard.modifier_state().caps_lock))?;
        }
        let next = next.watch()?;
        if self.viewer.is_none() {
            // A plain desktop can lend its output to a session. Release its
            // shortcuts before routing input to the guest.
            self.host_focus(false);
        }
        self.viewer = Some(next);
        if let Some(focused) = focus {
            self.clipboard_focus(focused);
        }
        self.request_redraw();
        Ok(())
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
        if self.viewing_session() {
            self.leave_viewer(None);
        } else {
            self.stop();
        }
    }

    pub(super) fn leave_viewer(&mut self, error: Option<anyhow::Error>) {
        self.viewer = None;
        if self.terminal_renderer.is_none() {
            return match error {
                Some(e) => self.stop_with_error(e),
                None => self.stop(),
            };
        }
        if let Some(error) = error {
            eprintln!("ratspace: viewer disconnected: {error:#}");
        }
        // Do not leak a held leader or type a release into the local pane.
        if let Some(keyboard) = self.seat.get_keyboard() {
            for code in keyboard.pressed_keys() {
                keyboard.input::<(), _>(
                    self,
                    code,
                    KeyState::Released,
                    SERIAL_COUNTER.next_serial(),
                    0,
                    |_, _, _| FilterResult::Intercept(()),
                );
            }
        }
        if let Err(error) = self.redraw_terminal() {
            self.stop_with_error(error);
        }
        self.request_redraw();
    }
}
