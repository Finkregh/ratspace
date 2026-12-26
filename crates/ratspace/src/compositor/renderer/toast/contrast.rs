//! Cache a single feathered background behind the text and animated artwork.
use super::{MemoryRenderBuffer, PULSE_WIDTH};
use smithay::utils::Rectangle;

pub(super) fn backdrop(
    pixels: &mut MemoryRenderBuffer,
    size: (i32, i32),
    cell: (usize, usize),
    sprite: bool,
    background: [u8; 3],
) {
    let (width, height) = (size.0 as usize, size.1 as usize);
    let sprite_end = if sprite {
        (usize::from(PULSE_WIDTH) + 1) * cell.0
    } else {
        0
    };
    let fade = |distance: usize, extent: usize| {
        let t = (distance as f32 / extent as f32).min(1.0);
        (255.0 * t * t * (3.0 - 2.0 * t)) as u32
    };
    let horizontal: Vec<_> = (0..width)
        .map(|x| fade(x.min(width - 1 - x), cell.0))
        .collect();
    let _ = pixels.render().draw(|bytes| {
        for (y, row) in bytes.chunks_exact_mut(4 * width).enumerate() {
            let edge = y.min(height - 1 - y);
            let alpha = fade(edge.saturating_sub(cell.1 / 4), cell.1 / 2) * 248 / 255;
            // The sprite extends into the top margin, so fade closer to its edge.
            let art = fade(edge, (cell.1 / 3).max(1)) * 248 / 255;
            for (x, p) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let opacity = if x < sprite_end { art } else { alpha };
                let under = opacity * horizontal[x] * (255 - u32::from(p[3])) / (255 * 255);
                for (channel, bg) in p[..3].iter_mut().zip(background) {
                    *channel = channel.saturating_add((u32::from(bg) * under / 255) as u8);
                }
                p[3] += under as u8;
            }
        }
        Ok::<_, std::convert::Infallible>(vec![Rectangle::from_size(size.into())])
    });
}
