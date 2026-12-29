pub(super) struct Star {
    pub(super) x: u32,
    y: u32,
    pixel: [u8; 4],
    glint: bool,
}

impl Star {
    pub(super) fn paint(&self, canvas: &mut [u8], width: u32, unit: u32) {
        let radius = if self.glint { 2 * unit } else { 0 };
        for y in self.y - radius..self.y + radius + unit {
            for x in self.x - radius..self.x + radius + unit {
                if (self.x..self.x + unit).contains(&x) || (self.y..self.y + unit).contains(&y) {
                    let offset = ((y * width + x) * 4) as usize;
                    canvas[offset..offset + 4].copy_from_slice(&self.pixel);
                }
            }
        }
    }
}

pub(super) fn starfield(
    width: u32,
    height: u32,
    scale: u32,
    bg: [u8; 3],
    muted: [u8; 3],
) -> Vec<Star> {
    // Precompute a sparse sky in logical pixels. No animation clock or extra frames.
    let rows = height / scale;
    if rows < 7 {
        return Vec::new();
    }
    let mut seed = 0x5EED_u32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    (3..(width / scale).saturating_sub(20))
        .step_by(21)
        .map(|x| {
            let glint = random().is_multiple_of(9);
            let intensity = if glint { 85 } else { 38 + random() % 40 };
            let [r, g, b] = std::array::from_fn(|i| {
                ((u32::from(bg[i]) * (100 - intensity) + u32::from(muted[i]) * intensity) / 100)
                    as u8
            });
            Star {
                x: (x + random() % 17) * scale,
                y: (3 + random() % (rows - 6)) * scale,
                pixel: [b, g, r, 255],
                glint,
            }
        })
        .collect()
}

#[test]
fn stars_fit_even_on_small_fractional_outputs() {
    for scale in 1..=4 {
        for w in 1..=160 {
            let h = 12 * scale;
            let mut canvas = vec![0; (w * h * 4) as usize];
            for star in starfield(w, h, scale, [0; 3], [255; 3]) {
                star.paint(&mut canvas, w, scale);
            }
        }
    }
}
