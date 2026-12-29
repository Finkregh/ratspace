pub const LOGO: [&str; 6] = [
    r"               __",
    r"   _________ _/ /__________  ____ _________",
    r"  / ___/ __ `/ __/ ___/ __ \/ __ `/ ___/ _ \",
    r" / /  / /_/ / /_(__  ) /_/ / /_/ / /__/  __/",
    r"/_/   \__,_/\__/____/ .___/\__,_/\___/\___/",
    r"                   /_/",
];

use super::Prompt;
use font8x8::{BASIC_FONTS, UnicodeFonts};

#[derive(Clone, Copy, Debug, Default, serde::Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "wayland", derive(clap::ValueEnum))]
#[serde(rename_all = "lowercase")]
pub enum Animation {
    #[default]
    Random,
    Warp,
    Aurora,
    Rain,
}

impl Animation {
    pub(super) fn choose(self) -> Self {
        match self {
            Self::Random => {
                *fastrand::choice([Self::Warp, Self::Aurora, Self::Rain].iter()).unwrap()
            }
            other => other,
        }
    }
}

const NIGHT: u32 = 0xff080e20;
const GOLD: u32 = 0xffffcc62;
const ICE: u32 = 0xffaedfff;

/// Fixed pixel budget, independent of display DPI. Pixels are native ARGB8888.
pub struct Scene {
    w: i32,
    h: i32,
    pixels: Vec<u32>,
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let n = (t.clamp(0., 1.) * 256.) as u32;
    let channel =
        |shift: u32| (((a >> shift & 255) * (256 - n) + (b >> shift & 255) * n) >> 8) << shift;
    0xff000000 | channel(16) | channel(8) | channel(0)
}

fn noise(mut n: u32) -> f32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}

impl Scene {
    pub fn new(width: i32, height: i32) -> Self {
        let w = 720;
        let h = (i64::from(height.max(1)) * 720 / i64::from(width.max(1))).clamp(168, 1440) as i32;
        Self {
            w,
            h,
            pixels: vec![NIGHT; (w * h) as usize],
        }
    }

    pub fn size(&self) -> (i32, i32) {
        (self.w, self.h)
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.pixels)
    }

    fn dot(&mut self, x: i32, y: i32, color: u32) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.pixels[(y * self.w + x) as usize] = color;
        }
    }

    fn glyph(&mut self, ch: char, x: i32, y: i32, s: i32, color: u32) {
        if let Some(bitmap) = BASIC_FONTS.get(ch) {
            for (row, mut bits) in bitmap.into_iter().enumerate() {
                while bits != 0 {
                    let col = bits.trailing_zeros() as i32;
                    bits &= bits - 1;
                    for dy in 0..s {
                        for dx in 0..s {
                            self.dot(x + col * s + dx, y + row as i32 * s + dy, color);
                        }
                    }
                }
            }
        }
    }

    fn text(&mut self, text: &str, y: i32, color: u32) {
        let x = self.w / 2 - text.len() as i32 * 8;
        for (i, c) in text.chars().enumerate() {
            self.glyph(c, x + i as i32 * 16, y, 2, color);
        }
    }

    fn stars(&mut self, t: f32, warp: bool) {
        for i in 0..650 {
            let speed = 0.07 + noise(i + 707) * 0.18;
            let depth = (noise(i) + t * speed).fract();
            let scale = if warp { depth.powi(3) } else { 1. };
            let x = (noise(i + 1616) - 0.5) * self.w as f32;
            let y = (noise(i + 2424) - 0.5) * self.h as f32;
            let light = if warp {
                depth * depth
            } else {
                (depth * std::f32::consts::TAU).sin() * 0.32 + 0.38
            };
            let count = if warp {
                1 + (depth.powi(5) * 14.) as i32
            } else {
                1
            };
            for j in 0..count {
                let k = scale - j as f32 * 0.0025;
                self.dot(
                    self.w / 2 + (x * k) as i32,
                    self.h / 2 + (y * k) as i32,
                    mix(
                        NIGHT,
                        if i % 7 == 0 { GOLD } else { ICE },
                        light * (1. - j as f32 / count as f32),
                    ),
                );
            }
        }
    }

    fn aurora(&mut self, t: f32) {
        for x in 0..self.w {
            let u = x as f32 * 0.014;
            let y =
                self.h as f32 * (0.62 + 0.13 * (u + t * 0.6).sin() + 0.055 * (u * 2.7 - t).cos());
            let tint = mix(
                0xff7854ec,
                0xff38e4c4,
                (u * 0.5 + t * 0.45).sin() * 0.5 + 0.5,
            );
            let power = 0.19 + 0.1 * (u * 11. + t).sin() + 0.07 * (u * 5. - t * 1.3).cos();
            for j in -120..24 {
                let l = if j < 0 {
                    1. + j as f32 / 120.
                } else {
                    1. - j as f32 / 24.
                };
                self.dot(x, y as i32 + j, mix(NIGHT, tint, l * l * power));
            }
        }
    }

    fn rain(&mut self, t: f32) {
        let letters = b"ratspace01+.:";
        for i in 0..72 {
            let y =
                ((noise(i) * 900. + t * (24. + noise(i + 100) * 48.)) as i32 % (self.h + 180)) - 10;
            for k in 0..18 {
                let c =
                    letters[((i * 17 + k * 5 + (t * 3.) as u32) % letters.len() as u32) as usize];
                let tint = if k == 0 { 0xff6edcc2 } else { 0xff216465 };
                self.glyph(
                    c as char,
                    i as i32 * 10,
                    y - k as i32 * 10,
                    1,
                    mix(NIGHT, tint, 1. - k as f32 / 18.),
                );
            }
        }
    }

    fn wordmark(&mut self, mode: Animation, t: f32, shift: i32) {
        let (a, b) = match mode {
            Animation::Rain => (0xff4cefc3, 0xffe6ffd5),
            Animation::Aurora => (0xffb899ff, 0xff88ffff),
            _ => (GOLD, 0xfffff6cb),
        };
        let y0 = self.h / 2 - 48 + shift + ((t * 1.2).sin() * 4.) as i32;
        for (row, line) in LOGO.iter().enumerate() {
            for (i, c) in line.chars().enumerate() {
                if c == ' ' {
                    continue;
                }
                let f = i as f32 / 44.;
                let seed = noise(row as u32 * 100 + i as u32);
                // Assemble the lettering from individual glyphs at different depths.
                let fly = (1.0 - (t - 0.18 - seed * 0.34) * 1.6).clamp(0., 1.).powi(3);
                let x = self.w / 2 + ((i as f32 - 22.) * 15. * (1. + fly * 2.)) as i32;
                let wave = if mode == Animation::Aurora {
                    ((f * 8. - t * 1.4).sin() * 5.) as i32
                } else {
                    0
                };
                let y = y0 + row as i32 * 16 + wave + ((seed - 0.5) * fly * 450.) as i32;
                let glint = (1. - (f - (t * 0.32 % 2. - 0.5)).abs() * 6.).max(0.);
                let color = mix(mix(a, b, 0.5 + 0.5 * (f * 6. - t).sin()), 0xffffffff, glint);
                self.glyph(c, x + 2, y + 3, 2, 0xff141833);
                self.glyph(c, x, y, 2, mix(NIGHT, color, 1. - fly));
            }
        }
    }

    pub(super) fn draw(&mut self, mode: Animation, t: f32, prompt: Prompt) {
        self.pixels.fill(NIGHT);
        let mid = self.h / 2;
        if t < 0.24 && prompt == Prompt::Hidden {
            // Collapse to a phosphor line without sampling the unlocked desktop.
            let p = t / 0.24;
            let half = ((1. - p.powi(4)) * self.w as f32 * 0.5) as i32;
            let rows = (mid as f32 * (1. - p).powi(6)) as i32;
            for j in -rows - 2..=rows + 2 {
                let color = mix(NIGHT, ICE, (1. - j.abs() as f32 / (rows + 3) as f32) * p);
                for i in -half..half {
                    self.dot(self.w / 2 + i, mid + j, color);
                }
            }
            return;
        }
        match mode {
            Animation::Rain => self.rain(t),
            Animation::Aurora => {
                self.aurora(t);
                self.stars(t, false);
            }
            _ => self.stars(t, true),
        }
        if prompt == Prompt::Hidden {
            self.wordmark(mode, t, 0);
            return;
        }
        if self.h > 300 {
            self.wordmark(mode, t, -91);
        }
        let (label, color) = match prompt {
            Prompt::Checking => ("Checking...", ICE),
            Prompt::Rejected => ("Try again", 0xffff8888),
            Prompt::Accepted => ("Unlocked", 0xff70edb0),
            _ => ("Password", GOLD),
        };
        for j in -31..=31 {
            for x in self.w / 2 - 176..self.w / 2 + 176 {
                self.dot(
                    x,
                    mid + j,
                    if j.abs() == 31 {
                        mix(NIGHT, color, 0.66)
                    } else {
                        0xff10192c
                    },
                );
            }
        }
        self.text(label, mid - 16, color);
        if let Prompt::Password(n) = prompt {
            let n = n.min(24) as i32;
            for i in 0..n {
                self.glyph('*', self.w / 2 - n * 6 + i * 12, mid + 9, 1, ICE);
            }
            if t.fract() < 0.65 {
                self.glyph('_', self.w / 2 + n * 6, mid + 9, 1, GOLD);
            }
        } else {
            self.text(
                match prompt {
                    Prompt::Accepted => "OK",
                    Prompt::Rejected => "!",
                    _ => "...",
                },
                mid + 6,
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scenes_are_opaque_and_animated() {
        for mode in [Animation::Aurora, Animation::Warp, Animation::Rain] {
            let mut scene = Scene::new(1280, 720);
            scene.draw(mode, 2., Prompt::Hidden);
            let first = scene.pixels.clone();
            scene.draw(mode, 3., Prompt::Hidden);
            assert_ne!(first, scene.pixels);
            assert!(scene.pixels.iter().all(|p| p >> 24 == 255));
        }
    }
}
