//! Interactive, unlocked Ratatui preview. Never connects to the compositor or PAM.
use super::{Animation, Frame, GOLD, LOGO, NIGHT, Scene, Shader, Show};
use crate::FRAME_INTERVAL;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect, style::Color, text::Line, widgets::Widget};
use std::{io, time::Instant};

fn rgb(pixel: u32) -> Color {
    let [_, r, g, b] = pixel.to_be_bytes();
    Color::Rgb(r, g, b)
}

fn paint(scene: &Scene, frame: Frame, buf: &mut Buffer) {
    let area = buf.area;
    if area.is_empty() {
        return;
    }
    let rows = area.height.saturating_sub(1);
    for y in 0..rows {
        for x in 0..area.width {
            let sample = |half| {
                let col = usize::from(x) * scene.w as usize / usize::from(area.width);
                let row = (usize::from(y) * 2 + half) * scene.h as usize / (usize::from(rows) * 2);
                rgb(scene.pixels[row * scene.w as usize + col])
            };
            buf[(area.x + x, area.y + y)]
                .set_char('▀')
                .set_fg(sample(0))
                .set_bg(sample(1));
        }
    }

    let logo = if area.width >= 44 && rows >= 6 {
        &LOGO[..]
    } else {
        &["ratspace"][..]
    };
    let left = area.x
        + area
            .width
            .saturating_sub(if logo.len() == 1 { 8 } else { 44 })
            / 2;
    let top = area.y + rows.saturating_sub(logo.len() as u16) / 2;
    for (row, line) in logo.iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c != ' ' && col < usize::from(area.width) && row < usize::from(rows) {
                let tint = scene.ink(col * 8 + 4, row * 8 + 4).unwrap_or(GOLD);
                buf[(left + col as u16, top + row as u16)]
                    .set_char(c)
                    .set_fg(rgb(tint))
                    .set_bg(rgb(NIGHT));
            }
        }
    }
    let status = if scene.worker.is_none() {
        format!("{:?} (CPU)", frame.scene.software())
    } else {
        format!("{:?} + {:?}", frame.scene, frame.ink)
    };
    Line::from(format!(
        "Preview  {status}   b scene   s shader   Space both   q quit"
    ))
    .centered()
    .render(Rect::new(area.x, area.bottom() - 1, area.width, 1), buf);
}

pub fn preview(animation: Animation, shader: Shader) -> io::Result<()> {
    ratatui::run(|terminal| {
        let size = terminal.size()?;
        let mut scene = Scene::new(i32::from(size.width), i32::from(size.height) * 2);
        let mut show = Show::new(animation, shader);
        let start = Instant::now();
        loop {
            let tick = Instant::now();
            let frame = show.frame(start.elapsed().as_secs_f32());
            scene.update(frame);
            scene.background(frame);
            terminal.draw(|f| paint(&scene, frame, f.buffer_mut()))?;
            if !event::poll(FRAME_INTERVAL.saturating_sub(tick.elapsed()))? {
                continue;
            }
            let key = match event::read()? {
                Event::Resize(w, h) => {
                    scene.resize(i32::from(w), i32::from(h) * 2);
                    continue;
                }
                Event::Key(key) => key,
                _ => continue,
            };
            if key.kind == KeyEventKind::Release {
                continue;
            }
            // Random is zero and excluded from ALL, so each discriminant indexes its successor.
            let scene = Animation::ALL[frame.scene as usize % Animation::ALL.len()];
            let ink = Shader::ALL[frame.ink as usize % Shader::ALL.len()];
            show = match key.code {
                KeyCode::Esc | KeyCode::Char('q') => return Ok(()),
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok(());
                }
                KeyCode::Char('b') | KeyCode::Right => Show::new(scene, frame.ink),
                KeyCode::Char('s') => Show::new(frame.scene, ink),
                KeyCode::Char(' ') => Show::new(scene, ink),
                _ => continue,
            };
        }
    })
}

#[test]
fn preview_fits_small_terminals() {
    let scene = Scene::software(1280, 720);
    let frame = Show::new(Animation::Stars, Shader::Chrome).frame(2.);
    for (w, h) in [(0, 0), (1, 1), (3, 2), (44, 7), (80, 24)] {
        let mut buf = Buffer::empty(Rect::new(0, 0, w, h));
        paint(&scene, frame, &mut buf);
        if w == 80 {
            assert!(buf.content.iter().any(|cell| cell.symbol() == "/"));
        }
    }
}
