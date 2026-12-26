//! Small modal picker. Only the four outline edges change during a drag.
use super::{State, Target};
use crate::{
    multiplexer::snapshot::Workflow,
    session::{Name, snapshots},
};
use anyhow::{Context, Result};
use crossterm::event::KeyCode;
mod view;
use ratatui_smithay::RatatuiSmithay;

type Point = (f64, f64);
enum Page {
    Browse,
    Name {
        draft: String,
        workflow: Workflow,
        live: bool,
    },
    Delete(Name),
}

pub(in crate::compositor::state) struct Picker {
    renderer: RatatuiSmithay,
    names: Vec<Name>,
    selected: usize,
    offset: usize,
    page: Page,
    drag: Option<(Point, Point)>,
    error: Option<String>,
}

impl Picker {
    fn key(&mut self, key: KeyCode, state: &mut State) -> Result<bool> {
        self.error = None;
        match &mut self.page {
            Page::Browse => match key {
                KeyCode::Esc => return Ok(true),
                KeyCode::Down | KeyCode::Char('j') => {
                    self.selected = (self.selected + 1).min(self.names.len().saturating_sub(1))
                }
                KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
                KeyCode::Enter if !self.names.is_empty() => {
                    state.restore_workflow(&self.names[self.selected])?;
                    return Ok(true);
                }
                KeyCode::Char('d') if !self.names.is_empty() => {
                    self.page = Page::Name {
                        draft: String::new(),
                        workflow: snapshots::load(&self.names[self.selected])?,
                        live: false,
                    };
                }
                KeyCode::Delete if !self.names.is_empty() => {
                    self.page = Page::Delete(self.names[self.selected].clone())
                }
                _ => {}
            },
            Page::Name {
                draft,
                workflow,
                live,
            } => match key {
                KeyCode::Esc => self.page = Page::Browse,
                KeyCode::Backspace => {
                    draft.pop();
                }
                KeyCode::Char(c)
                    if draft.len() < 32 && (c.is_ascii_alphanumeric() || "-_.".contains(c)) =>
                {
                    draft.push(c)
                }
                KeyCode::Enter => {
                    let name = draft.parse::<Name>().map_err(anyhow::Error::msg)?;
                    if *live {
                        state.save_workflow(&name, workflow)?;
                        // A selection may include panes extending past the viewport.
                        // Leave the camera alone if the entire frame already fits.
                        let (cols, rows) = state.terminal_size();
                        if state
                            .space
                            .snapshot_bounds(workflow.pane_ids())
                            .is_some_and(|b| {
                                b.left < 0
                                    || b.top < 0
                                    || b.right >= i64::from(cols)
                                    || b.bottom >= i64::from(rows)
                            })
                            && let Err(error) = state.frame_workflow(workflow.placements())
                        {
                            eprintln!("ratspace: fit snapshot: {error}");
                        }
                    } else {
                        // A file copy has no live panes, even if its IDs happen to match.
                        snapshots::save(&name, workflow)?;
                    }
                    state.notice = Some((std::time::Instant::now(), "Snapshot saved"));
                    state.queue_terminal_redraw();
                    return Ok(true);
                }
                _ => {}
            },
            Page::Delete(name) => match key {
                KeyCode::Char('y') => {
                    snapshots::remove(name)?;
                    state.space.frames.retain(|frame| &frame.name != name);
                    state.schedule_save();
                    state.queue_terminal_redraw();
                    self.names.remove(self.selected);
                    self.selected = self.selected.min(self.names.len().saturating_sub(1));
                    self.page = Page::Browse;
                }
                KeyCode::Esc | KeyCode::Char('n') => self.page = Page::Browse,
                _ => {}
            },
        }
        Ok(false)
    }
}

impl State {
    pub(in crate::compositor::state) fn open_snapshots(&mut self) -> Result<()> {
        if self.terminal_grabbed()
            || self.space.drag.is_some()
            || !self.space.pointer_to_app.is_empty()
            || self.space.wire.is_some()
        {
            return Ok(());
        }
        self.finish_space_animations()?;
        if !self.space.visible {
            return Ok(());
        }
        self.shell_key_repeat = None;
        self.pane_repeat = None;
        self.space.pending_zoom = 0.;
        self.space.handle = None;
        self.space.last_blank_click = None;
        let renderer = self
            .terminal_renderer
            .as_ref()
            .context("missing renderer")?
            .picker_renderer(self.output_size)?;
        let names = snapshots::list()?;
        // A snapshot can also be deleted from the CLI or another session.
        self.space
            .frames
            .retain(|frame| names.contains(&frame.name));
        let mut picker = Picker {
            renderer,
            names,
            selected: 0,
            offset: 0,
            page: Page::Browse,
            drag: None,
            error: None,
        };
        picker.draw(self.output_size)?;
        self.space.snapshots = Some(picker);
        self.queue_terminal_redraw();
        Ok(())
    }

    pub(in crate::compositor::state) fn snapshot_key(&mut self, key: KeyCode) {
        let Some(mut picker) = self.space.snapshots.take() else {
            return;
        };
        if picker.drag.is_some() && key != KeyCode::Esc {
            self.space.snapshots = Some(picker);
            return;
        }
        match picker.key(key, self) {
            Ok(true) => {
                self.request_redraw();
                return;
            }
            Err(e) => picker.error = Some(e.to_string()),
            Ok(false) => {}
        }
        self.show_snapshots(picker);
    }

    fn show_snapshots(&mut self, mut picker: Picker) {
        match picker.draw(self.output_size) {
            Ok(()) => self.space.snapshots = Some(picker),
            Err(e) => eprintln!("ratspace: snapshot picker: {e}"),
        }
        self.request_redraw();
    }

    pub(in crate::compositor::state) fn snapshot_button(&mut self, point: Point, pressed: bool) {
        let Some(mut picker) = self.space.snapshots.take() else {
            return;
        };
        if !matches!(picker.page, Page::Browse) {
            self.space.snapshots = Some(picker);
            return;
        }
        if pressed {
            picker.drag = Some((point, point));
            self.space.snapshots = Some(picker);
            self.request_redraw();
            return;
        }
        let Some((start, _)) = picker.drag.take() else {
            self.space.snapshots = Some(picker);
            return;
        };
        if (start.0 - point.0).abs() < 4. && (start.1 - point.1).abs() < 4. {
            let (x, w, _) = picker.panel(self.output_size.0);
            let scale = self
                .output
                .as_ref()
                .map_or(1., |o| o.current_scale().fractional_scale());
            let row = (point.1 * scale) as usize / picker.renderer.cell_pixel_size().1;
            let index = picker.offset + row.saturating_sub(2);
            if (x..x + w).contains(&((point.0 * scale) as i32))
                && row >= 2
                && row + 2 < usize::from(picker.renderer.cell_size().1)
                && index < picker.names.len()
            {
                picker.selected = index;
                self.space.snapshots = Some(picker);
                self.snapshot_key(KeyCode::Enter);
                return;
            }
        } else {
            let a = self.space_point(start);
            let b = self.space_point(point);
            let ids = self
                .space
                .items
                .iter()
                .filter_map(|item| {
                    let Target::Terminal(id) = item.target else {
                        return None;
                    };
                    let center = (
                        item.x + f64::from(item.width) / 2.,
                        item.y + f64::from(item.height) / 2.,
                    );
                    ((a.0.min(b.0)..=a.0.max(b.0)).contains(&center.0)
                        && (a.1.min(b.1)..=a.1.max(b.1)).contains(&center.1))
                    .then_some(id)
                })
                .collect::<Vec<_>>();
            picker.error = None;
            match self.selected_workflow(&ids) {
                Ok(workflow) => {
                    picker.page = Page::Name {
                        draft: String::new(),
                        workflow,
                        live: true,
                    }
                }
                Err(e) => picker.error = Some(e.to_string()),
            }
        }
        self.show_snapshots(picker);
    }

    pub(in crate::compositor::state) fn snapshot_motion(&mut self, point: Point) {
        if let Some((_, end)) = self.space.snapshots.as_mut().and_then(|p| p.drag.as_mut()) {
            *end = point;
            self.request_redraw();
        }
    }
}
