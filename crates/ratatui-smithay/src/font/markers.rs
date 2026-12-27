//! Pixel-aligned markers for single-column box-drawing overstrikes.
//! Ordinary text and standalone triangles still use the selected font.
use super::GlyphMask;

impl GlyphMask {
    pub(super) fn marker(&mut self, mark: char) -> bool {
        let (dx, dy) = match mark {
            '▸' | '▶' => (1., 0.),
            '◂' | '◀' => (-1., 0.),
            '▴' | '▲' => (0., -1.),
            '▾' | '▼' => (0., 1.),
            '●' => (0., 0.),
            _ => return false,
        };
        // Full triangles terminate at the cell edge. Small ones sit on a
        // junction and point at the frame stroke through its center.
        let edge = matches!(mark, '▶' | '◀' | '▲' | '▼');
        let w = self.width as f32;
        let h = self.height as f32;
        let (cx, cy) = self.ink_center();
        let mut x = cx as f32;
        let mut y = cy as f32;
        // A bend can occupy the same cell as a tip. Sample the outgoing
        // stroke there, or the incoming stroke on a frame junction.
        let along = if edge { 1. } else { -1. };
        if dx != 0. {
            x = (w - 1.) * (if edge { 1. + dx } else { 1. }) * 0.5;
            let col = if along * dx > 0. { self.width - 1 } else { 0 };
            y = center(self.alpha.iter().skip(col).step_by(self.width)).unwrap_or(y);
        }
        if dy != 0. {
            y = (h - 1.) * (if edge { 1. + dy } else { 1. }) * 0.5;
            let row = if along * dy > 0. { self.height - 1 } else { 0 };
            x = center(self.alpha[row * self.width..][..self.width].iter()).unwrap_or(x);
        }
        let length = if edge {
            0.86 * w
        } else {
            (0.86 * w).min(if dx != 0. { w } else { h } * 0.5)
        };
        let slope = 0.46 * w / length;
        for (i, pixel) in self.alpha.iter_mut().enumerate() {
            let u = (i % self.width) as f32 - x;
            let v = (i / self.width) as f32 - y;
            let distance = if mark == '●' {
                0.40 * w - u.hypot(v)
            } else {
                let depth = -(dx * u + dy * v);
                let side = (dy * u - dx * v).abs();
                (length - depth).min((depth + 0.5) * slope - side)
            };
            *pixel = (*pixel).max(((distance + 0.5) * 255.) as u8);
        }
        true
    }
}

fn center<'a>(line: impl Iterator<Item = &'a u8>) -> Option<f32> {
    let mut ink = line.enumerate().filter(|(_, alpha)| **alpha != 0);
    let first = ink.next()?.0;
    let last = ink.last().map_or(first, |(x, _)| x);
    Some((first + last) as f32 * 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_tips_reach_the_edge_at_different_zoom_levels() {
        for w in [4, 9, 18, 30] {
            let h = 2 * w;
            for (arrow, x, y) in [
                ('▼', w / 2, h - 1),
                ('▲', w / 2, 0),
                ('▶', w - 1, h / 2),
                ('◀', 0, h / 2),
            ] {
                let mut mask = GlyphMask {
                    width: w,
                    height: h,
                    alpha: vec![0; w * h],
                    color: None,
                };
                mask.alpha[(h / 2) * w + w / 2] = 255;
                assert!(mask.marker(arrow));
                assert!(mask.alpha[y * w + x] > 0);
                assert!(mask.alpha.iter().filter(|&&a| a > 0).count() >= w);
            }
        }
    }
}
