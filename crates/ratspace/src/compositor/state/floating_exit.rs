//! A floating pane leaves no gap for the layout to animate. Keep only its
//! last visible pixels while it shrinks and fades, never the input target.
use super::{Animation, State};
use crate::multiplexer::PaneId;
use anyhow::{Context, Result};
use smithay::{
    backend::renderer::{
        ImportMem,
        element::{Kind, memory::MemoryRenderBufferRenderElement},
    },
    utils::{Physical, Rectangle},
};
use std::time::Instant;

pub(super) struct FloatingExit {
    pub(super) clock: Animation,
    pixels: super::MemoryRenderBuffer,
    rect: Rectangle<i32, Physical>,
}

impl State {
    pub(super) fn capture_floating_exit(&mut self, id: PaneId) {
        if self.detached()
            || self.space.visible
            || self.animations.close.is_zero()
            || self.tab_transition.is_some()
            || !self
                .multiplexer
                .as_ref()
                .is_some_and(|mux| mux.pane_is_floating(id))
        {
            return;
        }
        let Some((location, size)) = self.pane_bounds(id) else {
            return;
        };
        let Some(output) = self.output.as_ref() else {
            return;
        };
        let rect = Rectangle::new(location.into(), size)
            .to_physical_precise_round(output.current_scale().fractional_scale());
        if let Some(pixels) = self.snapshot_region(rect) {
            self.floating_exit = Some(FloatingExit {
                clock: Animation::new(Instant::now(), self.animations.close),
                pixels,
                rect,
            });
        }
    }

    pub(crate) fn floating_exit_element<R: ImportMem>(
        &self,
        renderer: &mut R,
        scale: f64,
    ) -> Result<Option<MemoryRenderBufferRenderElement<R>>>
    where
        R::TextureId: Clone + Send + 'static,
        R::Error: std::error::Error + Send + Sync + 'static,
    {
        let Some(exit) = &self.floating_exit else {
            return Ok(None);
        };
        let t = exit.clock.progress(Instant::now());
        let eased = t * t * (3.0 - 2.0 * t);
        let size = exit.rect.size.to_f64();
        let inset = size.to_point().upscale(0.10 * eased);
        let dst = size
            .downscale(scale)
            .upscale(1.0 - 0.20 * eased)
            .to_i32_round();
        if dst.is_empty() {
            return Ok(None);
        }
        MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            exit.rect.loc.to_f64() + inset,
            &exit.pixels,
            Some((1.0 - eased) as f32),
            Some(Rectangle::from_size((size.w, size.h).into())),
            Some((dst.w, dst.h).into()),
            Kind::Unspecified,
        )
        .map(Some)
        .context("upload closing floating pane")
    }
}
