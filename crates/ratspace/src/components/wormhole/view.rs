//! Project a twisted wire mesh through a narrow throat. Depth determines
//! brightness, and a wave of gold crosses the rings during a transfer.
use super::{FRAMES, Wormhole};
use crate::components::monitor::{BLUE, GREEN, MUTED, PANEL, TEXT};
use ratspace_component::prelude::*;
use std::f32::consts::TAU;

const GOLD: Color = Color::Rgb(255, 207, 97);
const VIOLET: Color = Color::Rgb(175, 151, 239);
const NIGHT: Color = Color::Rgb(60, 79, 111);

pub(super) fn render(w: &Wormhole, buf: &mut Buffer) {
    let area = buf.area;
    buf.set_style(area, Style::default().bg(PANEL).fg(TEXT));
    let compact = area.height < 8;
    let [source, target, art, preview, status, hints] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(u16::from(!compact)),
        Constraint::Fill(1),
        Constraint::Length(if area.height >= 14 { 3 } else { 1 }),
        Constraint::Length(1),
        Constraint::Length(u16::from(!compact)),
    ])
    .areas(area);
    let from = w.route.from.as_ref();
    let to = w.route.to.as_ref();
    let producer = from.map_or("Source", |s| {
        w.title(&s.pane).split(" • ").next().unwrap_or_default()
    });
    let destination = to.map_or("Target", |t| w.title(&t.pane));
    if compact {
        let n = usize::from(area.width.saturating_sub(3) / 2);
        Line::from(vec![
            producer.chars().take(n).collect::<String>().fg(BLUE),
            " > ".fg(MUTED),
            destination.fg(VIOLET),
        ])
        .render(source, buf);
    } else {
        let label = from.map_or_else(
            || "Connect a source".into(),
            |s| {
                let lines = w.items.get(w.index).map_or(0, |item| item.lines().count());
                if lines > usize::from(preview.height) {
                    format!("{} · {lines} lines · {producer}", s.port)
                } else {
                    format!("{} · {producer}", s.port)
                }
            },
        );
        Line::from(vec![" From  ".fg(MUTED), label.fg(BLUE).bold()]).render(source, buf);
        let label = to.map_or_else(
            || "Connect a terminal or app".into(),
            |t| {
                format!(
                    "{} · {}",
                    if t.app.is_none() {
                        "terminal"
                    } else if w.auto_paste {
                        "auto-paste"
                    } else {
                        "app"
                    },
                    destination
                )
            },
        );
        Line::from(vec![" To    ".fg(MUTED), label.fg(VIOLET).bold()]).render(target, buf);
    }
    tunnel(buf, art, w.flight);
    let value = w.items.get(w.index).map(String::as_str);
    let content = match value {
        Some(text) if from.is_some_and(|s| s.file()) => {
            let prefix = if w.items.len() > 1 {
                format!("{}/{}  ", w.index + 1, w.items.len())
            } else {
                String::new()
            };
            let width = (preview.width.saturating_sub(2) as usize).saturating_sub(prefix.len());
            let text = if text.chars().count() > width {
                text.rsplit('/').next().unwrap_or(text)
            } else {
                text
            };
            let skip = text.chars().count().saturating_sub(width);
            if skip > 0 {
                format!("{prefix}…{}", text.chars().skip(skip).collect::<String>())
            } else {
                format!("{prefix}{text}")
            }
        }
        Some(text) => text
            .lines()
            .rev()
            .take(preview.height.into())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n"),
        None if from.is_none() => "Link Explorer, Watcher or a terminal".into(),
        None => "Waiting for input".into(),
    };
    Paragraph::new(content)
        .centered()
        .fg(if value.is_some() { TEXT } else { MUTED })
        .render(preview, buf);
    let app = to.is_some_and(|t| t.app.is_some());
    let screen = from.is_some_and(|s| s.port == "screen");
    let note = if !w.note.is_empty() {
        &w.note
    } else if app && w.auto_paste {
        if w.auto {
            "Auto-paste when focused"
        } else {
            "Enter focuses and pastes"
        }
    } else if compact && !w.auto {
        "↵ send  a auto"
    } else if screen && w.auto {
        "On program completion"
    } else if screen {
        "r refresh selection or screen"
    } else if w.auto {
        "On the next update"
    } else if app {
        "Send, then Ctrl+V in the app"
    } else if to.is_some() {
        "Paste without submitting"
    } else {
        ""
    };
    let feedback = Line::from(vec![
        if w.auto {
            "Auto · ".fg(GREEN).bold()
        } else {
            "".into()
        },
        note.fg(if w.flight.is_some() { GOLD } else { MUTED }),
    ]);
    if feedback.width() <= usize::from(status.width) {
        feedback.centered()
    } else {
        feedback
    }
    .render(status, buf);
    Line::from(if app && area.width >= 59 {
        "s source   Tab target   ↵ send   a auto-send   p auto-paste"
    } else if app && area.width >= 36 {
        "s from Tab to ↵ send a auto p paste"
    } else if app {
        "↵ send  a auto  p paste"
    } else if area.width < 31 {
        "↵ send  a auto"
    } else if area.width < 45 {
        "s from  Tab to  ↵ send  a auto"
    } else {
        "s source   Tab target   ↵ send   a auto-send"
    })
    .centered()
    .fg(BLUE)
    .render(hints, buf);
}

fn tunnel(buf: &mut Buffer, area: Rect, frame: Option<u8>) {
    if area.is_empty() {
        return;
    }
    let cx = (f32::from(area.width) - 1.) / 2.;
    let cy = (f32::from(area.height) - 1.) / 2.;
    let h = cy.min(9.);
    let w = cx.min(12. + h * 4.);
    let time = f32::from(frame.unwrap_or(0)) / f32::from(FRAMES);
    let wave = time * 2.5 - 1.25;
    let mut dot = |x: f32, y: f32, symbol: char, color| {
        let x = (cx + x).round() as u16;
        let y = (cy + y).round() as u16;
        if x < area.width && y < area.height {
            buf[(area.x + x, area.y + y)].set_char(symbol).set_fg(color);
        }
    };
    for i in 0..(area.width.min(90) / 4) {
        let i = f32::from(i);
        dot((i * 59.).sin() * w, (i * 17.).cos() * h, '.', NIGHT);
    }
    // Two flared mouths with ribs that twist as the packet approaches.
    let count = (w / 3.2).round().max(2.) as i32;
    for side in [-1., 1.] {
        let base = if side < 0. { BLUE } else { VIOLET };
        for i in 0..=count {
            let u = i as f32 / count as f32;
            let r = 0.10 + 0.90 * u * u;
            let bright = frame.is_some() && (side * u - wave).abs() < 0.21;
            let n = (r * h * 8.).ceil().max(10.) as i32;
            for j in 0..n {
                let angle = TAU * j as f32 / n as f32;
                let (y, z) = angle.sin_cos();
                let x = side * (0.78 * w * u + 0.19 * w * r * z);
                let highlight = (angle * 2. + 6. * u - time * TAU * side).cos() > 0.86;
                let color = if bright {
                    GOLD
                } else if highlight {
                    TEXT
                } else if z < -0.15 {
                    NIGHT
                } else {
                    base
                };
                let glyph = if bright && highlight {
                    '*'
                } else if z < -0.15 {
                    '.'
                } else if y.abs() > 0.86 {
                    '-'
                } else if z > 0.85 {
                    ':'
                } else if y * side > 0. {
                    '/'
                } else {
                    '\\'
                };
                dot(x, h * r * y, glyph, color);
            }
        }
        // The silhouette stays fixed so the tunnel reads even at low resolution.
        for x in 0..=(0.78 * w) as i32 {
            let u = x as f32 / (0.78 * w).max(1.);
            let radius = h * (0.10 + 0.90 * u * u);
            let color = if frame.is_some() && (side * u - wave).abs() < 0.20 {
                GOLD
            } else {
                base
            };
            for y in [-1., 1.] {
                dot(
                    side * x as f32,
                    radius * y,
                    if u < 0.25 {
                        '='
                    } else if u < 0.64 {
                        '-'
                    } else if y * side > 0. {
                        '\\'
                    } else {
                        '/'
                    },
                    color,
                );
            }
        }
    }
    if frame.is_some() {
        for step in (0..5).rev() {
            let u = wave - step as f32 * 0.055;
            if u.abs() <= 1. {
                dot(
                    u * w * 0.91,
                    h * u * u * 0.56 * (u * 7.).sin(),
                    ['@', '*', '+', '.', '.'][step],
                    GOLD,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tunnel_animates_only_during_a_transfer_and_fits_tiny_panes() {
        for (width, height) in [(0, 0), (1, 1), (8, 2), (38, 6), (72, 15)] {
            let area = Rect::new(1, 2, width, height);
            let mut idle = Buffer::empty(area);
            tunnel(&mut idle, area, None);
            assert!(!idle.content.iter().any(|c| c.fg == GOLD));
            let mut moving = Buffer::empty(area);
            tunnel(&mut moving, area, Some(FRAMES / 2));
            if width > 0 {
                assert!(moving.content.iter().any(|c| c.fg == GOLD));
            }
        }
    }
}
