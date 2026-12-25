use smithay::utils::{Buffer as BufferCoords, Rectangle};

use crate::font::{FontRenderer, GlyphKey, GlyphMask};

/// Smithay composites premultiplied RGBA pixels.
pub(super) fn rgba([r, g, b]: [u8; 3], alpha: u8) -> [u8; 4] {
    if alpha == 255 {
        return [r, g, b, 255];
    }
    let scale = |v: u8| ((u16::from(v) * u16::from(alpha) + 127) / 255) as u8;
    [scale(r), scale(g), scale(b), alpha]
}

/// Solid blocks are cell geometry. Painting them directly avoids allocating a
/// glyph key, looking up a mask and alpha blending every pixel of a TUI image.
pub(super) enum Ink {
    Blank,
    Full,
    Upper,
    Lower,
    Text(GlyphKey),
}

/// Holds one changed terminal cell ready for pixel painting.
pub(super) struct PaintCell {
    pub(super) x: u16,
    pub(super) y: u16,
    pub(super) columns: u16,
    pub(super) edge: Option<crate::edge::Edge>,
    pub(super) ink: Ink,
    pub(super) foreground: [u8; 3],
    pub(super) background: [u8; 4],
}

/// Paints a cell background and blends its cached glyph mask.
pub(super) fn paint_cell(
    buffer: &mut [u8],
    (pixel_width, pixel_height): (usize, usize),
    (cell_width, cell_height): (usize, usize),
    paint: &PaintCell,
    font: &FontRenderer,
    outside: [u8; 4],
) {
    let x = usize::from(paint.x) * cell_width;
    let y = usize::from(paint.y) * cell_height;
    let width = cell_width * usize::from(paint.columns);
    let size = (pixel_width, pixel_height);
    let fill = |pixels: &mut [u8], top, height, color| {
        fill_rect(pixels, size, x, top, width, height, color);
    };
    match paint.ink {
        Ink::Full => return fill(buffer, y, cell_height, rgba(paint.foreground, 255)),
        Ink::Upper | Ink::Lower => {
            let foreground = rgba(paint.foreground, 255);
            let (top, bottom) = if matches!(paint.ink, Ink::Upper) {
                (foreground, paint.background)
            } else {
                (paint.background, foreground)
            };
            let half = cell_height.div_ceil(2);
            fill(buffer, y, half, top);
            return fill(buffer, y + half, cell_height - half, bottom);
        }
        Ink::Blank | Ink::Text(_) => fill(buffer, y, cell_height, paint.background),
    }
    if let Some(edge) = paint.edge {
        let visible = width.min(pixel_width.saturating_sub(x));
        for dy in 0..cell_height.min(pixel_height.saturating_sub(y)) {
            let start = ((y + dy) * pixel_width + x) * 4;
            edge.paint(
                &mut buffer[start..start + visible * 4],
                dy,
                cell_width,
                outside,
            );
        }
    }
    if let Ink::Text(key) = &paint.ink
        && let Some(glyph) = font.glyph(key)
    {
        // Six-dot Braille occupies the upper three rows of a four-row
        // character. Center the grip below the stroke without moving text.
        let offset = if paint.edge.is_some() && key.text == "⠿" {
            (cell_height / 2).saturating_sub(glyph.ink_center().1 as usize)
        } else {
            0
        };
        blend_mask(
            buffer,
            pixel_width,
            pixel_height.min(y + cell_height),
            x,
            y + offset,
            glyph,
            paint.foreground,
        );
    }
}

/// Fills a clipped rectangle in the retained RGBA buffer.
pub(super) fn fill_rect(
    buffer: &mut [u8],
    (pixel_width, pixel_height): (usize, usize),
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    color: [u8; 4],
) {
    let right = x.saturating_add(width).min(pixel_width);
    let bottom = y.saturating_add(height).min(pixel_height);
    let left = x.min(pixel_width);
    let (pixels, _) = buffer.as_chunks_mut::<4>();
    for row in y.min(pixel_height)..bottom {
        let start = row * pixel_width;
        pixels[start + left..start + right].fill(color);
    }
}

/// Blends a glyph's mask and optional color image over its background.
pub(super) fn blend_mask(
    buffer: &mut [u8],
    pixel_width: usize,
    pixel_height: usize,
    x: usize,
    y: usize,
    glyph: &GlyphMask,
    foreground: [u8; 3],
) {
    for mask_y in 0..glyph.height {
        let target_y = y + mask_y;
        if target_y >= pixel_height {
            break;
        }
        for mask_x in 0..glyph.width {
            let target_x = x + mask_x;
            if target_x >= pixel_width {
                break;
            }
            let coverage = glyph.alpha[mask_y * glyph.width + mask_x] as u32;
            if coverage == 0 && glyph.color.is_none() {
                continue;
            }
            let index = (target_y * pixel_width + target_x) * 4;
            if coverage != 0 {
                for (channel, ink) in [foreground[0], foreground[1], foreground[2], 255]
                    .into_iter()
                    .enumerate()
                {
                    let background = buffer[index + channel] as u32;
                    buffer[index + channel] =
                        ((ink as u32 * coverage + background * (255 - coverage) + 127) / 255) as u8;
                }
            }
            if let Some(color) = &glyph.color {
                let offset = (mask_y * glyph.width + mask_x) * 4;
                let opacity = u32::from(color[offset + 3]);
                if opacity != 0 {
                    for channel in 0..4 {
                        let background = u32::from(buffer[index + channel]);
                        buffer[index + channel] = (u32::from(color[offset + channel])
                            + (background * (255 - opacity) + 127) / 255)
                            .min(255) as u8;
                    }
                }
            }
        }
    }
}

/// Inverts the cell under a block cursor.
pub(super) fn invert_cell(
    buffer: &mut [u8],
    (pixel_width, pixel_height): (usize, usize),
    (cell_width, cell_height): (usize, usize),
    (x, y): (u16, u16),
    background: [u8; 3],
) {
    let x = usize::from(x) * cell_width;
    let y = usize::from(y) * cell_height;
    for row in y..y.saturating_add(cell_height).min(pixel_height) {
        for col in x..x.saturating_add(cell_width).min(pixel_width) {
            let index = (row * pixel_width + col) * 4;
            // Restore the missing background before inversion, including when
            // the cursor is on the second half of a wide glyph.
            let missing = 255 - buffer[index + 3];
            let fill = rgba(background, missing);
            for channel in 0..3 {
                buffer[index + channel] =
                    255 - buffer[index + channel].saturating_add(fill[channel]);
            }
            buffer[index + 3] = 255;
        }
    }
}

/// Keep single-key updates local. Join identical spans on adjacent rows so a
/// full repaint still needs just one upload, including any fractional margins.
pub(super) fn damage_rectangles(
    (width, height): (i32, i32),
    (cell_width, cell_height): (usize, usize),
    cols: u16,
    spans: &[std::ops::Range<u16>],
) -> Vec<Rectangle<i32, BufferCoords>> {
    let mut damage: Vec<Rectangle<i32, BufferCoords>> = Vec::new();
    for (row, span) in spans.iter().enumerate() {
        if span.is_empty() {
            continue;
        }
        let x = i32::from(span.start) * cell_width as i32;
        let y = (row * cell_height) as i32;
        let right = if span.end == cols {
            width
        } else {
            i32::from(span.end) * cell_width as i32
        };
        let bottom = if row + 1 == spans.len() {
            height
        } else {
            y + cell_height as i32
        };
        if let Some(last) = damage.last_mut()
            && last.loc.x == x
            && last.size.w == right - x
            && last.loc.y + last.size.h == y
        {
            last.size.h = bottom - last.loc.y;
        } else {
            damage.push(Rectangle::new(
                (x, y).into(),
                (right - x, bottom - y).into(),
            ));
        }
    }
    damage
}

/// Adds an in-bounds row to a damage list once.
pub(super) fn add_row(rows: &mut Vec<u16>, row: u16, row_count: u16) {
    if row < row_count && !rows.contains(&row) {
        rows.push(row);
    }
}

#[cfg(test)]
mod tests {
    use super::{GlyphMask, blend_mask, rgba};

    #[test]
    fn local_damage_joins_rows_and_includes_partial_margins() {
        let damage =
            super::damage_rectangles((83, 87), (8, 16), 10, &[1..3, 1..3, 0..0, 1..3, 9..10]);
        let bounds: Vec<_> = damage
            .iter()
            .map(|r| (r.loc.x, r.loc.y, r.size.w, r.size.h))
            .collect();
        assert_eq!(bounds, [(8, 0, 16, 32), (8, 48, 16, 16), (72, 64, 11, 23)]);
        let full = super::damage_rectangles((4, 6), (8, 16), 1, std::slice::from_ref(&(0..1)));
        assert_eq!(full[0].size, (4, 6).into());
    }

    #[test]
    fn cursor_is_opaque_on_a_transparent_cell() {
        let mut pixels = [0; 8];
        super::invert_cell(&mut pixels, (2, 1), (1, 1), (1, 0), [20, 40, 60]);
        assert_eq!(pixels, [0, 0, 0, 0, 235, 215, 195, 255]);
    }

    #[test]
    fn glyphs_composite_over_premultiplied_backgrounds() {
        let glyph = GlyphMask {
            width: 3,
            height: 1,
            alpha: vec![0, 128, 255],
            color: None,
        };
        let mut pixels = [rgba([20, 40, 60], 128); 3];
        blend_mask(
            pixels.as_flattened_mut(),
            3,
            1,
            0,
            0,
            &glyph,
            [210, 220, 230],
        );
        assert_eq!(
            pixels,
            [
                [10, 20, 30, 128],
                [110, 120, 130, 192],
                [210, 220, 230, 255]
            ]
        );
    }

    #[test]
    fn blends_color_glyphs_without_tinting_them() {
        let glyph = GlyphMask {
            width: 2,
            height: 1,
            alpha: vec![0, 0],
            color: Some(vec![80, 40, 10, 128, 0, 0, 0, 0]),
        };
        let mut pixels = vec![20, 40, 60, 255, 20, 40, 60, 255];
        blend_mask(&mut pixels, 2, 1, 0, 0, &glyph, [255, 255, 255]);
        assert_eq!(pixels, [90, 60, 40, 255, 20, 40, 60, 255]);
    }

    #[test]
    fn blends_monochrome_glyphs_and_clips_at_the_edge() {
        let glyph = GlyphMask {
            width: 2,
            height: 1,
            alpha: vec![128, 255],
            color: None,
        };
        let mut pixels = vec![20, 40, 60, 255];
        blend_mask(&mut pixels, 1, 1, 0, 0, &glyph, [220, 140, 60]);
        assert_eq!(pixels, [120, 90, 60, 255]);
    }
}
