//! Borderless notification text. Rasterize only when a group changes, then
//! composite the cached rows and a tiny Braille sprite independently.
mod preview;
use super::{RatatuiBuffer, RatatuiSmithay, TerminalRenderer};
use crate::{
    multiplexer::PaneId,
    notifications::{
        Inbox, Notification,
        appearance::{FRAMES, Kind},
    },
    ui::UiPalette,
};
pub(crate) use preview::NotificationPreview;
use ratatui::{
    prelude::*,
    widgets::{Paragraph, Wrap},
};
use rustc_hash::FxHashMap;
use smithay::backend::renderer::element::memory::MemoryRenderBuffer;
use std::time::Instant;

pub(in crate::compositor) use crate::notifications::appearance::{
    COLS as PULSE_WIDTH, ROWS as PULSE_HEIGHT,
};
const MIN_SPRITE_COLS: u16 = 22;

pub(in crate::compositor) struct Toasts {
    renderer: RatatuiSmithay,
    font_size: u16,
    pulse: FxHashMap<Kind, Vec<MemoryRenderBuffer>>,
    pub groups: Vec<Group>,
}

pub(in crate::compositor) struct Group {
    pub pane: Option<PaneId>,
    pub start: Instant,
    kind: Option<Kind>,
    pub pulse_frame: usize,
    pub pixels: MemoryRenderBuffer,
    pub size: (i32, i32),
    ink: Vec<std::ops::Range<i32>>,
    // Each end is exclusive and includes any wrapped lines of the message.
    targets: Vec<(i32, u64)>,
}

impl Group {
    pub fn hit(&self, x: i32, y: i32) -> Option<u64> {
        let row_height = self.size.1 / self.ink.len() as i32;
        if !self.ink.get((y / row_height) as usize)?.contains(&x) {
            return None;
        }
        self.targets
            .iter()
            .find(|(end, _)| y < *end)
            .map(|&(_, id)| id)
    }
}

impl TerminalRenderer {
    pub(in crate::compositor) fn draw_toasts(
        &mut self,
        inbox: &Inbox,
        output: (i32, i32),
    ) -> anyhow::Result<()> {
        if inbox.banners().next().is_none() {
            if let Some(toasts) = &mut self.toasts {
                toasts.groups.clear();
            }
            return Ok(());
        }
        let font_size = inbox.settings.font_size;
        if self
            .toasts
            .as_ref()
            .is_none_or(|t| t.font_size != font_size)
        {
            let mut renderer = RatatuiSmithay::new(
                1,
                1,
                f32::from(font_size),
                &self.font_family,
                self.palette.foreground_rgb(),
                self.palette.background_rgb(),
            )?;
            renderer.set_background_alpha(0);
            self.toasts = Some(Toasts {
                renderer,
                font_size,
                pulse: FxHashMap::default(),
                groups: vec![],
            });
        }
        let bar_height = self.tab_cell_height() as i32;
        let toasts = self.toasts.as_mut().unwrap();
        let (w, h) = toasts.renderer.cell_pixel_size();
        let inset = i32::from(inbox.settings.margin) * 2;
        let width = output.0 - inset;
        let max_rows = (output.1 - inset - bar_height).max(0) as usize / h;
        let cols = (width.max(0) as usize / w).min(usize::from(inbox.settings.width)) as u16;
        let mut cached = std::mem::take(&mut toasts.groups);
        if cols < 8 || max_rows < 3 {
            return Ok(());
        }
        for messages in grouped(inbox) {
            let (first, start) = messages[0];
            if let Some(i) = cached.iter().position(|g| {
                g.size.0 == i32::from(cols) * w as i32
                    && g.targets
                        .iter()
                        .map(|t| t.1)
                        .eq(messages.iter().map(|(m, _)| m.revision))
            }) {
                toasts.groups.push(cached.swap_remove(i));
                continue;
            }
            let Banner {
                buffer,
                targets,
                kind,
            } = lines(&messages, cols, max_rows, &self.ui);
            if let Some(kind) = kind {
                toasts.cache_sprite(kind)?;
            }
            let size = (
                i32::from(cols) * w as i32,
                i32::from(buffer.area.height) * h as i32,
            );
            let mut pixels = raster(&mut toasts.renderer, &buffer)?;
            shade(&mut pixels, size, (w, h), self.palette.background_rgb());
            toasts.groups.push(Group {
                pane: first
                    .pane
                    .as_deref()
                    .and_then(|s| s.strip_prefix("pane-"))
                    .and_then(|s| s.parse().ok())
                    .and_then(PaneId::from_external),
                start,
                kind,
                pulse_frame: 0,
                pixels,
                size,
                ink: ink_ranges(&buffer, w as i32),
                targets: targets
                    .into_iter()
                    .map(|(row, id)| (i32::from(row) * h as i32, id))
                    .collect(),
            });
        }
        Ok(())
    }
}

impl Toasts {
    pub fn cell_size(&self) -> (i32, i32) {
        let (w, h) = self.renderer.cell_pixel_size();
        (w as i32, h as i32)
    }

    fn cache_sprite(&mut self, kind: Kind) -> anyhow::Result<()> {
        if let std::collections::hash_map::Entry::Vacant(slot) = self.pulse.entry(kind) {
            let mut frames = Vec::with_capacity(FRAMES);
            let mut buf = RatatuiBuffer::empty(Rect::new(0, 0, PULSE_WIDTH, PULSE_HEIGHT));
            for frame in &kind.sprite().frames {
                for (row, line) in buf.area.rows().zip(frame) {
                    Line::from(line.as_str())
                        .fg(kind.color())
                        .render(row, &mut buf);
                }
                frames.push(raster(&mut self.renderer, &buf)?);
            }
            slot.insert(frames);
        }
        Ok(())
    }

    pub fn pulse(&self, group: &Group) -> Option<&MemoryRenderBuffer> {
        Some(&self.pulse[&group.kind?][group.pulse_frame])
    }
}

// Give the sprite three times the text fade to complete a loop.
// A second sweep halfway through a long banner leaves the text untouched.
pub(in crate::compositor) fn pulse_frame(
    age: std::time::Duration,
    lifetime: std::time::Duration,
    animations: crate::config::Animations,
) -> usize {
    use std::time::Duration;
    let enter = (animations.bar_in * 3).min(lifetime / 2);
    let exit = (animations.bar_out * 3).min(lifetime / 2);
    let remaining = lifetime.saturating_sub(age);
    let progress = if age < enter {
        age.div_duration_f32(enter)
    } else if remaining < exit {
        remaining.div_duration_f32(exit)
    } else if !enter.is_zero()
        && lifetime >= Duration::from_secs(3)
        && enter.max(exit) <= lifetime / 3
    {
        let start = (lifetime - enter) / 2;
        age.saturating_sub(start).div_duration_f32(enter).min(1.0)
    } else {
        1.0
    };
    (progress * (FRAMES - 1) as f32).round() as usize
}

type Message<'a> = (&'a Notification, Instant);

fn grouped(inbox: &Inbox) -> Vec<Vec<Message<'_>>> {
    let mut groups: Vec<Vec<Message<'_>>> = vec![];
    for pair in inbox.banners() {
        let msg = pair.0;
        if let Some(group) = groups.iter_mut().find(|g| {
            let source = g[0].0;
            source.app == msg.app && source.pane == msg.pane && source.window == msg.window
        }) {
            group.push(pair);
        } else {
            groups.push(vec![pair]);
        }
    }
    groups
}

struct Banner {
    buffer: RatatuiBuffer,
    targets: Vec<(u16, u64)>,
    kind: Option<Kind>,
}

fn lines(messages: &[Message<'_>], cols: u16, max_rows: usize, ui: &UiPalette) -> Banner {
    let indent = if cols >= MIN_SPRITE_COLS {
        PULSE_WIDTH + 2
    } else {
        1
    };
    let width = cols - indent - 1;
    let mut buf = RatatuiBuffer::empty(Rect::new(0, 0, cols, 2 + messages.len() as u16 * 4));
    let mut targets = Vec::new();
    let mut y = 1;
    let mut previous = None;
    for &(msg, _) in messages {
        let mut summary = !msg.summary.is_empty();
        if previous.is_none() {
            let app = Span::styled(&msg.app, Style::default().bold());
            let mut header = Line::from(app);
            if summary
                && header.width() + 2 + Line::from(msg.summary.as_str()).width()
                    <= usize::from(width)
            {
                header.push_span(Span::raw("  "));
                header.push_span(msg.summary.as_str().fg(ui.text).bold());
                summary = false;
            }
            header.render(Rect::new(indent, y, width, 1), &mut buf);
            y += 1;
        } else if previous == Some(msg.summary.as_str()) && !msg.body.is_empty() {
            summary = false;
        }
        if summary || (previous.is_some() && msg.body.is_empty()) {
            let text = if summary { &msg.summary } else { &msg.app };
            Line::from(text.as_str())
                .bold()
                .fg(if msg.kind >= Kind::Warning {
                    msg.kind.color()
                } else {
                    ui.text
                })
                .render(Rect::new(indent, y, width, 1), &mut buf);
            y += 1;
        }
        if !msg.body.is_empty() {
            let body = Paragraph::new(msg.body.as_str())
                .fg(ui.text)
                .wrap(Wrap { trim: true });
            let n = body.line_count(width).clamp(1, 2) as u16;
            body.render(Rect::new(indent, y, width, n), &mut buf);
            y += n;
        }
        targets.push((y, msg.revision));
        previous = Some(msg.summary.as_str());
    }
    // Keep complete messages where possible. A burst in a small viewport
    // must not make the entire group disappear.
    while targets.len() > 1 && usize::from(y) + 1 > max_rows {
        targets.pop();
        y = targets.last().unwrap().0;
    }
    let rows = (usize::from(y) + 1).min(max_rows) as u16;
    buf.resize(Rect::new(0, 0, cols, rows));
    // The bottom fade must not contain text from the first clipped message.
    for cell in &mut buf.content[usize::from(rows - 1) * usize::from(cols)..] {
        cell.reset();
    }
    let app_width = Line::from(messages[0].0.app.as_str())
        .width()
        .min(usize::from(width));
    let kind = messages[..targets.len()]
        .iter()
        .map(|(msg, _)| msg.kind)
        .max()
        .unwrap_or_default();
    buf.set_style(
        Rect::new(indent, 1, app_width as u16, 1),
        Style::default().fg(kind.color()),
    );
    targets.last_mut().unwrap().0 = rows;
    Banner {
        buffer: buf,
        targets,
        kind: (cols >= MIN_SPRITE_COLS).then_some(kind),
    }
}

// Do not consume pointer events in the transparent margins. Include the
// Braille marker on the first row and space for wide glyphs at the end.
fn ink_ranges(buf: &RatatuiBuffer, cell_width: i32) -> Vec<std::ops::Range<i32>> {
    buf.content
        .chunks_exact(usize::from(buf.area.width))
        .enumerate()
        .map(|(y, row)| {
            let mut ink = row
                .iter()
                .enumerate()
                .filter(|(_, c)| c.symbol() != " ")
                .map(|(i, _)| i as i32);
            let Some(first) = ink.next() else { return 0..0 };
            let left = if y == 1 { 1 } else { first };
            let right = ink.next_back().unwrap_or(first) + 2;
            left * cell_width..right * cell_width
        })
        .collect()
}

fn raster(
    renderer: &mut RatatuiSmithay,
    buf: &RatatuiBuffer,
) -> anyhow::Result<MemoryRenderBuffer> {
    let (w, h) = renderer.cell_pixel_size();
    renderer.resize(
        i32::from(buf.area.width) * w as i32,
        i32::from(buf.area.height) * h as i32,
    );
    renderer.draw(buf, &(0..buf.area.height).collect::<Vec<_>>(), None)?;
    Ok(renderer.snapshot())
}

// Composite a feathered backdrop *under* premultiplied glyphs. The edges
// disappear into the desktop without reducing the opacity of the letters.
fn shade(
    pixels: &mut MemoryRenderBuffer,
    size: (i32, i32),
    cell: (usize, usize),
    background: [u8; 3],
) {
    let (width, height) = (size.0 as usize, size.1 as usize);
    let fade = |n: usize, extent: usize| {
        let t = (n as f32 / extent as f32).min(1.0);
        (255.0 * t * t * (3.0 - 2.0 * t)) as u32
    };
    // The three-row sprite uses the top margin, so fade closer to the
    // edge there to keep the fine dots visible over busy terminal output.
    let sprite_end = if width >= usize::from(MIN_SPRITE_COLS) * cell.0 {
        (usize::from(PULSE_WIDTH) + 1) * cell.0
    } else {
        0
    };
    let horizontal: Vec<_> = (0..width)
        .map(|x| fade(x, cell.0) * fade(width - 1 - x, cell.0 * 2) / 255)
        .collect();
    let _ = pixels.render().draw(|bytes| {
        for (y, row) in bytes.chunks_exact_mut(4 * width).enumerate() {
            let edge = y.min(height - 1 - y);
            let a = fade(edge, cell.1) * 242 / 255;
            let sprite = fade(edge, (cell.1 / 3).max(1)) * 242 / 255;
            for (x, p) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let opacity = if x < sprite_end { sprite } else { a };
                let under = opacity * horizontal[x] * (255 - u32::from(p[3])) / (255 * 255);
                for (channel, bg) in p[..3].iter_mut().zip(background) {
                    *channel = channel.saturating_add((u32::from(bg) * under / 255) as u8);
                }
                p[3] += under as u8;
            }
        }
        Ok::<_, std::convert::Infallible>(vec![smithay::utils::Rectangle::from_size(size.into())])
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::Config, notifications::Incoming};

    #[test]
    fn pulse_sweeps_in_repeats_and_reverses_without_motion_when_disabled() {
        use std::time::Duration;
        let config = Config::builtin().unwrap();
        let animations = config.compositor.animations;
        let lifetime = Duration::from_secs(5);
        let frame = |ms| pulse_frame(Duration::from_millis(ms), lifetime, animations);
        let pulse = &Kind::Message.sprite().frames;
        assert_eq!(frame(270), frame(2500));
        assert_eq!(frame(270), frame(4700));
        assert_ne!(pulse[frame(270)], pulse[frame(3500)]);
        assert_eq!(pulse[frame(1000)], pulse[frame(3500)]);
        assert_eq!(
            pulse_frame(lifetime / 2, lifetime, Default::default()),
            FRAMES - 1
        );
    }

    #[test]
    fn only_visible_messages_affect_the_sprite() {
        let now = Instant::now();
        let latest = Notification {
            app: "Build".into(),
            body: "Done".into(),
            kind: Kind::Success,
            ..Default::default()
        };
        let older = Notification {
            kind: Kind::Alert,
            ..latest.clone()
        };
        let messages = [(&latest, now), (&older, now)];
        let ui = UiPalette::new(&Config::builtin().unwrap().theme).unwrap();
        let full = lines(&messages, 46, 10, &ui);
        assert_eq!(full.kind, Some(Kind::Alert));
        assert_eq!(full.buffer[(PULSE_WIDTH + 2, 1)].fg, Kind::Alert.color());
        assert_eq!(lines(&messages, 46, 4, &ui).kind, Some(Kind::Success));
        assert_eq!(lines(&messages, 16, 10, &ui).kind, None);
    }

    #[test]
    fn groups_only_the_same_source_and_preserves_individual_targets() {
        let mut inbox = Inbox::default();
        for pane in ["pane-1", "pane-2", "pane-1"] {
            let content = Notification {
                app: "Chat".into(),
                pane: Some(pane.into()),
                summary: "Ada".into(),
                body: "Hello".into(),
                ..Default::default()
            };
            inbox.notify(
                Incoming {
                    content,
                    ..Default::default()
                },
                Instant::now(),
            );
        }
        let groups = grouped(&inbox);
        assert_eq!(groups.len(), 2);
        let ui = UiPalette::new(&Config::builtin().unwrap().theme).unwrap();
        let Banner {
            buffer: buf,
            targets,
            ..
        } = lines(&groups[0], 46, 10, &ui);
        assert_eq!(targets, [(3, 3), (5, 1)]);
        assert_eq!(buf.area.height, 5);
        let Banner {
            buffer: buf,
            targets,
            ..
        } = lines(&groups[0], 46, 4, &ui);
        assert_eq!(targets, [(4, 3)]);
        assert_eq!(buf.area.height, 4);
        let ink = ink_ranges(&buf, 10);
        assert!(ink[0].is_empty() && ink[3].is_empty());
        assert!(ink[1].contains(&15));
        assert!(ink[2].contains(&95));
        assert!(!ink[2].contains(&420));
    }
}
