//! One transient, non-interactive layer shared by all outputs.
mod paint;
use super::{State, space::Target};
use crate::multiplexer::PaneId;
use paint::{Atlas, Flight, Region};
use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    utils::Transform,
};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Effect {
    atlas: Option<Atlas>,
    active: Option<Active>,
}

struct Active {
    start: Instant,
    duration: Duration,
    origin: PaneId,
    target: PaneId,
    flight: Flight,
    pixels: MemoryRenderBuffer,
    size: (i32, i32),
    output: (i32, i32),
    space: bool,
}

impl State {
    fn wormhole_region(&self, id: PaneId) -> Option<Region> {
        let grid = self.terminal_renderer.as_ref()?;
        let (w, h) = grid.cell_pixel_size();
        let (x, y, cols, rows) = if self.space.visible {
            let item = self.space.item(&Target::Terminal(id))?;
            let (x, y, c, r) = self.space.geometry(item);
            (
                x.floor() - self.space.x.floor(),
                y.floor() - self.space.y.floor(),
                c,
                r,
            )
        } else {
            let (_, r) = self
                .pane_arrangement()
                .into_iter()
                .find(|(pane, _)| *pane == id)?;
            (r.x.into(), r.y.into(), r.width, r.height)
        };
        let (width, height) = self.output_size;
        let xscale = w as f32 / width as f32;
        let yscale = h as f32 / height as f32;
        let r = Region {
            x: x as f32 * xscale,
            y: y as f32 * yscale,
            w: f32::from(cols) * xscale,
            h: f32::from(rows) * yscale,
        };
        (r.x < 1. && r.y < 1. && r.x + r.w > 0. && r.y + r.h > 0.).then_some(r)
    }

    pub(super) fn start_wormhole(&mut self, origin: &str, target: &str) {
        if self.detached() || self.animations.transfer.is_zero() || self.wormhole.active.is_some() {
            return;
        }
        let parse = |s: &str| PaneId::from_external(s.strip_prefix("pane-")?.parse().ok()?);
        let (Some(origin), Some(target)) = (parse(origin), parse(target)) else {
            return;
        };
        let Some(pane) = self.multiplexer.as_ref().and_then(|mux| mux.pane(origin)) else {
            return;
        };
        if pane.component_name() != Some("wormhole") || !pane.sources.contains(&target) {
            return;
        }
        let (Some(frame), Some(grid), Some(from)) = (
            pane.component_frame(),
            self.terminal_renderer.as_ref(),
            self.wormhole_region(origin),
        ) else {
            return;
        };
        let (w, h) = self.output_size;
        if w <= 0 || h <= 0 {
            return;
        }
        let scale = (1024. / w.max(h) as f32).min(1.);
        let size = (
            (w as f32 * scale).round().max(1.) as i32,
            (h as f32 * scale).round().max(1.) as i32,
        );
        if self.wormhole.atlas.is_none() {
            self.wormhole.atlas = grid.snapshot_name_renderer().and_then(Atlas::new).ok();
        }
        if self.wormhole.atlas.is_none() {
            return;
        }
        let flight = Flight::new(frame, from, self.wormhole_region(target), size);
        self.wormhole.active = Some(Active {
            start: Instant::now(),
            duration: self.animations.transfer.saturating_mul(2),
            origin,
            target,
            flight,
            size,
            output: self.output_size,
            space: self.space.visible,
            pixels: MemoryRenderBuffer::new(Fourcc::Abgr8888, size, 1, Transform::Normal, None),
        });
    }

    pub(super) fn animate_wormhole(&mut self, now: Instant) {
        let Some(a) = &self.wormhole.active else {
            return;
        };
        let t = now
            .saturating_duration_since(a.start)
            .div_duration_f32(a.duration);
        if t >= 1.
            || self.animations.transfer.is_zero()
            || self.splash.is_some()
            || a.output != self.output_size
            || a.space != self.space.visible
            || (a.space && self.wormhole_region(a.origin).is_none())
            || self.multiplexer.as_ref().is_none_or(|m| {
                m.pane(a.target).is_none()
                    || (!a.space
                        && !m.pane_is_visible(a.origin)
                        && !m.floating_pane_ids().any(|id| id == a.origin))
            })
        {
            self.wormhole.active = None;
        }
        self.request_redraw();
    }

    // Render only when the output actually consumes a frame, not on every PTY wake.
    pub(crate) fn wormhole_layer(&self) -> Option<(MemoryRenderBuffer, (i32, i32))> {
        let a = self.wormhole.active.as_ref()?;
        let t = a.start.elapsed().div_duration_f32(a.duration);
        if t >= 1. {
            return None;
        }
        let atlas = self.wormhole.atlas.as_ref()?;
        let mut pixels = a.pixels.clone();
        let _ = pixels.render().draw(|bytes| {
            a.flight.draw(bytes, atlas, t);
            Ok::<_, std::convert::Infallible>(vec![smithay::utils::Rectangle::from_size(
                a.size.into(),
            )])
        });
        Some((pixels, a.size))
    }
}
