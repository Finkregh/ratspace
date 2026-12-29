//! Lay out one line. The two edges take priority over the transient center.
//! All pointer targets come from the same clipped runs used for painting.
use super::{Action, Item, Model, Settings, Tone, config::rgb};
use anyhow::Result;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};
use ratatui_smithay::RatatuiSmithay;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, PartialEq)]
struct Run {
    item: Item,
    start: u16,
    end: u16,
}

fn runs(items: &[Item], available: u16, spacing: u16) -> Vec<Run> {
    let mut out = Vec::new();
    let mut x = 0u16;
    for item in items {
        let preview = if item.tiles.is_empty() { 0 } else { 3 };
        let count = (item.text.width().min(item.limit as usize) as u16) + preview;
        let width = count.min(available.saturating_sub(x));
        if width <= preview {
            break;
        }
        let mut item = item.clone();
        if item.text.width() > usize::from(width - preview) {
            let mut used = 0;
            let mut end = 0;
            for (i, c) in item.text.char_indices() {
                used += unicode_width::UnicodeWidthChar::width(c).unwrap_or_default();
                if used >= usize::from(width - preview) {
                    break;
                }
                end = i + c.len_utf8();
            }
            item.text.truncate(end);
            item.text.push('…');
        }
        let next = x + width;
        out.push(Run {
            item,
            start: x,
            end: next,
        });
        x = next.saturating_add(spacing);
    }
    out
}

fn span(runs: &[Run]) -> u16 {
    runs.last().map_or(0, |r| r.end)
}

fn layout(cols: u16, gap: u16, settings: &Settings, model: &Model) -> Vec<Run> {
    let edge = u16::from(cols >= 8);
    let inner = cols.saturating_sub(2 * edge);
    let mut left = model.items(&settings.left);
    let mut right = model.items(&settings.right);
    if model.details {
        for name in ["layout", "pane"] {
            if !settings.has(name)
                && let Some(items) = model.workspace.modules.get(name)
            {
                left.extend_from_slice(items);
            }
        }
        if let Some(original) = model.modules.get("clock").and_then(|v| v.first())
            && let Some(clock) = right.iter_mut().find(|i| *i == original)
        {
            clock.text = chrono::Local::now().format("%a %d %b  %H:%M").to_string();
        }
    }
    let mut r = runs(&right, inner, gap);
    let max_right = if left.is_empty() {
        inner
    } else {
        inner.saturating_sub((inner / 3).clamp(2, 18))
    };
    while right.len() > 1 && (span(&r) > max_right || r.len() != right.len()) {
        right.remove(0);
        r = runs(&right, inner, gap);
    }
    if left.iter().any(|i| i.selected) && span(&r) + gap >= inner {
        r.clear();
    }
    let end = cols - edge - span(&r);
    let room = end.saturating_sub(edge + if r.is_empty() { 0 } else { gap });
    let mut l = runs(&left, room, gap);
    // Drop miniatures first, then scroll the group to keep the current tab reachable.
    if let Some(active) = left.iter().position(|i| i.selected)
        && !l.iter().any(|r| r.item.selected)
    {
        for item in &mut left {
            item.tiles.clear();
        }
        let mut start = active;
        let mut width = left[active].text.width();
        while start > 0 {
            width += usize::from(gap) + left[start - 1].text.width();
            if width > usize::from(room) {
                break;
            }
            start -= 1;
        }
        l = runs(&left[start..], room, gap);
    }
    let start = edge + span(&l) + if l.is_empty() { 0 } else { gap };
    let mut center = runs(
        &model.items(&settings.center),
        end.saturating_sub(start + if r.is_empty() { 0 } else { gap }),
        gap,
    );
    let middle = ((cols - span(&center)) / 2)
        .min(end.saturating_sub(span(&center) + gap))
        .max(start);
    for (group, x) in [(&mut l, edge), (&mut center, middle), (&mut r, end)] {
        for run in group {
            run.start += x;
            run.end += x;
        }
    }
    l.extend(center);
    l.extend(r);
    l
}

pub struct Painter {
    renderer: RatatuiSmithay,
    size: (u32, u32, i32),
    runs: Vec<Run>,
    cell: u32,
    palette: [[u8; 3]; 6],
}

impl Painter {
    pub fn new(cfg: &Settings, width: u32, height: u32, scale: i32) -> Result<Self> {
        let a = &cfg.appearance;
        let bg = rgb(&a.background)?;
        let fg = rgb(&a.foreground)?;
        let mut renderer = RatatuiSmithay::new(
            width as i32,
            height as i32,
            a.font_size * scale as f32,
            &a.font,
            fg,
            bg,
        )?;
        let (cw, ch) = renderer.cell_pixel_size();
        renderer.resize(width as i32, ch as i32);
        Ok(Self {
            renderer,
            size: (width, height, scale),
            runs: vec![],
            cell: cw as u32,
            palette: [
                fg,
                rgb(&a.muted)?,
                rgb(&a.accent)?,
                rgb(&a.success)?,
                rgb(&a.warning)?,
                bg,
            ],
        })
    }

    pub fn matches(&self, w: u32, h: u32, scale: i32) -> bool {
        self.size == (w, h, scale)
    }

    fn color(&self, tone: Tone) -> [u8; 3] {
        self.palette[match tone {
            Tone::Normal => 0,
            Tone::Muted => 1,
            Tone::Accent => 2,
            Tone::Success => 3,
            Tone::Warning => 4,
            Tone::Color(c) => return c,
        }]
    }

    pub fn hit(&self, x: f64) -> Action {
        let col = (x * f64::from(self.size.2) / f64::from(self.cell)).floor() as u16;
        self.runs
            .iter()
            .find(|r| (r.start..r.end).contains(&col))
            .map_or(Action::None, |r| r.item.action.clone())
    }

    pub fn update(&mut self, settings: &Settings, model: &Model) -> Result<Option<(i32, i32)>> {
        let (cols, _) = self.renderer.cell_size();
        let gap = (u32::from(settings.appearance.spacing) * self.size.2 as u32).div_ceil(self.cell)
            as u16;
        let next = layout(cols, gap, settings, model);
        if next == self.runs {
            return Ok(None);
        }
        let mut buf = Buffer::empty(Rect::new(0, 0, cols, 1));
        for run in &next {
            let [r, g, b] = self.color(run.item.tone);
            buf.set_stringn(
                run.start,
                0,
                &run.item.text,
                usize::from(run.end - run.start),
                Style::default().fg(Color::Rgb(r, g, b)),
            );
        }
        self.renderer.draw(&buf, &[0], None)?;
        let mut left = cols;
        let mut right = 0;
        for (one, two) in [(&next, &self.runs), (&self.runs, &next)] {
            for run in one.iter().filter(|r| !two.contains(r)) {
                left = left.min(run.start.saturating_sub(1));
                right = right.max((run.end + 1).min(cols));
            }
        }
        self.runs = next;
        Ok(Some((
            (left as u32 * self.cell) as i32,
            ((right - left) as u32 * self.cell) as i32,
        )))
    }

    pub fn paint(&self, canvas: &mut [u8]) {
        let (w, h, scale) = self.size;
        let [r, g, b] = self.palette[5];
        for pixel in canvas.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&[b, g, r, 255]);
        }
        if self.runs.is_empty() {
            return;
        }
        let mut pixels = self.renderer.pixels().clone();
        let _ = pixels.render().draw(|bytes| {
            let stride = w as usize * 4;
            let rows = bytes.len() / stride;
            let offset = (h as usize).saturating_sub(rows) / 2 * stride;
            let skip = rows.saturating_sub(h as usize) / 2 * stride;
            for (dst, src) in canvas[offset..]
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(bytes[skip..].as_chunks::<4>().0)
            {
                dst.copy_from_slice(&[src[2], src[1], src[0], 255]);
            }
            Ok::<_, std::convert::Infallible>(vec![])
        });
        let unit = scale as u32;
        for run in &self.runs {
            let item = &run.item;
            let left = run.start as u32 * self.cell;
            let right = run.end as u32 * self.cell;
            let mut rect = |x: u32, y: u32, width: u32, height: u32, tone| {
                let [r, g, b] = self.color(tone);
                for row in y..(y + height).min(h) {
                    for col in x..(x + width).min(w) {
                        let start = ((row * w + col) * 4) as usize;
                        canvas[start..start + 4].copy_from_slice(&[b, g, r, 255]);
                    }
                }
            };
            if item.selected {
                rect(
                    left,
                    h.saturating_sub(2 * unit),
                    right - left,
                    2 * unit,
                    Tone::Accent,
                );
            }
            if let Some(progress) = item.progress {
                rect(
                    left,
                    h.saturating_sub(unit),
                    (right - left) * u32::from(progress) / 100,
                    unit,
                    Tone::Success,
                );
            }
            if !item.tiles.is_empty() {
                let width = self.cell * 2;
                let height = (width * 2 / 3).min(h * 2 / 3);
                let xmax = item
                    .tiles
                    .iter()
                    .map(|t| u32::from(t[0]) + u32::from(t[2]))
                    .max()
                    .unwrap_or(1)
                    .max(1);
                let ymax = item
                    .tiles
                    .iter()
                    .map(|t| u32::from(t[1]) + u32::from(t[3]))
                    .max()
                    .unwrap_or(1)
                    .max(1);
                for &[x, y, tw, th] in &item.tiles {
                    rect(
                        right - width + u32::from(x) * width / xmax,
                        (h - height) / 2 + u32::from(y) * height / ymax,
                        (u32::from(tw) * width / xmax).saturating_sub(unit).max(1),
                        (u32::from(th) * height / ymax).saturating_sub(unit).max(1),
                        item.tone,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn narrow_panels_keep_the_active_tab_visible() {
        let cfg = Settings::default();
        let mut model = Model::default();
        let tabs = (1..=9)
            .map(|id| {
                let mut item = Item::new(id.to_string(), Tone::Normal);
                item.tiles = vec![[0, 0, 20, 10], [20, 0, 20, 10]];
                item.selected = id == 8;
                item
            })
            .collect();
        model.modules.insert("tabs".into(), tabs);
        model
            .modules
            .insert("clock".into(), vec![Item::new("10:42", Tone::Normal)]);
        for cols in 1..60 {
            let entries = layout(cols, 2, &cfg, &model);
            assert!(
                entries
                    .iter()
                    .any(|r| r.item.selected && r.item.text == "8")
            );
        }
    }

    #[test]
    fn small_screens_keep_clock_and_never_overlap() {
        let settings = Settings::default();
        let mut model = Model::default();
        for (name, text) in [
            ("tabs", "1"),
            ("session", "some-long-session"),
            ("clock", "13:42"),
            ("activity", "✅ Test passed"),
            ("network", "eth0"),
        ] {
            model
                .modules
                .insert(name.into(), vec![Item::new(text, Tone::Normal)]);
        }
        for width in 1..160 {
            let items = layout(width, 2, &settings, &model);
            assert!(items.windows(2).all(|p| p[0].end <= p[1].start));
            assert!(
                items
                    .iter()
                    .all(|i| i.end <= width && i.item.text.width() <= usize::from(i.end - i.start))
            );
            if width > 10 {
                assert_eq!(items.last().unwrap().item.text, "13:42");
            }
        }
    }
}
