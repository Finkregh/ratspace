//! Apply contrast once when caching a banner or a frame of the meteor.
use super::{MemoryRenderBuffer, PULSE_HEIGHT, PULSE_WIDTH};
use smithay::utils::Rectangle;

// The artwork floats over the desktop. Only the text gets a soft backdrop.
pub(super) fn backdrop(
    pixels: &mut MemoryRenderBuffer,
    size: (i32, i32),
    cell: (usize, usize),
    sprite: bool,
    background: [u8; 3],
) {
    let (width, height) = (size.0 as usize, size.1 as usize);
    let left = if sprite {
        (usize::from(PULSE_WIDTH) + 1) * cell.0
    } else {
        0
    };
    let fade = |distance: usize, extent: usize| {
        let t = (distance as f32 / extent as f32).min(1.0);
        (255.0 * t * t * (3.0 - 2.0 * t)) as u32
    };
    let horizontal: Vec<_> = (left..width)
        .map(|x| fade((x - left).min(width - 1 - x), cell.0))
        .collect();
    let _ = pixels.render().draw(|bytes| {
        for (y, row) in bytes.chunks_exact_mut(4 * width).enumerate() {
            let edge = y.min(height - 1 - y);
            let alpha = fade(edge.saturating_sub(cell.1 / 4), cell.1 / 2) * 248 / 255;
            if alpha == 0 {
                continue;
            }
            for (p, x) in row.as_chunks_mut::<4>().0[left..]
                .iter_mut()
                .zip(&horizontal)
            {
                let under = alpha * x * (255 - u32::from(p[3])) / (255 * 255);
                for (channel, bg) in p[..3].iter_mut().zip(background) {
                    *channel = channel.saturating_add((u32::from(bg) * under / 255) as u8);
                }
                p[3] += under as u8;
            }
        }
        Ok::<_, std::convert::Infallible>(vec![Rectangle::from_size(size.into())])
    });
}

// A narrow black keyline behind the dots keeps the sprite readable on white.
// Work from the original alpha so the outline cannot spread into empty cells.
pub(super) fn outline(
    pixels: &mut MemoryRenderBuffer,
    stride: usize,
    cell: (usize, usize),
    left: usize,
) {
    let width = cell.0 * usize::from(PULSE_WIDTH);
    let height = cell.1 * usize::from(PULSE_HEIGHT);
    let _ = pixels.render().draw(|bytes| {
        let rows = bytes.chunks_exact_mut(stride * 4).take(height);
        let mut mask = vec![0u8; width * height];
        for (y, row) in rows.enumerate() {
            for (x, p) in row.as_chunks::<4>().0[left..left + width]
                .iter()
                .enumerate()
            {
                if p[3] == 0 {
                    continue;
                }
                for v in y.saturating_sub(2)..=(y + 2).min(height - 1) {
                    for u in x.saturating_sub(2)..=(x + 2).min(width - 1) {
                        let a = &mut mask[v * width + u];
                        let distance = u.abs_diff(x).pow(2) + v.abs_diff(y).pow(2);
                        *a = (*a).max(match distance {
                            0..=2 => p[3],
                            4..=5 => p[3] / 2,
                            _ => 0,
                        });
                    }
                }
            }
        }
        for (row, alpha) in bytes
            .chunks_exact_mut(stride * 4)
            .zip(mask.chunks_exact(width))
        {
            for (p, &a) in row.as_chunks_mut::<4>().0[left..].iter_mut().zip(alpha) {
                p[3] += (u16::from(255 - p[3]) * u16::from(a) / 280) as u8;
            }
        }
        Ok::<_, std::convert::Infallible>(vec![Rectangle::new(
            (left as i32, 0).into(),
            (width as i32, height as i32).into(),
        )])
    });
}
