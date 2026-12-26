//! Keep the name field attached to the selection, independent of the camera zoom.
use super::{Page, Picker, State};
use anyhow::Result;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::Line,
    widgets::Widget,
};
use smithay::{
    backend::renderer::element::memory::MemoryRenderBuffer,
    utils::{Physical, Rectangle},
};

type PixelRect = Rectangle<i32, Physical>;

pub(crate) struct Panel<'a> {
    pub pixels: &'a MemoryRenderBuffer,
    pub rect: PixelRect,
}

impl Picker {
    pub(super) fn draw(&mut self, output: (i32, i32)) -> Result<()> {
        let (cw, ch) = self.renderer.cell_pixel_size();
        let accent = ratatui::style::Color::Rgb(255, 201, 60);
        let compact = match &self.page {
            Page::Name { draft, .. } => {
                let max = (output.0 as usize / cw).saturating_sub(5);
                let name = &draft[draft.len().saturating_sub(max)..];
                Some(if draft.is_empty() {
                    " ✦ ▏Snapshot name ".to_owned()
                } else {
                    format!(" ✦ {name}▏ ")
                })
            }
            Page::Browse if self.names.is_empty() => {
                Some(" Drag around panes to save a snapshot ".to_owned())
            }
            _ => None,
        };
        if let Some(text) = compact {
            let mut rows = vec![Line::from(text).fg(accent)];
            if let Some(error) = &self.error {
                rows.push(Line::from(format!(" {error} ")).light_red());
            }
            let width = rows
                .iter()
                .map(Line::width)
                .max()
                .unwrap()
                .min(output.0 as usize / cw)
                .max(1);
            let area = Rect::new(0, 0, width as u16, rows.len() as u16);
            self.renderer
                .resize((cw * width) as i32, i32::from(area.height) * ch as i32);
            let mut buf = Buffer::empty(area);
            for (row, line) in area.rows().zip(rows) {
                line.render(row, &mut buf);
            }
            return self
                .renderer
                .draw(&buf, &(0..area.height).collect::<Vec<_>>(), None);
        }
        let width = (output.0 as usize / cw).clamp(1, 54);
        let rows = if matches!(self.page, Page::Browse) {
            self.names.len().clamp(1, 6)
        } else {
            1
        };
        let height = (output.1 as usize / ch).clamp(1, rows + 4);
        if self.renderer.cell_size() != (width as u16, height as u16) {
            self.renderer
                .resize((cw * width) as i32, (ch * height) as i32);
        }
        let area = Rect::new(0, 0, width as u16, height as u16);
        let mut buf = Buffer::empty(area);
        let body = area.height.saturating_sub(4).max(1) as usize;
        self.offset = self
            .offset
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(body));
        let mut line = |y: usize, l: Line| {
            if y < height {
                l.render(
                    Rect::new(1, y as u16, area.width.saturating_sub(2), 1),
                    &mut buf,
                );
            }
        };
        line(0, Line::from("✦ Snapshots").fg(accent).bold());
        let hint = match &self.page {
            Page::Browse => {
                line(1, Line::from("Drag across pane centers to save a workflow"));
                for (i, name) in self.names.iter().enumerate().skip(self.offset).take(body) {
                    let style = if self.selected == i {
                        Style::new().fg(accent).bold()
                    } else {
                        Style::new()
                    };
                    line(
                        2 + i - self.offset,
                        Line::from(format!(
                            "{} {name}",
                            if self.selected == i { "›" } else { " " }
                        ))
                        .style(style),
                    );
                }
                "↑↓ select   Enter restore   d copy   Del   Esc"
            }
            Page::Name { .. } => unreachable!(),
            Page::Delete(name) => {
                line(2, Line::from(format!("Delete {name}?")));
                "y delete   Esc cancel"
            }
        };
        if let Some(error) = &self.error {
            line(
                height.saturating_sub(2),
                Line::from(error.as_str()).light_red(),
            );
        }
        line(height - 1, Line::from(hint).fg(accent));
        self.renderer
            .draw(&buf, &(0..area.height).collect::<Vec<_>>(), None)
    }

    pub(super) fn panel(&self, width: i32) -> (i32, i32, i32) {
        let (w, h) = self.renderer.cell_size();
        let (cw, ch) = self.renderer.cell_pixel_size();
        let w = i32::from(w) * cw as i32;
        ((width - w) / 2, w, i32::from(h) * ch as i32)
    }
}

impl State {
    pub(crate) fn snapshot_panel(&self) -> Option<Panel<'_>> {
        let picker = self.space.snapshots.as_ref()?;
        if picker.drag.is_some() {
            return None;
        }
        let (width, height) = self.output_size;
        let (center, w, h) = picker.panel(width);
        let location = if matches!(picker.page, Page::Name { .. }) {
            let (x, y) = self
                .selection_outline()
                .map_or((center, (height - h) / 2), |rect| {
                    (rect.loc.x + 8, rect.loc.y - h / 2)
                });
            (
                x.clamp(0, (width - w).max(0)),
                y.clamp(0, (height - h).max(0)),
            )
        } else if picker.names.is_empty() {
            (center, (height - h - 8).max(0))
        } else {
            (center, 0)
        };
        Some(Panel {
            pixels: picker.renderer.pixels(),
            rect: Rectangle::new(location.into(), (w, h).into()),
        })
    }

    fn selection_outline(&self) -> Option<PixelRect> {
        let Page::Name {
            workflow,
            live: true,
            ..
        } = &self.space.snapshots.as_ref()?.page
        else {
            return None;
        };
        let bounds = self.space.snapshot_bounds(workflow.pane_ids())?;
        let (cw, ch) = self.terminal_renderer.as_ref()?.cell_pixel_size();
        // Keep the label and frame on screen for selections near a viewport edge.
        let clamp = |n: i64, size: usize, limit: i32| {
            (n * size as i64 + size as i64 / 2).clamp(0, i64::from((limit - 2).max(0))) as i32
        };
        let left = clamp(bounds.left, cw, self.output_size.0);
        let top = clamp(bounds.top, ch, self.output_size.1);
        let right = clamp(bounds.right, cw, self.output_size.0);
        let bottom = clamp(bounds.bottom, ch, self.output_size.1);
        Some(Rectangle::new(
            (left, top).into(),
            (right - left, bottom - top).into(),
        ))
    }

    pub(crate) fn snapshot_outline(&self, scale: f64) -> Option<PixelRect> {
        let p = self.space.snapshots.as_ref()?;
        if let Some((a, b)) = p.drag {
            let px = |n: f64| (n * scale).round() as i32;
            return Some(Rectangle::new(
                (px(a.0.min(b.0)), px(a.1.min(b.1))).into(),
                (px((a.0 - b.0).abs()).max(1), px((a.1 - b.1).abs()).max(1)).into(),
            ));
        }
        self.selection_outline()
    }
}
