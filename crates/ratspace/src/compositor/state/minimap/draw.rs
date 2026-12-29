use super::{Color, Minimap, Pixels};
use smithay::utils::Rectangle;

struct Canvas<'a> {
    bytes: &'a mut [u8],
    width: i32,
    height: i32,
}

impl Canvas<'_> {
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, [r, g, b]: Color) {
        let start = x.max(0);
        let end = (x + w).min(self.width);
        if start >= end {
            return;
        }
        for row in y.max(0)..(y + h).min(self.height) {
            let at = ((row * self.width + start) * 4) as usize;
            self.bytes[at..at + 4 * (end - start) as usize]
                .as_chunks_mut::<4>()
                .0
                .fill([r, g, b, 255]);
        }
    }

    fn outline(&mut self, rect: Pixels, thickness: i32, color: Color) {
        let x = rect.loc.x;
        let y = rect.loc.y;
        let w = rect.size.w;
        let h = rect.size.h;
        self.fill(x, y, w, thickness, color);
        self.fill(x, y + h - thickness, w, thickness, color);
        self.fill(x, y, thickness, h, color);
        self.fill(x + w - thickness, y, thickness, h, color);
    }

    // Tiny tab labels stay legible without another font atlas on the host.
    fn label(&mut self, number: usize, center: i32, unit: i32, color: Color) {
        const DIGITS: [[u8; 5]; 10] = [
            [7, 5, 5, 5, 7],
            [2, 6, 2, 2, 7],
            [7, 1, 7, 4, 7],
            [7, 1, 7, 1, 7],
            [5, 5, 7, 1, 1],
            [7, 4, 7, 1, 7],
            [7, 4, 7, 5, 7],
            [7, 1, 2, 2, 2],
            [7, 5, 7, 5, 7],
            [7, 5, 7, 1, 7],
        ];
        let label = number.to_string();
        let mut x = center - (label.len() as i32 * 4 - 1) * unit / 2;
        for digit in label.bytes() {
            for (row, bits) in DIGITS[usize::from(digit - b'0')].iter().enumerate() {
                for col in 0..3 {
                    if bits & (4 >> col) != 0 {
                        self.fill(
                            x + col * unit,
                            self.height - (6 - row as i32) * unit,
                            unit,
                            unit,
                            color,
                        );
                    }
                }
            }
            x += 4 * unit;
        }
    }
}

fn blend(a: Color, b: Color, percent: u16) -> Color {
    std::array::from_fn(|i| {
        ((u16::from(a[i]) * (100 - percent) + u16::from(b[i]) * percent) / 100) as u8
    })
}

impl Minimap {
    pub(super) fn paint(&mut self, cfg: &spacebar::Settings) {
        let scene = &self.scene;
        let (width, height) = (scene.frame.size.w, scene.frame.size.h);
        let unit = scene.unit;
        let a = &cfg.appearance;
        let bg = spacebar::rgb(&a.background).expect("validated panel color");
        let muted = spacebar::rgb(&a.muted).expect("validated panel color");
        let accent = spacebar::rgb(&a.accent).expect("validated panel color");
        let _ = self.pixels.render().draw(|bytes| {
            bytes
                .as_chunks_mut::<4>()
                .0
                .fill([bg[0], bg[1], bg[2], 255]);
            let mut canvas = Canvas {
                bytes,
                width,
                height,
            };
            if a.stars {
                let mut seed = 1931_u32;
                let mut random = || {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    seed >> 8
                };
                for i in 0..width / (12 * unit) {
                    let x = random() as i32 % width;
                    let y = random() as i32 % (height - 10 * unit);
                    let color = blend(bg, muted, 25 + (random() % 55) as u16);
                    canvas.fill(x, y, unit, unit, color);
                    if i % 13 == 0 {
                        canvas.fill(x - 2 * unit, y, 5 * unit, unit, color);
                        canvas.fill(x, y - 2 * unit, unit, 5 * unit, color);
                    }
                }
            }
            for tile in &scene.tiles {
                let r = tile.rect;
                let fill = blend(bg, tile.color, if tile.active { 42 } else { 16 });
                canvas.fill(r.loc.x, r.loc.y, r.size.w, r.size.h, fill);
                canvas.outline(r, unit, tile.color);
            }
            for (i, tab) in scene.tabs.iter().enumerate() {
                let Some(x) = tab.center else { continue };
                canvas.label(
                    tab.number,
                    x,
                    unit + 1,
                    if i == scene.active { accent } else { muted },
                );
            }
            Ok::<_, std::convert::Infallible>(vec![Rectangle::from_size((width, height).into())])
        });
    }
}
