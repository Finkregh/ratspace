//! Deliver a private paste only to the intended app, on the compositor thread.
use super::{PaneId, Request, RpcError, State, Value, WlSurface, json, server::Paste};
use crate::compositor::input::held_modifiers;
use smithay::{
    backend::input::{KeyState, Keycode},
    input::keyboard::{FilterResult, Keysym},
    utils::SERIAL_COUNTER,
};

impl State {
    pub(super) fn api_stage_paste(
        &mut self,
        request: &Request,
        paste: Paste,
    ) -> Result<Value, RpcError> {
        let (pane, surface) = self.app_target(request)?;
        if request.params["pane"] != pane.external() || self.visible_app(pane) != Some(&surface) {
            return Err(RpcError::invalid("App changed. Check the destination"));
        }
        let auto = match request.params.get("auto_paste") {
            None => false,
            Some(value) => value
                .as_bool()
                .ok_or_else(|| RpcError::invalid("auto_paste must be a boolean"))?,
        };
        self.stage_paste(self.api.app_number(&surface), paste)?;
        let requested =
            auto && self.try_paste_app(pane, surface, request.params["focus_from"].as_str());
        Ok(json!({"staged": true, "paste_requested": requested}))
    }

    // Background updates cannot change keyboard focus. Only a focused Wormhole
    // can hand focus to one of its connected destinations on Enter.
    fn can_handoff_paste(&self, source: Option<&str>, destination: PaneId) -> bool {
        let Some(id) = self.focused_pane_id() else {
            return false;
        };
        source == Some(id.external().as_str())
            && self
                .multiplexer
                .as_ref()
                .and_then(|mux| mux.pane(id))
                .is_some_and(|p| {
                    p.component_name() == Some("wormhole") && p.sources.contains(&destination)
                })
    }

    fn try_paste_app(
        &mut self,
        pane: PaneId,
        surface: WlSurface,
        focus_from: Option<&str>,
    ) -> bool {
        if self.detached()
            || self.workspace_focus_blocked()
            || self.splash.is_some()
            || self.popup_grab.is_some()
            || !self.can_auto_paste()
            || self.closing_panes.contains(&pane)
        {
            return false;
        }
        let Some(keyboard) = self.seat.get_keyboard() else {
            return false;
        };
        if keyboard.is_grabbed() || !held_modifiers(&keyboard.modifier_state()).is_empty() {
            return false;
        }
        let handoff = self.app_focus.as_ref() != Some(&surface);
        if handoff && !self.can_handoff_paste(focus_from, pane) {
            return false;
        }
        // Enter may still be down while the component handles the keypress.
        if keyboard.with_pressed_keysyms(|keys| {
            keys.iter().any(|key| {
                !handoff
                    || !matches!(
                        key.raw_syms().first(),
                        Some(&Keysym::Return | &Keysym::KP_Enter)
                    )
            })
        }) {
            return false;
        }
        let shortcut = keyboard.with_xkb_state(self, |ctx| {
            let xkb = ctx.xkb().lock().unwrap();
            let layout = xkb.active_layout();
            let find = |sym| {
                (8u32..=255).map(Keycode::from).find(|&code| {
                    xkb.raw_syms_for_key_in_layout(code, layout).first() == Some(&sym)
                })
            };
            Some((find(Keysym::Control_L)?, find(Keysym::v)?))
        });
        let Some((ctrl, v)) = shortcut else {
            return false;
        };
        if handoff && self.api_focus_target(pane, Some(surface.clone())).is_err() {
            return false;
        }
        if keyboard.current_focus().as_ref() != Some(&surface)
            || self.app_focus.as_ref() != Some(&surface)
            || !self.offer_staged_paste()
        {
            return false;
        }
        let time = self.start_time.elapsed().as_millis() as u32;
        for (code, state) in [
            (ctrl, KeyState::Pressed),
            (v, KeyState::Pressed),
            (v, KeyState::Released),
            (ctrl, KeyState::Released),
        ] {
            keyboard.input::<(), _>(
                self,
                code,
                state,
                SERIAL_COUNTER.next_serial(),
                time,
                |_, _, _| FilterResult::Forward,
            );
        }
        true
    }
}
