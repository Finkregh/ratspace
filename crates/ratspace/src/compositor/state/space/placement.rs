//! Find a slot only when opening a pane. Never move a user's existing arrangement.
use super::{PaneId, Space, SpaceItem, State, Target};

impl Space {
    pub(super) fn vacant_slot(
        &self,
        id: PaneId,
        anchor: (f64, f64),
        (w, h): (f64, f64),
        parent: Option<&SpaceItem>,
    ) -> (f64, f64) {
        let obstacles = self
            .items
            .iter()
            .filter(|p| matches!(p.target,Target::Terminal(i) if i!=id));
        let (x, y) = (anchor.0.round(), anchor.1.round());
        let free = |x: f64, y: f64| {
            !obstacles.clone().any(|p| {
                x < p.x + f64::from(p.width) + 2.
                    && x + w + 2. > p.x
                    && y < p.y + f64::from(p.height) + 1.
                    && y + h + 1. > p.y
            })
        };
        if free(x, y) {
            return (x, y);
        }
        if let Some(p) = parent {
            // Prefer a forward flow. Fan out below the first child before going upstream.
            for (u, v) in [
                (p.x, p.y + f64::from(p.height) + 3.),
                (x, y + h + 3.),
                (p.x, p.y - h - 3.),
                (p.x - w - 6., y),
            ] {
                let (u, v) = (u.round(), v.round());
                if free(u, v) {
                    return (u, v);
                }
            }
        }
        // Sweep one row on crowded canvases. Always terminates, even with no
        // free space inside the viewport.
        let mut row: Vec<_> = obstacles
            .filter(|p| y < p.y + f64::from(p.height) + 1. && y + h + 1. > p.y)
            .collect();
        row.sort_unstable_by(|a, b| a.x.total_cmp(&b.x));
        let mut slot = x;
        for p in row {
            if slot + w + 2. <= p.x {
                break;
            }
            if slot < p.x + f64::from(p.width) + 2. {
                slot = (p.x + f64::from(p.width) + 6.).ceil();
            }
        }
        (slot, y)
    }
}

impl State {
    // Pan the shortest distance required. Never zoom the rest of the workspace
    // when a new pane fits at the current scale.
    pub(super) fn reveal_placement(&mut self, x: f64, y: f64, w: u16, h: u16) {
        let Some(renderer) = self.terminal_renderer.as_ref() else {
            return;
        };
        let font = renderer.font_size();
        let (cols, rows) = self.terminal_size();
        let reveal = |start: f64, point: f64, size: u16, view: u16, margin: f64| {
            let span = f64::from(view);
            let low = point + f64::from(size) + margin - span;
            let high = point - margin;
            if low <= high {
                start.clamp(low, high)
            } else {
                high
            }
        };
        let left = reveal(self.space.x, x, w, cols, 2.);
        let top = reveal(self.space.y, y, h, rows, 1.);
        if (left, top) != (self.space.x, self.space.y) {
            self.animate_space_camera(
                (left, top, left + f64::from(cols), top + f64::from(rows)),
                font,
                self.animations.camera,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn branches_avoid_siblings_and_full_viewports() {
        let mut space = Space::default();
        let id = |i| PaneId::from_external(i).unwrap();
        for i in 1..=32 {
            let source = space.items.first();
            let (x, y) = space.vacant_slot(
                id(i),
                (if i == 1 { 0. } else { 70. }, 0.),
                (64., 20.),
                source,
            );
            if i == 2 {
                assert_eq!((x, y), (70., 0.));
            }
            if i == 3 {
                assert_eq!((x, y), (0., 23.));
            }
            assert!(
                space
                    .items
                    .iter()
                    .all(|p| (x - p.x).abs() >= 66. || (y - p.y).abs() >= 21.)
            );
            space.items.push(SpaceItem {
                target: Target::Terminal(id(i)),
                x,
                y,
                width: 64,
                height: 20,
                from: (x, y, 64, 20),
                moved: true,
            });
        }
    }
}
