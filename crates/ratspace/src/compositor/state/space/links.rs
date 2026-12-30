//! Interactive connections. Hit-test the endpoints from the last rendered frame.
mod keyboard;

use super::{PaneId, State, Target};
use crate::notifications::appearance::Kind;

type Point = (i64, i64);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(in crate::compositor) enum Endpoint {
    Pane(PaneId),
    Widget(u64),
}

impl From<PaneId> for Endpoint {
    fn from(id: PaneId) -> Self {
        Self::Pane(id)
    }
}
type Link = (PaneId, PaneId);

#[derive(Clone, Copy, PartialEq)]
pub(in crate::compositor) struct Handle {
    pub(in crate::compositor) pane: PaneId,
    pub(in crate::compositor) point: Point,
}

impl Handle {
    fn hit(self, x: f64, y: f64) -> bool {
        (self.point.0 as f64 + 0.5 - x).abs() <= 1.5
            && (self.point.1 as f64 + 0.5 - y).abs() <= 0.95
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::compositor) struct Connection {
    source: Handle,
    target: Handle,
    direction: Point,
}

#[derive(Default)]
struct LinkHit {
    handle: Option<Hover>,
    line: Option<Connection>,
}

#[derive(Default)]
pub(in crate::compositor) struct Guides {
    pub(in crate::compositor) choices: Vec<Choice>,
    pub(in crate::compositor) hover: Option<(Connection, Point, String)>,
}

pub(in crate::compositor) struct Choice {
    pub(in crate::compositor) handle: Handle,
    pub(in crate::compositor) label: Option<String>,
    existing: Option<Link>,
}

impl Connection {
    // Match the exact three legs of draw_step, including reverse and negative coordinates.
    fn contains(self, point: Point) -> bool {
        let transpose = |(x, y)| {
            if self.direction.0 == 0 {
                (y, x)
            } else {
                (x, y)
            }
        };
        let (mut a, mut b) = (transpose(self.source.point), transpose(self.target.point));
        if a.0 > b.0 {
            std::mem::swap(&mut a, &mut b);
        }
        let mid = a.0 + (b.0 - a.0) / 2;
        let (u, v) = transpose(point);
        (a.0..=b.0).contains(&u)
            && ((u < mid && v == a.1)
                || (u > mid && v == b.1)
                || (u == mid && (a.1.min(b.1)..=a.1.max(b.1)).contains(&v)))
    }

    pub(in crate::compositor) fn new(
        (source, a): (PaneId, Point),
        (target, b): (PaneId, Point),
        vertical: bool,
    ) -> Self {
        let (dx, dy) = if vertical {
            (0, (b.1 - a.1).signum())
        } else {
            ((b.0 - a.0).signum(), 0)
        };
        Self {
            source: Handle {
                pane: source,
                point: (a.0 + dx, a.1 + dy),
            },
            target: Handle {
                pane: target,
                point: (b.0 - dx, b.1 - dy),
            },
            direction: (dx, dy),
        }
    }

    fn link(self) -> Link {
        (self.source.pane, self.target.pane)
    }

    // Center on the seam between the stroke and the adjacent cell. For
    // one-cell gaps this distinguishes the two ends of the same line.
    fn hit(self, x: f64, y: f64, over: Option<PaneId>) -> Option<(f64, Hover)> {
        let (dx, dy) = self.direction;
        [(self.target, 1.), (self.source, -1.)]
            .into_iter()
            .filter_map(|(end, sign)| {
                if over.is_some_and(|id| id != end.pane) {
                    return None;
                }
                let u = (end.point.0 as f64 + 0.5 + sign * dx as f64 * 0.5 - x).abs();
                let v = (end.point.1 as f64 + 0.5 + sign * dy as f64 * 0.5 - y).abs();
                (u < 1.0 && v <= 0.65).then_some((
                    u * u + 4. * v * v,
                    Hover {
                        handle: end,
                        connection: Some(self),
                    },
                ))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::compositor) struct Hover {
    pub(in crate::compositor) handle: Handle,
    pub(in crate::compositor) connection: Option<Connection>,
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::compositor) struct Wire {
    // When dragging the source, the fixed end is the receiving component.
    pub(in crate::compositor) from: Handle,
    pub(in crate::compositor) to: Point,
    pub(in crate::compositor) target: Option<PaneId>,
    // Keep the original connected until the user commits a valid replacement or deletes it.
    pub(in crate::compositor) original: Option<Link>,
    pressed_at: Option<(f64, f64)>,
    keyboard: bool,
}

impl Wire {
    fn start(hover: Hover, pressed_at: (f64, f64)) -> Self {
        let from = match hover.connection {
            Some(c) if c.source == hover.handle => c.target,
            Some(c) => c.source,
            None => hover.handle,
        };
        Self {
            pressed_at: Some(pressed_at),
            keyboard: false,
            from,
            to: hover.handle.point,
            target: None,
            original: hover.connection.map(Connection::link),
        }
    }

    fn moving_source(self) -> bool {
        self.original
            .is_some_and(|(_, target)| self.from.pane == target)
    }

    fn pick_up(&mut self, location: (f64, f64), point: Point) -> bool {
        let Some((x, y)) = self.pressed_at else {
            return false;
        };
        // Use screen pixels so the click tolerance stays the same at every zoom.
        if (x - location.0).hypot(y - location.1) > 5.0 {
            return false;
        }
        self.pressed_at = None;
        self.target = None;
        self.to = point;
        true
    }

    fn picked_link(self) -> Option<Link> {
        self.original.filter(|_| self.pressed_at.is_none())
    }

    fn link(self, pane: PaneId) -> Link {
        if self.moving_source() {
            (pane, self.from.pane)
        } else {
            (self.from.pane, pane)
        }
    }
}

fn handles((left, top, w, h): (f64, f64, u16, u16)) -> [Point; 4] {
    let (l, t) = (left.floor() as i64, top.floor() as i64);
    let (r, b) = (l + i64::from(w), t + i64::from(h));
    let (cx, cy) = ((l + r - 1).div_euclid(2), (t + b - 1).div_euclid(2));
    [(l - 1, cy), (r, cy), (cx, t - 1), (cx, b)]
}

impl State {
    fn link_handle(&self, x: f64, y: f64) -> Option<Handle> {
        let mut nearest = None;
        let mut distance = 5.0;
        // An app shares the position and identity of the shell underneath it.
        for item in self.space.items.iter().rev() {
            let Target::Terminal(pane) = item.target else {
                continue;
            };
            for point in handles(self.space.geometry(item)) {
                let d = (point.0 as f64 + 0.5 - x)
                    .abs()
                    .max(2.0 * (point.1 as f64 + 0.5 - y).abs());
                if d < distance {
                    nearest = Some(Handle { pane, point });
                    distance = d;
                }
            }
        }
        nearest
    }

    fn link_hover(&self, x: f64, y: f64) -> LinkHit {
        let over = match self
            .space
            .at(x, y, &self.window_panes, &self.terminal_visible_panes)
        {
            Some(Target::Terminal(pane)) if self.pane_style.space_frame(false).is_some() => {
                Some(pane)
            }
            Some(_) => return LinkHit::default(),
            None => None,
        };
        let Some(renderer) = &self.terminal_renderer else {
            return LinkHit::default();
        };
        let point = (x.floor() as i64, y.floor() as i64);
        let mut hit = LinkHit::default();
        let mut nearest = f64::INFINITY;
        // Test the stroke and its ends in one pass. Never inspect strokes
        // through a pane. At crossings, prefer the last line drawn.
        for &c in &renderer.connections {
            if let Some((distance, handle)) = c.hit(x, y, over)
                && distance < nearest
            {
                nearest = distance;
                hit.handle = Some(handle);
                hit.line = Some(c);
            } else if over.is_none() && hit.handle.is_none() && c.contains(point) {
                hit.line = Some(c);
            }
        }
        if over.is_none() && hit.handle.is_none() {
            hit.handle = self.link_handle(x, y).map(|handle| Hover {
                handle,
                connection: None,
            });
        }
        hit
    }

    fn link_destination(&self, x: f64, y: f64) -> Option<Handle> {
        let pane = match self
            .space
            .at(x, y, &self.window_panes, &self.terminal_visible_panes)
        {
            Some(Target::Terminal(id)) => id,
            Some(Target::App(surface)) => self.window_pane_id(&surface)?,
            None => self.link_handle(x, y).filter(|h| h.hit(x, y))?.pane,
        };
        self.space
            .guides
            .choices
            .iter()
            .find(|c| c.handle.pane == pane && c.label.is_some())
            .map(|c| c.handle)
    }

    fn wire_choices(&self, wire: Wire) -> Vec<Choice> {
        let from = wire.from;
        let distance = |&(u, v): &Point| u.abs_diff(from.point.0) + v.abs_diff(from.point.1) * 2;
        let Some(mux) = &self.multiplexer else {
            return vec![];
        };
        // Check the whole upstream set once for every forward drag.
        let mut excluded = rustc_hash::FxHashSet::default();
        let mut stack = vec![from.pane];
        while let Some(pane) = stack.pop() {
            if excluded.insert(pane)
                && let Some(p) = mux.pane(pane)
            {
                if wire.moving_source() {
                    stack.extend(
                        mux.panes()
                            .filter_map(|(id, p)| p.sources.contains(&pane).then_some(id)),
                    );
                } else {
                    stack.extend_from_slice(&p.sources);
                }
            }
        }
        let mut choices = Vec::new();
        for item in &self.space.items {
            let Target::Terminal(pane) = item.target else {
                continue;
            };
            if pane == from.pane {
                continue;
            }
            let point = handles(self.space.geometry(item))
                .into_iter()
                .min_by_key(distance)
                .unwrap();
            let handle = Handle { pane, point };
            let before = choices.len();
            if wire.keyboard {
                // Both directions can exist between a component and its terminal.
                for (a, b) in [(from.pane, pane), (pane, from.pane)] {
                    if self.connected(a, b) && !mux.pane(b).is_some_and(|p| p.is_dialog()) {
                        let direction = if a == from.pane { "To" } else { "From" };
                        choices.push(Choice {
                            handle,
                            existing: Some((a, b)),
                            label: Some(format!(
                                " Del disconnect · {direction} {} ",
                                self.notification_title(pane)
                            )),
                        });
                    }
                }
            }
            let (source, target) = wire.link(pane);
            let label = if self.connected(source, target)
                || (excluded.contains(&pane)
                    && mux.pane(target).is_some_and(|p| p.data_scope().is_some()))
            {
                None
            } else {
                self.link_payload(source, target).map(|payload| {
                    format!(" {} · {payload}  j/k ↵ ", self.notification_title(pane))
                })
            };
            if choices.len() == before || label.is_some() {
                choices.push(Choice {
                    handle,
                    label,
                    existing: None,
                });
            }
        }
        choices.sort_by_key(|c| (c.label.is_none(), distance(&c.handle.point)));
        choices
    }

    pub(in crate::compositor::state) fn link_motion(&mut self, location: (f64, f64)) -> bool {
        let (x, y) = self.space_point(location);
        if let Some(mut wire) = self.space.wire {
            if wire.keyboard {
                return true;
            }
            let dest = self.link_destination(x, y);
            wire.target = dest.map(|h| h.pane);
            wire.to = dest.map_or((x.floor() as i64, y.floor() as i64), |h| h.point);
            if self.space.wire != Some(wire) {
                self.space.wire = Some(wire);
                self.queue_terminal_redraw();
            }
            return true;
        }
        let LinkHit {
            handle: next,
            line: connection,
        } = self.link_hover(x, y);
        let changed = self.space.guides.hover.as_ref().map(|(c, ..)| *c) != connection;
        if changed {
            self.space.guides.hover = connection.map(|c| {
                let (a, b) = c.link();
                let payload = self
                    .link_payload(a, b)
                    .unwrap_or_else(|| "Pane context".into());
                (
                    c,
                    (x.floor() as i64, y.floor() as i64),
                    format!(
                        "{} → {} · {payload}",
                        self.notification_title(a),
                        self.notification_title(b)
                    ),
                )
            });
        }
        if self.space.handle != next || changed {
            self.space.handle = next;
            self.queue_terminal_redraw();
        }
        false
    }

    pub(in crate::compositor::state) fn link_button(
        &mut self,
        location: (f64, f64),
        left: bool,
        pressed: bool,
    ) -> bool {
        let (x, y) = self.space_point(location);
        if self.keyboard_link_active() {
            self.cancel_link();
            return true;
        }
        if let Some(mut wire) = self.space.wire.take() {
            if left && !pressed && wire.pick_up(location, (x.floor() as i64, y.floor() as i64)) {
                if let Some(choice) = self
                    .space
                    .guides
                    .choices
                    .first()
                    .filter(|c| c.label.is_some())
                {
                    wire.target = Some(choice.handle.pane);
                    wire.to = choice.handle.point;
                }
                self.space.wire = Some(wire);
            } else if left && let Some(dest) = self.link_destination(x, y) {
                self.drop_wire(wire, dest.pane);
            } else if left
                && pressed
                && let Some(old) = wire.picked_link()
                && self
                    .space
                    .at(x, y, &self.window_panes, &self.terminal_visible_panes)
                    .is_none()
                && self.link_hover(x, y).handle.is_none()
            {
                self.edit_connection(old, None);
            }
            if self.space.wire.is_none() {
                self.space.guides.choices.clear();
            }
            self.queue_terminal_redraw();
            return true;
        }
        if !left || !pressed || self.space.transition.is_some() {
            return false;
        }
        self.space.handle = None;
        let Some(hover) = self.link_hover(x, y).handle else {
            return false;
        };
        if hover.connection.is_none() && !hover.handle.hit(x, y) {
            return false;
        }
        // The extra hit area above a pane's top port can overlap the
        // dashed group handle. Keep the handle draggable along its full width.
        if hover.handle.point.1 != y.floor() as i64 && self.space.snapshot_header((x, y)).is_some()
        {
            return false;
        }
        self.cancel_space_camera();
        self.space.last_blank_click = None;
        let wire = Wire::start(hover, location);
        self.space.guides.hover = None;
        self.space.guides.choices = self.wire_choices(wire);
        self.space.wire = Some(wire);
        self.queue_terminal_redraw();
        true
    }

    fn drop_wire(&mut self, wire: Wire, dest: PaneId) {
        let (source, target) = wire.link(dest);
        if let Some(old) = wire.original {
            self.edit_connection(old, Some((source, target)));
        } else if let Err(error) = self.set_link(source, target, true) {
            self.notify(Kind::Warning, "Invalid connection", error.message, None);
        }
    }

    fn connected(&self, source: PaneId, target: PaneId) -> bool {
        self.multiplexer
            .as_ref()
            .and_then(|m| m.pane(target))
            .is_some_and(|p| p.sources.contains(&source))
            || self
                .multiplexer
                .as_ref()
                .and_then(|m| m.pane(source))
                .and_then(|p| p.destination)
                .is_some_and(|d| d.pane == target)
    }

    fn edit_connection(&mut self, old: Link, new: Option<Link>) {
        if !self.connected(old.0, old.1)
            || self.closing_panes.contains(&old.0)
            || self.closing_panes.contains(&old.1)
        {
            return;
        }
        // Validate and connect first. A rejected drop must leave the graph intact.
        if let Some((source, target)) = new {
            if (source, target) == old {
                return;
            }
            match self.update_link(source, target, true) {
                Ok(true) => {}
                Ok(false) => return,
                Err(error) => {
                    self.notify(Kind::Warning, "Invalid connection", error.message, None);
                    return;
                }
            }
        }
        // Replacing a single paste destination already removed its old edge.
        if let Some((source, target)) = new
            && !self.connected(old.0, old.1)
        {
            self.notify_connection("Reconnected", source, target);
            return;
        }
        match self.update_link(old.0, old.1, false) {
            Ok(true) => {
                let (source, target) = new.unwrap_or(old);
                let summary = if new.is_some() {
                    "Reconnected"
                } else {
                    "Disconnected"
                };
                self.notify_connection(summary, source, target);
            }
            Ok(false) => {}
            Err(error) => self.notify(Kind::Warning, "Connection changed", error.message, None),
        }
    }

    pub(in crate::compositor::state) fn link_hint(&self) -> Option<&'static str> {
        if self.keyboard_link_active() {
            return None;
        }
        self.space.wire?.picked_link()?;
        Some("Click empty space or Del to disconnect · Esc cancel")
    }

    pub(in crate::compositor::state) fn delete_link(&mut self) -> bool {
        let Some(link) = self.space.wire.and_then(Wire::picked_link) else {
            return false;
        };
        self.cancel_link();
        self.edit_connection(link, None);
        true
    }

    pub(in crate::compositor::state) fn cancel_link(&mut self) -> bool {
        self.space.handle = None;
        self.space.guides.hover = None;
        self.space.guides.choices.clear();
        if self.space.wire.take().is_none() {
            return false;
        }
        self.queue_terminal_redraw();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_test_follows_the_rendered_elbow_in_both_directions() {
        let a = PaneId::first();
        let b = PaneId::from_external(2).unwrap();
        for (start, end) in [((-6, -3), (3, 2)), ((3, 2), (-6, -3))] {
            let line = Connection::new((a, start), (b, end), false);
            for p in [(-5, -3), (-2, -3), (-2, 0), (-2, 2), (2, 2)] {
                assert!(line.contains(p));
            }
            assert!(!line.contains((0, 0)));
            assert!(!line.contains(start));
        }
    }

    #[test]
    fn dragging_either_end_preserves_the_direction_in_a_one_cell_gap() {
        let source = PaneId::first();
        let target = PaneId::from_external(2).unwrap();
        let other = PaneId::from_external(3).unwrap();
        let c = Connection::new((source, (-2, -3)), (target, (1, -1)), true);
        let drag = |x, y| Wire::start(c.hit(x, y, None).unwrap().1, (x, y));
        let input = drag(1.5, -1.1);
        assert_eq!(input.link(other), (source, other));
        let output = drag(-1.5, -2.0);
        assert_eq!(output.link(other), (other, target));
        assert!(c.hit(-1.5, -2., Some(other)).is_none());
        let c = Connection::new((source, (2, 1)), (target, (4, 1)), false);
        assert_eq!(c.hit(3.1, 1.5, None).unwrap().1.handle.pane, source);
        assert_eq!(c.hit(3.9, 1.5, None).unwrap().1.handle.pane, target);
    }

    #[test]
    fn clicking_an_endpoint_keeps_the_other_end_and_direction() {
        let a = PaneId::first();
        let b = PaneId::from_external(2).unwrap();
        let c = PaneId::from_external(3).unwrap();
        let link = Connection::new((a, (2, 1)), (b, (8, 1)), false);
        for (x, fixed, expected) in [(3.1, b, (c, b)), (7.9, a, (a, c))] {
            let hover = link.hit(x, 1.5, None).unwrap().1;
            let mut wire = Wire::start(hover, (x, 1.5));
            assert_eq!(wire.picked_link(), None);
            assert!(wire.pick_up((x, 1.5), (x.floor() as i64, 1)));
            assert_eq!(wire.picked_link(), Some((a, b)));
            assert!(!wire.pick_up((x, 1.5), (0, 0)));
            assert_eq!(wire.from.pane, fixed);
            assert_eq!(wire.link(c), expected);
            assert_eq!(wire.to, (x.floor() as i64, 1));
        }
    }

    #[test]
    fn handles_stay_outside_even_and_negative_cell_bounds() {
        assert_eq!(
            handles((-3.5, -1.2, 4, 3)),
            [(-5, -1), (0, -1), (-3, -3), (-3, 1)]
        );
    }
}
