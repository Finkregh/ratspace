use super::{Editor, Focus, TABS, THEMES, Target, sections, themes};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, BorderType, Paragraph, Widget, Wrap},
};
use toml_edit::{Item, Value};
use unicode_width::UnicodeWidthStr;

pub(super) const NIGHT: Color = Color::Rgb(13, 20, 34);
pub(super) const PANEL: Color = Color::Rgb(24, 35, 54);
pub(super) const ACTIVE: Color = Color::Rgb(40, 57, 81);
pub(super) const GOLD: Color = Color::Rgb(246, 196, 83);
pub(super) const INK: Color = Color::Rgb(219, 230, 245);
pub(super) const DIM: Color = Color::Rgb(145, 165, 191);
pub(super) const SKY: Color = Color::Rgb(134, 191, 255);

pub(super) fn line(buf: &mut Buffer, r: Rect, text: &str, style: Style) {
    if !r.is_empty() {
        buf.set_stringn(r.x, r.y, text, r.width as usize, style);
    }
}

pub(super) fn row(r: Rect, i: u16) -> Rect {
    Rect::new(r.x, r.y + i, r.width, u16::from(i < r.height))
}

fn window(selected: usize, count: usize, height: usize) -> usize {
    selected
        .saturating_sub(height / 2)
        .min(count.saturating_sub(height))
}

fn short(value: &Value) -> String {
    if let Some(t) = value.as_inline_table()
        && let Some(key) = t.get("key").and_then(Value::as_str)
    {
        let mods = t
            .get("with")
            .and_then(Value::as_str)
            .map_or_else(String::new, |m| format!("{}+", m.replace('|', "+")));
        let action = t
            .get("action")
            .and_then(Value::as_str)
            .or_else(|| t.get("command")?.as_array()?.get(0)?.as_str())
            .unwrap_or_default();
        let component = t
            .get("component")
            .and_then(Value::as_str)
            .unwrap_or_default();
        format!("{:<21}  {action} {component}", format!("{mods}{key}"))
    } else if let Some(text) = value.as_str() {
        text.to_owned()
    } else if let Some(flag) = value.as_bool() {
        if flag { "on" } else { "off" }.into()
    } else if let Some(array) = value.as_array() {
        if array.iter().all(Value::is_str) && !array.is_empty() {
            array
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" · ")
        } else {
            format!("{} entries", array.len())
        }
    } else {
        value.to_string().trim().to_owned()
    }
}

impl Editor {
    pub(super) fn draw(&mut self, buf: &mut Buffer) {
        self.hits.clear();
        let area = buf.area;
        let (w, h) = (area.width, area.height);
        buf.set_style(area, Style::new().bg(NIGHT).fg(INK));
        if w < 48 || h < 12 {
            line(
                buf,
                area,
                "Enlarge to 48 × 12 to configure Ratspace",
                Style::new().fg(GOLD),
            );
            return;
        }
        let plain = Style::new().fg(INK);
        line(
            buf,
            Rect::new(1, 0, 20, 1),
            "✦ ratspace",
            plain.fg(GOLD).bold(),
        );
        if w >= 72 {
            line(
                buf,
                Rect::new(15, 0, w - 41, 1),
                &self.doc.path.to_string_lossy(),
                plain.fg(DIM),
            );
        }
        let save = Rect::new(w - 24, 0, 23, 1);
        line(
            buf,
            save,
            if self.dirty {
                "● Edited   Ctrl+S Save"
            } else {
                "           Ctrl+S Save"
            },
            plain.fg(if self.dirty { GOLD } else { SKY }),
        );
        self.hits.push((save, Target::Save));
        let compact = w < 76;
        let mut x = 1;
        for (i, (name, _)) in TABS.iter().enumerate() {
            let name = if compact {
                ["View", "Themes", "Bar", "Input", "Keys", "System"][i]
            } else {
                name
            };
            let text = if compact {
                format!(" {name} ")
            } else {
                format!(" {} {name}  ", i + 1)
            };
            let rect = Rect::new(x, 2, text.len() as u16, 1);
            line(
                buf,
                rect,
                &text,
                if self.tab == i {
                    plain.fg(NIGHT).bg(GOLD).bold()
                } else {
                    plain.fg(DIM).bg(PANEL)
                },
            );
            self.hits.push((rect, Target::Tab(i)));
            x += rect.width;
        }
        let edit_height = if self.edit.is_some() { 2 } else { 0 };
        let footer = if self.message.is_some() { 3 } else { 2 };
        let body = Rect::new(1, 4, w - 2, h - 4 - footer - edit_height);
        let side = if w < 64 { 14 } else { (w / 4).clamp(18, 24) };
        let nav = Rect::new(1, body.y, side, body.height);
        let main = Rect::new(nav.right() + 1, body.y, body.width - side - 1, body.height);
        self.groups(buf, nav);
        let themes = self.tab == THEMES;
        let preview_h = if themes {
            main.height.saturating_sub(2)
        } else if self.tab < 3 && main.height >= 8 {
            (main.height / 2 + 1).min(main.height.saturating_sub(3))
        } else {
            0
        };
        if preview_h >= 5 {
            self.desktop(buf, Rect::new(main.x, main.y, main.width, preview_h));
        }
        if themes {
            let text = if self.preview.is_some() {
                "Enter to use this palette · Ctrl+S to save"
            } else {
                "Palette in draft · Ctrl+Z to undo"
            };
            line(buf, row(main, main.height - 1), text, plain.fg(SKY));
        } else {
            self.settings(
                buf,
                Rect::new(
                    main.x,
                    main.y + preview_h,
                    main.width,
                    main.height - preview_h,
                ),
            );
        }
        if let Some(edit) = &self.edit {
            let area = Rect::new(1, body.bottom(), w - 2, 1);
            let name = if edit.assignment {
                "New entry"
            } else {
                self.name()
            };
            let mut label = format!("{name}  ");
            if let Some(ch) = edit.channel {
                label.push_str(&format!("[{}]  ", ["Red", "Green", "Blue"][ch]));
                if let Some([red, green, blue]) = themes::rgb(&edit.text) {
                    let swatch = Rect::new(1, body.bottom() + 1, w - 2, 1);
                    buf.set_style(swatch, Style::new().bg(Color::Rgb(red, green, blue)));
                }
            }
            line(buf, area, &label, plain.fg(GOLD));
            let x = area.x + label.width().min(usize::from(w / 2)) as u16;
            let width = (w - 1 - x) as usize;
            let mut start = 0;
            let mut col = edit.text[..edit.cursor].width();
            for c in edit.text[..edit.cursor].chars() {
                if col < width {
                    break;
                }
                start += c.len_utf8();
                col = col.saturating_sub(unicode_width::UnicodeWidthChar::width(c).unwrap_or(0));
            }
            let r = Rect::new(x, area.y, width as u16, 1);
            buf.set_style(r, plain.bg(PANEL));
            line(
                buf,
                r,
                &edit.text[start..],
                if edit.selected() {
                    plain.bg(ACTIVE)
                } else {
                    plain
                },
            );
            buf[(x + col as u16, r.y)].set_style(plain.bg(GOLD).fg(NIGHT));
        }
        let hint = if self.recording {
            "Press the new shortcut without the leader   Esc cancel"
        } else if self.discard {
            "Discard unsaved changes?   y discard   n keep editing"
        } else if let Some(edit) = &self.edit {
            if edit.channel.is_some() {
                "Type #RRGGBB   ↑↓ channel   ←→ adjust   Enter accept   Esc cancel"
            } else {
                "Type to replace   ←→ edit   Ctrl+U clear   Enter accept   Esc cancel"
            }
        } else if self.tab == THEMES {
            "↑↓ preview   Enter apply   Tab sections   Ctrl+Z undo   q quit"
        } else if self.focus == Focus::Groups {
            "↑↓ select   Enter configure   Tab sections   Ctrl+Z undo   q quit"
        } else if self.focus == Focus::Items && self.name() == "keys" {
            "r record   Enter edit   n add   Del remove   Esc back"
        } else if self.focus == Focus::Items {
            "Enter edit   n add   Del remove   Shift+↑↓ move   Esc back"
        } else if sections::example(self.section()).is_some() {
            "Enter edit   n add   Del reset/remove   Esc back"
        } else {
            "Enter edit   ←→ change   Del reset   Esc back   Ctrl+Z undo"
        };
        if let Some(message) = &self.message {
            Paragraph::new(message.replace('\n', " "))
                .style(plain.fg(SKY))
                .wrap(Wrap { trim: true })
                .render(Rect::new(1, h - footer, w - 2, footer - 1), buf);
        } else if self.focus == Focus::Groups && self.tab != THEMES && preview_h >= 5 {
            line(
                buf,
                Rect::new(1, h - 2, w - 2, 1),
                "Click a part of the preview to configure it.",
                plain.fg(DIM),
            );
        } else if self.focus != Focus::Groups && self.edit.is_none() && !self.recording {
            let comment = super::document::table(&self.doc.defaults, self.section())
                .and_then(|t| t.get(self.name()))
                .and_then(Item::as_value)
                .and_then(|v| v.decor().suffix())
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .trim_start_matches([' ', '#']);
            let help = match (self.section(), self.name()) {
                ("spacebar", "left" | "center" | "right" | "details") => {
                    "Widgets appear in list order. Add one name per row."
                }
                ("theme", "background_image") => "Path to a PNG, JPEG or WebP wallpaper",
                ("theme", "pane_opacity") => "0.0 transparent to 1.0 opaque",
                (_, "keys") if self.focus == Focus::Items => {
                    "Record just the keys or edit the whole binding as TOML."
                }
                (_, "keys") => "Press Enter to browse, record or add shortcuts.",
                ("autostart", _) => {
                    "Add one command per row, for example [\"firefox\", \"--new-window\"]."
                }
                ("window_groups", _) => "Assign an app ID to a tab, a list of tabs or \"*\".",
                _ => comment,
            };
            line(buf, Rect::new(1, h - 2, w - 2, 1), help, plain.fg(DIM));
        }
        line(
            buf,
            Rect::new(1, h - 1, w - 2, 1),
            hint,
            plain.fg(if self.discard || self.recording {
                GOLD
            } else {
                INK
            }),
        );
    }

    fn groups(&mut self, buf: &mut Buffer, area: Rect) {
        let themes = self.tab == THEMES;
        let count = if themes {
            self.presets.len()
        } else {
            TABS[self.tab].1.len()
        };
        let top = window(self.group, count, area.height as usize);
        if self.focus == Focus::Groups {
            self.page = area.height as usize;
        }
        for (offset, i) in (top..count).take(area.height as usize).enumerate() {
            let r = row(area, offset as u16);
            let selected = i == self.group;
            let style = if selected {
                Style::new().fg(GOLD).bg(ACTIVE).bold()
            } else {
                Style::new().fg(DIM)
            };
            let name = if themes {
                self.presets[i]
            } else {
                TABS[self.tab].1[i].0
            };
            buf.set_style(r, style);
            line(
                buf,
                r,
                &format!("{} {name}", if selected { "▸" } else { " " }),
                style,
            );
            self.hits.push((r, Target::Group(i)));
        }
        if count > area.height as usize {
            let y = area.y + ((area.height as usize - 1) * self.group / (count - 1)) as u16;
            buf[(area.right() - 1, y)].set_symbol("┃").set_fg(GOLD);
        }
    }

    fn settings(&mut self, buf: &mut Buffer, area: Rect) {
        let items = self.focus == Focus::Items;
        let value = items.then(|| self.value());
        let array = value.as_ref().and_then(Value::as_array);
        let count = array.map_or(self.fields.len(), |a| a.len() + 1);
        let current = if items { self.item } else { self.field };
        let title = if items {
            format!(" {}.{} ", self.section(), self.name())
        } else {
            format!(" {} ", self.section())
        };
        let frame = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(title)
            .border_style(Style::new().fg(if self.focus == Focus::Groups {
                DIM
            } else {
                SKY
            }));
        let body = frame.inner(area);
        frame.render(area, buf);
        if body.is_empty() {
            return;
        }
        if count == 0 {
            line(buf, body, "  + Add entry", Style::new().fg(SKY));
            self.hits.push((row(body, 0), Target::Row(0)));
            return;
        }
        if self.focus != Focus::Groups {
            self.page = body.height as usize;
        }
        if count > body.height as usize {
            let label = format!(" {}/{} ", current + 1, count);
            line(
                buf,
                Rect::new(
                    area.right() - label.len() as u16 - 2,
                    area.y,
                    label.len() as u16,
                    1,
                ),
                &label,
                Style::new().fg(SKY),
            );
        }
        let top = window(current, count, body.height as usize);
        for (offset, i) in (top..count).take(body.height as usize).enumerate() {
            let r = row(body, offset as u16);
            let selected = current == i && self.focus != Focus::Groups;
            let style = if selected {
                Style::new().bg(ACTIVE).fg(GOLD)
            } else {
                Style::new().fg(INK)
            };
            buf.set_style(r, style);
            self.hits.push((r, Target::Row(i)));
            if let Some(array) = array {
                let text = array.get(i).map_or_else(|| "+ Add entry".into(), short);
                line(buf, r, &format!("  {text}"), style);
            } else {
                let key = &self.fields[i];
                let key_w = (r.width / 2).min(26);
                let name = if matches!(self.section(), "env" | "window_groups") {
                    key.clone()
                } else {
                    key.replace('_', " ")
                };
                line(
                    buf,
                    Rect::new(r.x, r.y, key_w, 1),
                    &format!(" {} {name}", if selected { "›" } else { " " }),
                    style,
                );
                let value = self
                    .doc
                    .get(self.section(), key)
                    .and_then(|item| item.clone().into_value().ok());
                let text = value.as_ref().map_or_else(|| "default".into(), short);
                let mut out = Rect::new(r.x + key_w, r.y, r.width - key_w, 1);
                if let Some([a, b, c]) = themes::rgb(&text) {
                    line(buf, out, "██", style.fg(Color::Rgb(a, b, c)));
                    out.x += 3;
                    out.width -= 3;
                }
                line(
                    buf,
                    out,
                    &text,
                    if selected {
                        style.bold()
                    } else {
                        style.fg(SKY)
                    },
                );
            }
        }
    }
}
