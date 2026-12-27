use crate::View;
use ratatui::layout::Rect;
use rustc_hash::FxHashMap;

#[derive(Clone, Copy, Debug)]
pub(super) struct Region {
    pub id: u64,
    pub area: Rect,
}
#[derive(Default)]
pub(super) struct Camera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    pub positions: FxHashMap<u64, [f64; 4]>,
}

impl Camera {
    pub fn zoom_at(&mut self, x: f64, y: f64, factor: f64) {
        let new = (self.zoom * factor).clamp(0.08, 4.);
        self.x = x - (x - self.x) * new / self.zoom;
        self.y = y - (y - self.y) * new / self.zoom;
        self.zoom = new;
    }
}
impl View {
    pub(super) fn arrange(&mut self, mut bounds: Rect) {
        self.bounds = bounds;
        bounds.height = bounds.height.saturating_sub(1);
        self.regions.clear();
        let Some(meta) = &self.meta else { return };
        let Some(tab) = meta.tabs.get(self.tab) else {
            return;
        };
        let panes = meta.panes.iter().filter(|p| tab.panes.contains(&p.id));
        let w = panes
            .clone()
            .map(|p| p.area.x.max(0) as u32 + u32::from(p.area.width))
            .max()
            .unwrap_or(1)
            .max(1);
        let h = panes
            .map(|p| p.area.y.max(0) as u32 + u32::from(p.area.height))
            .max()
            .unwrap_or(1)
            .max(1);
        let camera = &mut self.camera;
        if camera.zoom == 0. {
            camera.zoom = (bounds.width as f64 / (w + 8) as f64)
                .min(bounds.height as f64 / (h + 5) as f64)
                .clamp(0.08, 1.);
            camera.x = 2. - self.tab as f64 * (w + 8) as f64 * camera.zoom;
            camera.y = 1.;
        }
        for pane in &meta.panes {
            let r = pane.area;
            let area = if self.space {
                let Some(t) = meta.tabs.iter().position(|t| t.panes.contains(&pane.id)) else {
                    continue;
                };
                let [x, y, width, height] = *camera.positions.entry(pane.id).or_insert_with(|| {
                    let a = pane.space.unwrap_or(r);
                    let offset = if pane.space.is_none() {
                        t as f64 * (w + 8) as f64
                    } else {
                        0.
                    };
                    [
                        a.x as f64 + offset,
                        a.y as f64,
                        a.width.max(12) as f64,
                        a.height.max(5) as f64,
                    ]
                });
                let x = (x * camera.zoom + camera.x).round();
                let y = (y * camera.zoom + camera.y).round();
                let right = (x + (width * camera.zoom - 1.).max(8.)).min(bounds.width as f64);
                let bottom = (y + (height * camera.zoom - 1.).max(3.)).min(bounds.height as f64);
                Rect::new(
                    x as u16,
                    y as u16,
                    (right - x.max(0.)) as u16,
                    (bottom - y.max(0.)) as u16,
                )
            } else {
                if !tab.panes.contains(&pane.id) {
                    continue;
                }
                let scale = |x: i32, size: u16, max: u32| {
                    (u64::from(x.max(0) as u32) * u64::from(size) / u64::from(max)) as u16
                };
                let x = scale(r.x, bounds.width, w);
                let y = scale(r.y, bounds.height, h);
                Rect::new(
                    x,
                    y,
                    scale(r.x.saturating_add(r.width.into()), bounds.width, w).saturating_sub(x),
                    scale(r.y.saturating_add(r.height.into()), bounds.height, h).saturating_sub(y),
                )
            };
            if area.width >= 3 && area.height >= 3 {
                self.regions.push(Region { id: pane.id, area });
            }
        }
        self.regions.sort_by_key(|r| r.id == self.active);
    }
}

#[test]
fn zoom_preserves_the_world_point_beneath_the_mouse() {
    let mut c = Camera {
        x: -17.,
        y: 32.,
        zoom: 0.5,
        ..Default::default()
    };
    let at = |c: &Camera| ((31. - c.x) / c.zoom, (9. - c.y) / c.zoom);
    let point = at(&c);
    c.zoom_at(31., 9., 1.5);
    assert_eq!(at(&c), point);
}
