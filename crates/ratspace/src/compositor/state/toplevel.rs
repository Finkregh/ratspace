//! Map Wayland windows once the client has supplied its initial parent and app ID.
use super::State;
use crate::multiplexer::{Pane, PaneId, SplitAxis};
use smithay::{
    desktop::Window,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::{
        compositor::with_states,
        shell::xdg::{ToplevelSurface, XdgToplevelSurfaceData},
    },
};

impl State {
    /// Find the shell that launched a Wayland client by walking its process ancestry.
    fn pane_for_process(&self, mut pid: u32) -> Option<PaneId> {
        let mux = self.multiplexer.as_ref()?;
        while pid > 1 {
            if let Some(pane) = mux
                .pane_ids()
                .find(|id| mux.pane(*id).and_then(|pane| pane.process_id()) == Some(pid))
            {
                return Some(pane);
            }
            let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
            let parent = status
                .lines()
                .find_map(|line| line.strip_prefix("PPid:")?.trim().parse::<u32>().ok())?;
            if parent == pid {
                break;
            }
            pid = parent;
        }
        None
    }

    /// Only a new app with a known launching process can move a pane. A fallback
    /// association with the focused terminal is insufficient for a placement rule.
    fn window_group(&self, surface: &ToplevelSurface, owner: PaneId) -> Option<usize> {
        if self.window_groups.is_empty()
            || surface.parent().is_some()
            || self.multiplexer.as_ref()?.pane(owner)?.explicit_tab
            || self.window_panes.iter().any(|(_, id)| *id == owner)
        {
            return None;
        }
        with_states(surface.wl_surface(), |states| {
            let data = states
                .data_map
                .get::<XdgToplevelSurfaceData>()?
                .lock()
                .ok()?;
            Some(self.window_groups.get(data.app_id.as_ref()?)?.get())
        })
    }

    fn create_dialog_pane(&mut self, parent: PaneId) -> Option<PaneId> {
        if self.closing_panes.contains(&parent) {
            return None;
        }
        let grid = if self.space.visible {
            self.space.layout_size
        } else {
            self.terminal_size()
        };
        let area = ratatui::layout::Rect::new(0, 0, grid.0, grid.1);
        let mux = self.multiplexer.as_mut()?;
        let bounds = mux
            .arrange(area)
            .into_iter()
            .find_map(|(id, rect)| (id == parent).then_some(rect))
            .unwrap_or(area);
        let axis = SplitAxis::for_pane(bounds, self.output_size, grid);
        mux.split_beside(parent, Pane::dialog(parent), axis)
    }

    // A portal can import the parent handle after its first surface commit.
    // Keep the existing window and API identity when assigning its dialog pane.
    pub(super) fn adopt_dialog(&mut self, surface: &ToplevelSurface) {
        let child = surface.wl_surface();
        let Some(parent) = surface.parent().and_then(|p| self.window_pane_id(&p)) else {
            return;
        };
        let Some(index) = self.window_panes.iter().position(|(s, _)| s == child) else {
            return; // Still pending its first commit.
        };
        let old = self.window_panes[index].1;
        if self
            .multiplexer
            .as_ref()
            .and_then(|mux| mux.pane(old))
            .is_none_or(Pane::is_dialog)
        {
            return;
        }
        if self.space.transition.is_some()
            && let Err(error) = self.finish_space_animations()
        {
            self.stop_with_error(error);
            return;
        }
        let Some(dialog) = self.create_dialog_pane(parent) else {
            return;
        };
        self.window_panes[index].1 = dialog;
        let focused = self
            .multiplexer
            .as_ref()
            .is_some_and(|mux| mux.active_pane_id() == dialog);
        if !focused && self.app_focus.as_ref() == Some(child) {
            self.set_app_focus(self.focused_window_for_active_pane());
            if self.space.visible {
                self.sync_space_focus();
            }
        }
        self.finish_mapping(child.clone(), Some(dialog), focused, true);
    }

    pub(super) fn map_toplevel(&mut self, surface: ToplevelSurface) {
        let wl_surface = surface.wl_surface().clone();
        let pid = wl_surface
            .client()
            .and_then(|client| client.get_credentials(&self.display_handle).ok())
            .and_then(|credentials| u32::try_from(credentials.pid).ok())
            .filter(|pid| *pid > 0);
        self.api.register_app(wl_surface.clone(), pid);
        let parent = surface
            .parent()
            .and_then(|parent| self.window_pane_id(&parent));
        let owner = if parent.is_none() {
            pid.and_then(|pid| self.pane_for_process(pid))
        } else {
            None
        };
        let group = owner.and_then(|id| Some((id, self.window_group(&surface, id)?)));
        if (parent.is_some() || group.is_some())
            && self.space.transition.is_some()
            && let Err(error) = self.finish_space_animations()
        {
            self.stop_with_error(error);
            return;
        }
        let dialog = parent.and_then(|parent| self.create_dialog_pane(parent));
        let grouped = group.is_some_and(|(id, number)| {
            let grid = if self.space.visible {
                self.space.layout_size
            } else {
                self.terminal_size()
            };
            self.multiplexer
                .as_mut()
                .is_some_and(|mux| mux.move_to_tab(id, number, grid, self.output_size))
        });
        let layout_changed = dialog.is_some() || grouped;
        let pane_id = dialog.or(owner).or(parent).or_else(|| {
            let mux = self.multiplexer.as_ref()?;
            let pane = mux.active_pane()?;
            if pane.is_dialog() {
                pane.source()
            } else {
                Some(mux.active_pane_id())
            }
        });
        let focused = pane_id.is_some_and(|id| {
            self.multiplexer
                .as_ref()
                .is_some_and(|mux| mux.active_pane_id() == id)
        });
        let location = pane_id
            .and_then(|pane_id| {
                self.pane_bounds_target(pane_id)
                    .map(|(location, _)| location)
            })
            .unwrap_or((0, 0));
        let window = Window::new_wayland_window(surface);
        self.desktop.map_element(window, location, focused);
        if let Some(pane_id) = pane_id {
            self.api.record(
                pane_id,
                "Window opened",
                &format!("app-{}", self.api.app_number(&wl_surface)),
            );
            self.terminal_visible_panes.remove(&pane_id);
            self.window_panes.push((wl_surface.clone(), pane_id));
        }
        self.finish_mapping(wl_surface, pane_id, focused, layout_changed);
    }

    fn finish_mapping(
        &mut self,
        wl_surface: WlSurface,
        pane_id: Option<PaneId>,
        focused: bool,
        layout_changed: bool,
    ) {
        if self.space.visible {
            if !layout_changed && let Some(id) = pane_id {
                self.space_register_app(wl_surface.clone(), id);
            }
            if focused {
                let target = super::space::Target::App(wl_surface);
                self.space.selected = Some(target.clone());
                self.space_focus(Some(target));
            }
            if layout_changed && let Some(id) = pane_id {
                self.relocate_space_pane(id);
            }
        } else if focused {
            self.set_app_focus(Some(wl_surface));
        }
        self.desktop.refresh();
        let result = if layout_changed {
            self.resize_terminal()
        } else if self.space.visible {
            self.update_space_placements(true)
        } else {
            self.redraw_terminal()
        };
        if let Err(error) = result {
            self.stop_with_error(error.context("map graphical app"));
        }
        self.request_redraw();
    }
}
