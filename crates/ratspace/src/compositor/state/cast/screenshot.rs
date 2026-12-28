//! One-shot captures use the same physical pixels and region picker as screencasts.
use super::{Capture, Source, State, source::Bounds};
use crate::{multiplexer::MultiplexerAction, notifications::appearance::Kind};
use anyhow::{Context, Result};

impl Capture {
    pub(in crate::compositor::state) fn taking_screenshot(&self) -> bool {
        self.screenshot.is_some()
    }
}

impl State {
    pub(in crate::compositor::state) fn screenshot(&mut self, action: MultiplexerAction) {
        if self.detached()
            || self.cast.picker.is_some()
            || self.cast.taking_screenshot()
            || self.clipboard.saving_screenshot()
        {
            return;
        }
        let source = match action {
            MultiplexerAction::Screenshot => Source::Screen,
            MultiplexerAction::ScreenshotRegion => return self.pick_screenshot_region(),
            MultiplexerAction::ScreenshotPane => {
                let target = if self.space.visible && self.fullscreen.is_none() {
                    self.space
                        .focus
                        .clone()
                        .or_else(|| self.space.selected.clone())
                } else {
                    self.multiplexer
                        .as_ref()
                        .filter(|m| !m.active_tab_empty())
                        .map(|m| self.capture_target(m.active_pane_id()))
                };
                let Some(target) = target else {
                    self.notify(
                        Kind::Warning,
                        "No focused pane",
                        "Select a pane to capture",
                        None,
                    );
                    return;
                };
                Source::Pane(target)
            }
            _ => return,
        };
        self.cast.screenshot = Some(source);
        self.request_redraw();
    }

    // Wait for the first frame without the picker, outline or leader overlay.
    pub(super) fn capture_screenshot(&mut self, source: Source) {
        if let Err(e) = self.save_frame(source) {
            self.notify(Kind::Warning, "Screenshot failed", e.to_string(), None);
        }
        self.request_redraw();
    }

    fn save_frame(&mut self, source: Source) -> Result<()> {
        let (Bounds::Visible(rect) | Bounds::Clipped(rect)) = source.bounds(self) else {
            anyhow::bail!("The selected area is no longer visible");
        };
        let pixels = self
            .snapshot_region(rect)
            .context("Could not read the display")?;
        self.clipboard
            .save_screenshot(pixels, rect.size.w as u32, rect.size.h as u32)
    }
}
