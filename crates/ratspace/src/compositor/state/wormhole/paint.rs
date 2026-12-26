//! A bounded texture of characters, orbital trails and two tilted portal mouths.
//! Time is normalized, so a dropped frame never slows the transfer down.
use ratatui::{buffer::Buffer, layout::Rect};
use ratatui_smithay::RatatuiSmithay;
use std::f32::consts::TAU;

type Point = (f32, f32);
type Ink = [u8; 3];
const BLUE: Ink = [100, 195, 255];
const VIOLET: Ink = [183, 138, 255];
const GOLD: Ink = [255, 201, 83];
const WHITE: Ink = [237, 247, 255];

pub(super) struct Atlas(Vec<Vec<(i32, i32, u8)>>);
impl Atlas {
    pub fn new(mut font: RatatuiSmithay) -> anyhow::Result<Self> {
        font.set_font_size(12.)?;
        font.set_background_alpha(0);
        let (w, h) = font.cell_pixel_size();
        let mut row = Buffer::empty(Rect::new(0, 0, 94, 1));
        for (i, c) in row.content.iter_mut().enumerate() {
            c.set_char((33 + i as u8) as char);
        }
        font.resize((94 * w) as i32, h as i32);
        font.draw(&row, &[0], None)?;
        let mut glyphs = vec![Vec::new(); 94];
        font.pixels().clone().render().draw(|bytes| {
            for (i, p) in bytes.as_chunks::<4>().0.iter().enumerate() {
                if p[3] > 15 {
                    glyphs[(i / w) % 94].push((
                        (i % w) as i32 - w as i32 / 2,
                        (i / (94 * w)) as i32 - h as i32 / 2,
                        p[3],
                    ));
                }
            }
            Ok::<_, std::convert::Infallible>(vec![])
        })?;
        Ok(Self(glyphs))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Region {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Region {
    fn center(self, w: f32, h: f32) -> Point {
        (
            (self.x + self.w * 0.5).clamp(0.06, 0.94) * w,
            (self.y + self.h * 0.5).clamp(0.06, 0.94) * h,
        )
    }
}
struct Letter {
    at: Point,
    glyph: usize,
    seed: f32,
}
pub(super) struct Flight {
    width: i32,
    from: Region,
    start: Point,
    end: Point,
    radius: f32,
    letters: Vec<Letter>,
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn seed(i: usize) -> f32 {
    (i as u32).wrapping_mul(2654435769) as f32 / u32::MAX as f32
}

impl Flight {
    pub fn new(frame: &Buffer, from: Region, to: Option<Region>, size: (i32, i32)) -> Self {
        let (w, h) = (size.0 as f32, size.1 as f32);
        let start = from.center(w, h);
        let end = to
            .map(|r| r.center(w, h))
            .unwrap_or((if start.0 < w * 0.5 { w } else { 0. }, h * 0.5));
        let radius = (w.min(h) * 0.19).min(128.);
        let cols = frame.area.width.max(1) as usize;
        let mut letters = Vec::new();
        for (i, cell) in frame.content.iter().enumerate() {
            let Some(&c) = cell.symbol().as_bytes().first() else {
                continue;
            };
            if c == b' ' {
                continue;
            }
            let x = (from.x + from.w * ((i % cols) as f32 + 0.5) / cols as f32) * w;
            let y =
                (from.y + from.h * ((i / cols) as f32 + 0.5) / frame.area.height.max(1) as f32) * h;
            if x < 0. || y < 0. || x > w || y > h {
                continue;
            }
            let glyph = if c.is_ascii_graphic() { c } else { b'*' };
            letters.push(Letter {
                at: (x, y),
                glyph: (glyph - 33) as usize,
                seed: seed(i),
            });
            if letters.len() >= 240 {
                break;
            }
        }
        Self {
            width: size.0,
            from,
            start,
            end,
            radius,
            letters,
        }
    }

    pub fn draw(&self, bytes: &mut [u8], atlas: &Atlas, t: f32) {
        bytes.fill(0);
        let mut sky = Sky {
            bytes,
            width: self.width,
        };
        let alpha = ease(t * 8.) * ease((1. - t) * 7.);
        let entry = ease(t * 5.) * ease((0.82 - t) * 4.);
        let exit = ease((t - 0.27) * 4.) * ease((1. - t) * 5.);
        sky.veil(self.from, t);
        sky.portal(self.start, self.radius * entry, t, BLUE);
        sky.portal(self.end, self.radius * exit * 0.82, -t, VIOLET);
        // Strands of light stretch between the mouths as the letters cross.
        for i in 0..560 {
            let u = i as f32 / 560.;
            let wave = (1. - ((t - 0.22) * 1.95 - u).abs() * 2.6).max(0.);
            if wave <= 0. {
                continue;
            }
            for lane in 0..3 {
                let p = self.path(u, lane as f32 * TAU / 3. + t * 9.);
                sky.dot(p, if lane == 0 { GOLD } else { BLUE }, wave * 0.87);
            }
        }
        for letter in &self.letters {
            let u = (t - letter.seed * 0.21) * 1.31;
            if u <= 0. || u >= 1. {
                continue;
            }
            let angle = seed(letter.glyph * 7 + letter.at.0 as usize) * TAU;
            let at = |v: f32| {
                if v < 0.40 {
                    let k = ease((v - 0.08) / 0.32);
                    let (s, c) = (angle + k * TAU).sin_cos();
                    let orbit = self.radius * 0.64 * (k * std::f32::consts::PI).sin();
                    (
                        mix(letter.at.0, self.start.0, k) + orbit * c,
                        mix(letter.at.1 + v * v * 1800., self.start.1, k) + orbit * s * 0.7,
                    )
                } else if v < 0.8 {
                    self.path((v - 0.40) * 2.5, angle + v * 13.)
                } else {
                    let k = (v - 0.8) * 5.;
                    let (s, c) = (angle + k * 1.6).sin_cos();
                    (
                        self.end.0 + c * self.radius * k * 1.55,
                        self.end.1 + s * self.radius * k + k * k * 48.,
                    )
                }
            };
            let ink = if u < 0.4 {
                BLUE
            } else if u < 0.8 {
                GOLD
            } else {
                VIOLET
            };
            let a = alpha * ease(u * 12.) * ease((1. - u) * 6.);
            for j in 1..=5 {
                sky.dot(at(u - j as f32 * 0.002), ink, a * (6 - j) as f32 * 0.12);
            }
            sky.glyph(
                at(u),
                &atlas.0[letter.glyph],
                if letter.seed < 0.25 { WHITE } else { ink },
                a,
            );
        }
    }

    fn path(&self, u: f32, phase: f32) -> Point {
        let (s, c) = (phase + u * TAU).sin_cos();
        let arc = self.radius * (std::f32::consts::PI * u).sin();
        (
            mix(self.start.0, self.end.0, u) + arc * c * 0.22,
            mix(self.start.1, self.end.1, u) + arc * (s * 0.24 - 0.61),
        )
    }
}

struct Sky<'a> {
    bytes: &'a mut [u8],
    width: i32,
}
impl Sky<'_> {
    fn dot(&mut self, (x, y): Point, rgb: Ink, a: f32) {
        let (x, y) = (x.round() as i32, y.round() as i32);
        if x < 0 || x >= self.width || y < 0 {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        if let Some(p) = self.bytes.get_mut(i..i + 4) {
            let a = (255. * a) as u16;
            for k in 0..3 {
                p[k] = ((rgb[k] as u16 * a + p[k] as u16 * (255 - a)) / 255) as u8;
            }
            p[3] = (a + p[3] as u16 * (255 - a) / 255) as u8;
        }
    }
    fn glyph(&mut self, p: Point, mask: &[(i32, i32, u8)], ink: Ink, a: f32) {
        for &(x, y, v) in mask {
            self.dot((p.0 + x as f32, p.1 + y as f32), ink, a * (v as f32 / 255.));
        }
    }
    // Stagger the disappearing columns, then reveal the live picker underneath.
    fn veil(&mut self, r: Region, t: f32) {
        let w = self.width as usize;
        let h = self.bytes.len() / (w * 4);
        let x = (r.x.max(0.) * w as f32) as usize;
        let y = (r.y.max(0.) * h as f32) as usize;
        let right = ((r.x + r.w).min(1.) * w as f32) as usize;
        let bottom = ((r.y + r.h).min(1.) * h as f32) as usize;
        for col in (x..right).step_by(9) {
            let delay = 0.18 * seed(col);
            let a = ease((t - delay) * 9.) * ease((0.82 - t - delay) * 6.);
            if a == 0. {
                continue;
            }
            let shade = [
                (10. * a) as u8,
                (14. * a) as u8,
                (31. * a) as u8,
                (241. * a) as u8,
            ];
            for row in y..bottom {
                let at = row * w + col;
                self.bytes.as_chunks_mut::<4>().0[at..at + (right - col).min(9)].fill(shade);
            }
        }
    }

    fn portal(&mut self, (x, y): Point, r: f32, t: f32, ink: Ink) {
        if r < 1. {
            return;
        }
        let fade = (r / 24.).min(1.);
        // Dark throat, then an inclined accretion disk of broken spiral arcs.
        let extent = r.ceil() as i32;
        for dy in -extent..=extent {
            for dx in -extent..=extent {
                let d = (dx * dx + dy * dy) as f32 / (r * r);
                if d < 1. {
                    self.dot(
                        (x + dx as f32, y + dy as f32),
                        [4, 6, 18],
                        fade * (1. - d * d) * 0.94,
                    );
                }
            }
        }
        for arm in 0..9 {
            for i in 0..460 {
                let u = (i as f32 / 460. + t * 0.52).rem_euclid(1.);
                let spread = seed(i + arm * 31);
                let theta = arm as f32 * TAU / 9. + t * 7. + u * 4.5;
                let (s, c) = theta.sin_cos();
                let dist = r * (0.39 + u * u * 1.14 + spread * (0.04 + 0.12 * u));
                let pos = (x + dist * c, y + dist * (0.71 * s - 0.21 * c));
                let a = fade * (1. - u) * (1. - spread * 0.68);
                self.dot(pos, if arm % 3 == 0 { GOLD } else { ink }, a);
                self.dot((pos.0 + 1., pos.1), ink, a * 0.54);
            }
        }
        for i in 0..480 {
            let theta = i as f32 * TAU / 480.;
            let (s, c) = theta.sin_cos();
            let d = r * (0.41 + 0.03 * (theta * 3. + t * 10.).sin());
            self.dot(
                (x + d * c, y + d * (0.71 * s - 0.21 * c)),
                WHITE,
                fade * 0.8,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flight_crosses_the_desktop_and_clears_its_last_frame() {
        let mut frame = Buffer::empty(Rect::new(0, 0, 42, 12));
        for (i, c) in frame.content.iter_mut().enumerate().take(240) {
            c.set_char((33 + (i % 94) as u8) as char);
        }
        let atlas =
            Atlas::new(RatatuiSmithay::new(1, 1, 12., "monospace", [255; 3], [0; 3]).unwrap())
                .unwrap();
        let from = Region {
            x: 0.,
            y: 0.,
            w: 0.5,
            h: 1.,
        };
        let to = Region { x: 0.5, ..from };
        let size = (1024, 640);
        let flight = Flight::new(&frame, from, Some(to), size);
        let mut pixels = vec![0; 1024 * 640 * 4];
        flight.draw(&mut pixels, &atlas, 0.5);
        for x in [256, 512, 768] {
            assert!(
                pixels
                    .as_chunks::<4096>()
                    .0
                    .iter()
                    .any(|line| line[(x - 32) * 4..(x + 32) * 4].iter().any(|&v| v > 100))
            );
        }
        flight.draw(&mut pixels, &atlas, 1.);
        assert!(pixels.iter().all(|&b| b == 0));
    }
}
