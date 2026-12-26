//! Saved workflow outlines sit behind the live panes and their connectors.
use super::{RatatuiBuffer, Space, Style, UiPalette, draw_space_frame};
use ratatui::symbols::border;

pub(super) fn draw(
    cells: &mut RatatuiBuffer,
    space: &Space,
    mux: &crate::multiplexer::Multiplexer,
    ui: &UiPalette,
) {
    if space.transition.is_some() {
        return;
    }
    let dashed = border::Set {
        horizontal_top: "╌",
        horizontal_bottom: "╌",
        vertical_left: "╎",
        vertical_right: "╎",
        ..border::PLAIN
    };
    let gold = ratatui::style::Color::Rgb(255, 201, 60);
    let saved = space.frames.iter().filter_map(|frame| {
        Some((
            space.snapshot_bounds(frame.panes.iter().copied())?,
            Some(frame),
        ))
    });
    let pending = space.naming_bounds().map(|bounds| (bounds, None));
    for (bounds, frame) in saved.chain(pending) {
        let style = Style::new().fg(if frame.is_some() { ui.muted } else { gold });
        let (left, top, right, bottom) = (bounds.left, bounds.top, bounds.right, bounds.bottom);
        if left >= i64::from(cells.area.width)
            || top >= i64::from(cells.area.height)
            || right < 0
            || bottom < 0
        {
            continue;
        }
        draw_space_frame(cells, left, top, right, bottom, dashed, style);
        // Pane frames reserve their top edge for a title strip. Snapshots get
        // a dashed line with the saved name inset into it instead.
        if (0..i64::from(cells.area.height)).contains(&top) {
            let start = (left + 1).max(0);
            let end = right.min(i64::from(cells.area.width));
            for x in start..end {
                cells[(x as u16, top as u16)]
                    .set_symbol(dashed.horizontal_top)
                    .set_style(style);
            }
            let Some(frame) = frame else { continue };
            let x = start + 1;
            if end - x >= 4 && (left >= 0 || end - x >= frame.name.as_str().len() as i64 + 5) {
                cells.set_stringn(
                    x as u16,
                    top as u16,
                    format!(" ✦ {} ", frame.name),
                    (end - x - 1) as usize,
                    Style::new().fg(gold),
                );
                if let Some(report) = frame
                    .panes
                    .iter()
                    .filter_map(|&id| mux.pane(id)?.statuses().indicator())
                    .max_by_key(|r| r.priority())
                {
                    let (symbol, color) = super::program_marker(report.state);
                    cells[((x + 1) as u16, top as u16)]
                        .set_symbol(symbol)
                        .set_fg(color);
                }
            }
        }
    }
}
