//! Only the name field needs a separate font. The outline uses the Space grid.
use super::{Editor, Selection, State};
use anyhow::Result;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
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

impl Editor {
    pub(super) fn draw(&mut self, output: (i32, i32)) -> Result<()> {
        let (cw, ch) = self.renderer.cell_pixel_size();
        let limit = (output.0 as usize / cw).max(1);
        let empty = self.draft.is_empty();
        let text = if empty {
            self.suggested.as_str()
        } else {
            &self.draft
        };
        let prefix = if self.expanding && text == self.suggested.as_str() {
            " Update "
        } else {
            " ✦ "
        };
        let prefix_width = prefix.chars().count();
        let width = (text.len() + prefix_width + 2)
            .max(self.error.as_ref().map_or(0, |s| s.len() + 2))
            .min(limit);
        let height = 1 + u16::from(self.error.is_some());
        let area = Rect::new(0, 0, width as u16, height);
        let mut buf = Buffer::empty(area);
        let gold = Color::Rgb(255, 201, 60);
        let inset = if width >= prefix_width + 2 {
            prefix_width
        } else {
            0
        };
        let offset = (self.cursor + inset + 2)
            .saturating_sub(width)
            .min(self.cursor);
        if inset > 0 {
            buf.set_string(0, 0, prefix, Style::new().fg(gold));
        }
        buf.set_string(
            inset as u16,
            0,
            &text[offset..],
            Style::new().fg(if empty {
                Color::Rgb(155, 169, 190)
            } else {
                gold
            }),
        );
        let cursor = (inset + self.cursor - offset) as u16;
        buf[(cursor, 0)].set_bg(gold).set_fg(Color::Rgb(16, 23, 38));
        if let Some(error) = &self.error {
            Line::from(format!(" {error} "))
                .light_red()
                .render(area.rows().next_back().unwrap(), &mut buf);
        }
        if self.renderer.cell_size() != (width as u16, height) {
            self.renderer
                .resize((cw * width) as i32, (ch * usize::from(height)) as i32);
        }
        self.renderer.draw(&buf, &[0, 1][..height as usize], None)
    }
}

impl State {
    pub(crate) fn snapshot_panel(&self) -> Option<Panel<'_>> {
        let Selection::Name(editor) = self.space.snapshots.as_ref()? else {
            return None;
        };
        let (cw, ch) = editor.renderer.cell_pixel_size();
        let (cols, rows) = editor.renderer.cell_size();
        let w = i32::from(cols) * cw as i32;
        let h = i32::from(rows) * ch as i32;
        let (width, height) = self.output_size;
        let (gw, gh) = self.terminal_renderer.as_ref()?.cell_pixel_size();
        let bounds = self.space.snapshot_bounds(editor.workflow.pane_ids())?;
        let x = (bounds.left + 1) * gw as i64;
        let y = bounds.top * gh as i64 + (gh as i64 - ch as i64) / 2;
        let x = x.clamp(0, i64::from((width - w).max(0))) as i32;
        let y = y.clamp(0, i64::from((height - h).max(0))) as i32;
        Some(Panel {
            pixels: editor.renderer.pixels(),
            rect: Rectangle::new((x, y).into(), (w, h).into()),
        })
    }

    pub(crate) fn snapshot_outline(&self, scale: f64) -> Option<PixelRect> {
        let Selection::Drag(a, b) = self.space.snapshots.as_ref()? else {
            return None;
        };
        let px = |n: f64| (n * scale).round() as i32;
        Some(Rectangle::new(
            (px(a.0.min(b.0)), px(a.1.min(b.1))).into(),
            (px((a.0 - b.0).abs()).max(1), px((a.1 - b.1).abs()).max(1)).into(),
        ))
    }
}
