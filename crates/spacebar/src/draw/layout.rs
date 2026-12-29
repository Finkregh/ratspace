use super::{Action, Item, Model, Run, Settings, Tone, runs, span};
use unicode_width::UnicodeWidthStr;

fn width(items: &[Item], gap: u16) -> usize {
    items
        .iter()
        .map(|item| {
            item.text.width().min(item.limit.into()) + if item.tiles.is_empty() { 0 } else { 3 }
        })
        .sum::<usize>()
        + items.len().saturating_sub(1) * usize::from(gap)
}

fn fit(mut items: Vec<Item>, room: u16, gap: u16) -> Vec<Run> {
    // Drop single-pane miniatures first, then scroll to the selected tab.
    for limit in [1, usize::MAX] {
        if width(&items, gap) <= room.into() {
            break;
        }
        for item in &mut items {
            if item.tiles.len() <= limit {
                item.tiles.clear();
            }
        }
    }
    let focus = items
        .iter()
        .position(|i| i.selected)
        .or_else(|| items.iter().position(|i| i.urgent));
    let mut start = 0;
    if let Some(i) = focus {
        let mut required = width(&items[..=i], gap);
        while required > room.into() && start < i {
            required -= width(&items[start..=start], gap) + usize::from(gap);
            start += 1;
        }
    }
    runs(&items[start..], room, gap)
}

fn right_edge(
    settings: &Settings,
    model: &Model,
    mut items: Vec<Item>,
    room: u16,
    gap: u16,
) -> Vec<Run> {
    while items.len() > 1 && width(&items, gap) > room.into() {
        // Keep the address visible in preference to disk space.
        let disk = model.modules.get("disk").and_then(|v| v.first());
        let index = items.iter().position(|i| Some(i) == disk).unwrap_or(0);
        items.remove(index);
    }
    if width(&items, gap) > room.into()
        && matches!(
            settings.clock.format.as_str(),
            crate::config::DEFAULT_CLOCK | "%a %d %b  %H:%M"
        )
        && let [clock] = items.as_mut_slice()
        && model.modules.get("clock").and_then(|v| v.first()) == Some(clock)
        && let Some((_, time)) = clock.text.rsplit_once(' ')
    {
        clock.text = if room < 8 {
            time.get(..5).unwrap_or(time)
        } else {
            time
        }
        .to_owned();
    }
    runs(&items, room, gap)
}

fn offset(group: &mut [Run], x: u16) {
    for run in group {
        run.start += x;
        run.end += x;
    }
}

pub(super) fn layout(cols: u16, gap: u16, settings: &Settings, model: &Model) -> Vec<Run> {
    let edge = u16::from(cols >= 8);
    let inner = cols - 2 * edge;
    let mut left = model.items(&settings.left);
    let center = model.items(&settings.center);
    let right = model.items(&settings.right);
    if model.panel.leader {
        let mut details = model.items(&settings.details);
        details.retain(|i| {
            !left.contains(i)
                && !center.contains(i)
                && !right.contains(i)
                && model
                    .panel
                    .notice
                    .as_ref()
                    .is_none_or(|n| !n.eq_ignore_ascii_case(&i.text))
        });
        left.extend(details);
    }

    // Center tabs independently of changing telemetry, task labels and modes.
    let budget = if left.is_empty() && right.is_empty() {
        inner
    } else {
        (inner / 2).max(1).min(inner)
    };
    let mut middle = fit(center, budget, gap);
    let mut x = (cols - span(&middle)) / 2;
    let mut room = if middle.is_empty() {
        if left.is_empty() {
            inner
        } else {
            inner.saturating_sub((inner / 2).clamp(2, 44))
        }
    } else {
        (cols - edge - x - span(&middle)).saturating_sub(gap)
    };
    // On a very narrow panel let a short clock borrow a few columns.
    if !middle.is_empty() && room < 5 && !right.is_empty() && inner >= span(&middle) + gap + 5 {
        x -= 5 - room;
        room = 5;
    }
    let mut end = right_edge(settings, model, right, room, gap);
    let right_x = cols - edge - span(&end);
    offset(&mut end, right_x);
    let free_end = right_x.saturating_sub(if end.is_empty() { 0 } else { gap });
    offset(&mut middle, x);
    let mut left_end = if middle.is_empty() {
        free_end
    } else {
        x.saturating_sub(gap)
    };
    if let Some(label) = &model.panel.notice {
        let notice = Item::new(format!("✦ {label}"), Tone::Notice);
        let len = notice.text.width() as u16;
        let after = span(&middle) + gap;
        if !middle.is_empty() && free_end.saturating_sub(after) >= len {
            middle.push(Run {
                item: notice,
                start: after,
                end: after + len,
            });
        } else if left_end >= edge + len && !left.iter().any(|i| i.selected) {
            middle.insert(
                0,
                Run {
                    item: notice,
                    start: left_end - len,
                    end: left_end,
                },
            );
            left_end = left_end.saturating_sub(len + gap);
        } else {
            let at = left
                .iter()
                .rposition(|i| matches!(i.action, Action::Api("tab.focus", _)))
                .map_or(0, |i| i + 1);
            left.insert(at, notice);
        }
    }
    let mut result = fit(left, left_end.saturating_sub(edge), gap);
    offset(&mut result, edge);
    result.extend(middle);
    result.extend(end);
    result
}
