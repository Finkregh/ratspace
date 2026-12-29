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

mod stars;
use stars::{Star, starfield};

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
            item.marker = None;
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
    let at = left
        .iter()
        .rposition(|i| matches!(i.action, Action::Api("tab.focus", _)))
        .map_or(0, |i| i + 1);
    if let Some(notice) = &model.panel.notice {
        left.insert(at, Item::new(format!("✦ {notice}"), Tone::Accent));
    }
    let mut r = runs(&right, inner, gap);
    let max_right = if settings.left.is_empty() && !settings.integration {
        inner
    } else {
        inner.saturating_sub((inner / 2).clamp(2, 44))
    };
    while right.len() > 1
        && (span(&r) > max_right
            || r.len() != right.len()
            || r.last()
                .is_some_and(|run| run.item.text != right.last().unwrap().text))
    {
        right.remove(0);
        r = runs(&right, inner, gap);
    }
    if span(&r) > max_right
        && matches!(
            settings.clock.format.as_str(),
            crate::config::DEFAULT_CLOCK | "%a %d %b  %H:%M"
        )
        && let [clock] = right.as_mut_slice()
        && model.modules.get("clock").and_then(|v| v.first()) == Some(clock)
        && let Some((_, time)) = clock.text.rsplit_once(' ')
    {
        clock.text = if max_right < 8 {
            time.get(..5).unwrap_or(time)
        } else {
            time
        }
        .to_owned();
        r = runs(&right, inner, gap);
    }
    if left.iter().any(|i| i.selected) && span(&r) + gap >= inner {
        r.clear();
    }
    let end = cols - edge - span(&r);
    let room = end.saturating_sub(edge + if r.is_empty() { 0 } else { gap });
    let middle_items = model.items(&settings.center);
    let urgent = middle_items.iter().position(|item| item.urgent);
    let reserve = middle_items.get(urgent.unwrap_or(0)).map_or(0, |item| {
        (item.text.width() as u16)
            .min(item.limit)
            .min(room / 3)
            .min(24)
    });
    let left_room = if reserve > 0 && room > 24 {
        room.saturating_sub(reserve + gap).max(1)
    } else {
        room
    };
    // Give tab numbers priority over miniatures on narrow displays.
    for max_panes in [1, usize::MAX] {
        let needed = left[..at]
            .iter()
            .map(|item| item.text.width() + if item.tiles.is_empty() { 0 } else { 3 })
            .sum::<usize>()
            + at.saturating_sub(1) * usize::from(gap);
        if needed <= usize::from(left_room) {
            break;
        }
        for item in &mut left[..at] {
            if item.tiles.len() <= max_panes {
                item.tiles.clear();
            }
        }
    }
    if model.panel.leader {
        let mut details = model.items(&settings.details);
        details.retain(|item| {
            !left.contains(item)
                && !middle_items.contains(item)
                && !right.contains(item)
                && model
                    .panel
                    .notice
                    .as_ref()
                    .is_none_or(|n| !n.eq_ignore_ascii_case(&item.text))
        });
        // Keep the session name anchored when there is room. On small screens,
        // prioritize the layout over session and remote labels while held.
        let available = left_room.saturating_sub(span(&runs(&left, left_room, gap)) + gap);
        if details
            .first()
            .is_some_and(|item| item.text.width() > usize::from(available))
        {
            let after = at + usize::from(model.panel.notice.is_some());
            left.splice(after..after, details);
        } else {
            left.extend(details);
        }
    }
    let mut l = runs(&left, left_room, gap);
    // Keep active mode labels readable even with a long row of tabs.
    if model.panel.notice.is_some() && (l.len() <= at || l[at].item.text != left[at].text) {
        left.retain(|i| i.selected || !matches!(i.action, Action::Api("tab.focus", _)));
        for item in &mut left {
            item.tiles.clear();
        }
        l = runs(&left, left_room, gap);
    }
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
            if width > usize::from(left_room) {
                break;
            }
            start -= 1;
        }
        l = runs(&left[start..], left_room, gap);
    }
    let start = edge + span(&l) + if l.is_empty() { 0 } else { gap };
    let available = end.saturating_sub(start + if r.is_empty() { 0 } else { gap });
    let mut center = runs(&middle_items, available, gap);
    // Keep the configured order when it fits. On narrow screens give the
    // pending question the center until the user answers it.
    if let Some(i) = urgent.filter(|&i| i > 0) {
        let request = &middle_items[i];
        let needed = request.text.width().min(usize::from(request.limit));
        if center
            .get(i)
            .is_none_or(|r| usize::from(r.end - r.start) < needed)
        {
            center = runs(std::slice::from_ref(request), available, gap);
        }
    }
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
    stars: Vec<Star>,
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
            stars: if a.stars {
                starfield(width, height, scale as u32)
            } else {
                vec![]
            },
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

    pub(super) fn color(&self, tone: Tone) -> [u8; 3] {
        self.palette[match tone {
            Tone::Normal => 0,
            Tone::Muted => 1,
            Tone::Accent => 2,
            Tone::Success => 3,
            Tone::Warning => 4,
            Tone::Color(c) => return c,
        }]
    }

    fn run_at(&self, x: f64) -> Option<&Run> {
        let col = (x * f64::from(self.size.2) / f64::from(self.cell)).floor() as u16;
        self.runs.iter().find(|r| (r.start..r.end).contains(&col))
    }

    pub fn hit(&self, x: f64) -> Action {
        self.run_at(x)
            .map_or(Action::None, |r| r.item.action.clone())
    }

    pub fn preview(&self, x: f64) -> Option<(i32, std::sync::Arc<super::preview::Preview>)> {
        let r = self.run_at(x)?;
        let mid = (u32::from(r.start) + u32::from(r.end)) * self.cell / 2;
        Some((mid as i32 / self.size.2, r.item.preview.clone()?))
    }

    pub fn update(&mut self, settings: &Settings, model: &Model) -> Result<Option<(i32, i32)>> {
        let (cols, _) = self.renderer.cell_size();
        let gap = (u32::from(settings.appearance.spacing) * self.size.2 as u32).div_ceil(self.cell)
            as u16;
        let next = layout(cols, gap, settings, model);
        // Preview-only changes (like a new sample at the same percentage)
        // update the hit targets without invalidating the bar's pixels.
        for (old, new) in self.runs.iter_mut().zip(&next) {
            old.item.preview.clone_from(&new.item.preview);
        }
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
            if let Some(tone) = run.item.marker {
                let [r, g, b] = self.color(tone);
                buf[(run.start + run.item.text.width() as u16 - 1, 0)].set_fg(Color::Rgb(r, g, b));
            }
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

    /// Return the horizontal span of the animated indicators and stars, if any.
    pub fn paint(&self, canvas: &mut [u8], tick: u32) -> Option<(i32, i32)> {
        let (w, h, scale) = self.size;
        let [r, g, b] = self.palette[5];
        for pixel in canvas.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&[b, g, r, 255]);
        }
        let mut pixels = self.renderer.pixels().clone();
        let _ = pixels.render().draw(|bytes| {
            if self.runs.is_empty() {
                return Ok(vec![]);
            }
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
        // A star never touches a label. Its position is stable across partial repaints.
        let mut first = w;
        let mut last = 0;
        let mut runs = self.runs.iter().peekable();
        for star in &self.stars {
            while runs
                .peek()
                .is_some_and(|r| u32::from(r.end) * self.cell + 5 * unit <= star.x)
            {
                runs.next();
            }
            if runs
                .peek()
                .is_some_and(|r| u32::from(r.start) * self.cell <= star.x + 5 * unit)
            {
                continue;
            }
            star.paint(canvas, w, unit, tick, self.color(Tone::Muted));
            first = first.min(star.x - 2 * unit);
            last = star.x + 3 * unit;
        }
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
            if let Some(meter) = item.battery
                && meter.column + 2 <= run.end - run.start
                && self.cell >= 7 * unit
                && h >= 12 * unit
            {
                let x = left + u32::from(meter.column) * self.cell;
                let width = self.cell * 2 - 3 * unit;
                let height = (h / 2).min(width * 2 / 3).max(9 * unit);
                let top = (h - height) / 2;
                let pad = 3 * unit;
                let edge = 2 * unit;
                rect(x, top, width, height, item.tone);
                rect(
                    x + width + unit,
                    top + height / 3,
                    edge,
                    height / 3,
                    item.tone,
                );
                rect(
                    x + edge,
                    top + edge,
                    width - 2 * edge,
                    height - 2 * edge,
                    Tone::Color(self.palette[5]),
                );
                let fill = (width - 2 * pad) * u32::from(meter.percent) / 100;
                rect(x + pad, top + pad, fill, height - 2 * pad, item.tone);
            }
            // The working dot shares the star clock and never reshapes the text.
            if let Some(tone) = item.marker
                && item.text.ends_with(' ')
            {
                let cx = left + self.cell * item.text.width() as u32 - self.cell / 2;
                let cy = h / 2;
                let radius = (self.cell / 4).min(cy).max(1);
                let strength = [255, 215, 160, 115, 160, 215][tick as usize % 6];
                let rgb = self
                    .color(tone)
                    .map(|c| (u32::from(c) * strength / 255) as u8);
                for dy in 0..radius {
                    let dx = (radius * radius - dy * dy).isqrt();
                    rect(
                        cx.saturating_sub(dx),
                        cy.saturating_sub(dy),
                        dx * 2,
                        1,
                        Tone::Color(rgb),
                    );
                    rect(cx.saturating_sub(dx), cy + dy, dx * 2, 1, Tone::Color(rgb));
                }
                first = first.min(left);
                last = last.max(right);
            }
            if item.recent_output {
                let size = (3 * unit).min(self.cell);
                rect(
                    left + (self.cell - size) / 2,
                    h.saturating_sub(size + unit),
                    size,
                    size,
                    Tone::Success,
                );
            }
            if item.selected {
                rect(
                    left,
                    h.saturating_sub(2 * unit),
                    right - left,
                    2 * unit,
                    item.tone,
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
                for tile in &item.tiles {
                    let [x, y, tw, th] = tile.bounds;
                    let px = |f: f64| (f * f64::from(width)).round() as u32;
                    let py = |f: f64| (f * f64::from(height)).round() as u32;
                    rect(
                        right - width + px(x).min(width - 1),
                        (h - height) / 2 + py(y),
                        px(x + tw).saturating_sub(px(x) + unit).max(1),
                        py(y + th).saturating_sub(py(y) + unit).max(1),
                        tile.tone,
                    );
                }
            }
        }
        (first < last).then(|| (first as i32, (last - first) as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn background_output_marks_only_the_inactive_tab_without_shifting_labels() {
        let cfg = Settings::default();
        let mut model = Model::default();
        model.update(
            crate::Update::Workspace(serde_json::json!({
                "tabs":[{"id":"tab-7","number":"1","focused":true},{"id":"tab-2","number":"10"}]
            })),
            &cfg,
        );
        let before = layout(120, 1, &cfg, &model);
        model.panel.output = vec![2, 7];
        let after = layout(120, 1, &cfg, &model);
        assert!(!after[0].item.recent_output);
        assert!(after[1].item.recent_output);
        assert_eq!(span(&before), span(&after));
        model.panel.output.clear();
        assert!(!layout(120, 1, &cfg, &model)[1].item.recent_output);
    }

    #[test]
    fn workspace_details_and_modes_leave_the_clock_in_place() {
        let cfg = Settings::default();
        let mut model = Model::default();
        model.update(crate::Update::Workspace(serde_json::json!({
            "mode":"space","session":"work",
            "tabs":[{"id":"a","number":"1","focused":true,"layout":"split","panes":["a"]}],
            "panes":[{"id":"a","title":"vim","active":true,"statuses":[{"state":"working","message":"Testing"}]}]
        })), &cfg);
        for (name, text) in [
            ("clock", "29-12-2026 13:24:52"),
            ("disk", "/ 50G free"),
            ("battery", "▰ 87%"),
        ] {
            model
                .modules
                .insert(name.into(), vec![Item::new(text, Tone::Normal)]);
        }
        let status = |items: &[Run]| {
            items
                .iter()
                .filter(|r| {
                    [
                        "29-12-2026 13:24:52",
                        "13:24:52",
                        "13:24",
                        "/ 50G free",
                        "▰ 87%",
                    ]
                    .contains(&r.item.text.as_str())
                })
                .map(|r| (r.start, r.item.text.clone()))
                .collect::<Vec<_>>()
        };
        for cols in 16..180 {
            model.panel = Default::default();
            let normal = layout(cols, 2, &cfg, &model);
            model.panel.leader = true;
            model.panel.notice = Some("Resize".into());
            let details = layout(cols, 2, &cfg, &model);
            assert_eq!(status(&normal), status(&details));
            let expected = match cols {
                16 => "13:24",
                17..=38 => "13:24:52",
                _ => "29-12-2026 13:24:52",
            };
            assert_eq!(normal.last().unwrap().item.text, expected, "{cols} columns");
            assert!(details.windows(2).all(|p| p[0].end <= p[1].start));
            if cols >= 100 {
                for label in ["✦ Resize", "split", "1 pane", "vim", "Testing"] {
                    assert!(details.iter().any(|r| r.item.text == label), "{label}");
                }
            }
        }
    }

    #[test]
    fn narrow_panels_keep_the_active_tab_visible() {
        let cfg = Settings::default();
        let mut model = Model::default();
        let tabs = (1..=9)
            .map(|id| {
                let mut item = Item::new(id.to_string(), Tone::Normal);
                item.tiles = [0., 0.5]
                    .map(|x| crate::Tile {
                        bounds: [x, 0., 0.5, 1.],
                        tone: Tone::Muted,
                    })
                    .to_vec();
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
    fn approval_stays_clickable_when_live_summaries_fill_the_center() {
        let cfg = Settings::default();
        let mut model = Model::default();
        model.update(
            crate::Update::Workspace(serde_json::json!({
                "panes":[
                    {"id":"a","component":"costs","compact":"$1234.56"},
                    {"id":"b","component":"watcher","compact":"Watching · 12 recent"},
                    {"id":"c","approval":{"question":"Run tests?"}}
                ]
            })),
            &cfg,
        );
        let narrow = layout(20, 1, &cfg, &model);
        assert!(narrow.iter().any(|r| r.item.text == "Run tests?"
            && matches!(&r.item.action, Action::Api("pane.focus", v) if v["id"] == "c")));
        let wide = layout(120, 1, &cfg, &model);
        assert_eq!(wide[0].item.text, "$1234.56");
        assert!(wide.iter().any(|r| r.item.text == "Run tests?"));
    }

    #[test]
    fn small_screens_keep_clock_and_never_overlap() {
        let settings = Settings::default();
        let mut model = Model::default();
        for (name, text) in [
            ("tabs", "1"),
            ("session", "some-long-session"),
            ("clock", "13:42"),
            ("activity", "74%  Running tests"),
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
