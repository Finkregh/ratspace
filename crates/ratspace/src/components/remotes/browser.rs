//! Navigation is local once a session's catalog has arrived.
use super::{Remotes, Result, Value, discovery};
use anyhow::Context;

#[derive(Default)]
pub(super) enum Page {
    #[default]
    Devices,
    Sessions {
        host: String,
        names: Vec<String>,
    },
    Catalog {
        target: String,
        data: Value,
        tab: Option<String>,
    },
}

#[derive(PartialEq)]
pub(super) enum Item {
    Machine(bool),
    Session,
    Tab(String),
    Pane(String),
}
#[derive(PartialEq)]
pub(super) struct Row {
    pub target: String,
    pub item: Item,
    pub label: String,
    pub detail: String,
}

impl Row {
    fn session(target: &str, imports: &Value) -> Self {
        let c = connection(imports, target);
        let mut detail = match &c["connected"] {
            Value::Bool(true) => "online",
            Value::Bool(false) => "offline",
            _ => "session",
        }
        .to_owned();
        if c["clipboard"] == true {
            detail.push_str(" · clipboard")
        }
        for f in c["forwards"].as_array().into_iter().flatten() {
            detail.push_str(&format!(" · {}→{}", f["local"], f["remote"]));
        }
        Self {
            target: target.into(),
            item: Item::Session,
            label: target.into(),
            detail,
        }
    }
}

pub(super) fn connection<'a>(imports: &'a Value, target: &str) -> &'a Value {
    imports
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| c["target"] == target)
        .unwrap_or(&Value::Null)
}

impl Remotes {
    pub(super) fn enter(&mut self, page: Page) {
        self.history
            .push((std::mem::replace(&mut self.page, page), self.selected));
        self.reset(0);
    }
    fn reset(&mut self, selected: usize) {
        self.selected = selected;
        self.offset = 0;
        self.rows.clear();
    }
    pub(super) fn back(&mut self) -> Result<bool> {
        if let Page::Catalog {
            tab: Some(id),
            data,
            ..
        } = &self.page
        {
            let index = data["tabs"]
                .as_array()
                .and_then(|tabs| tabs.iter().position(|t| t["id"] == *id))
                .unwrap_or_default();
            self.open_tab(None, index);
        } else if let Some((page, selected)) = self.history.pop() {
            self.page = page;
            self.reset(selected);
        } else {
            return Ok(false);
        }
        self.rebuild()?;
        Ok(true)
    }
    pub(super) fn open_tab(&mut self, id: Option<String>, index: usize) {
        if let Page::Catalog { tab, .. } = &mut self.page {
            *tab = id;
            self.reset(index);
        }
    }
    pub(super) fn rebuild(&mut self) -> Result<bool> {
        let mut rows = vec![];
        let imports = &self.imports;
        let mut heading = String::new();
        match &self.page {
            Page::Devices => {
                heading.push_str("Connections & devices");
                for c in imports.as_array().context("missing imports")? {
                    rows.push(Row::session(
                        c["target"].as_str().unwrap_or_default(),
                        imports,
                    ));
                }
                rows.sort_by(|a, b| a.target.cmp(&b.target));
                for machine in discovery::machines()?.as_array().into_iter().flatten() {
                    let host = machine["host"].as_str().unwrap_or_default();
                    rows.push(Row {
                        target: host.into(),
                        label: host.into(),
                        item: Item::Machine(machine["transport"] == "p2p"),
                        detail: machine["transport"]
                            .as_str()
                            .unwrap_or_default()
                            .to_uppercase(),
                    });
                }
            }
            Page::Sessions { host, names } => {
                heading = format!("{host} / Sessions");
                for name in names {
                    rows.push(Row::session(&format!("{host}:{name}"), imports));
                }
            }
            Page::Catalog { target, data, tab } => {
                heading = format!("{target} / Tabs");
                let link = connection(imports, target);
                for t in data["tabs"].as_array().context("missing tabs")? {
                    let id = t["id"].as_str().context("missing tab id")?;
                    let label = format!("Tab {}", t["number"].as_str().unwrap_or("?"));
                    let panes = t["panes"].as_array().context("missing panes")?;
                    if let Some(selected) = tab {
                        if id != selected {
                            continue;
                        }
                        heading = format!("{target} / {label} / Panes");
                        for p in panes {
                            let id = p["id"].as_str().context("missing pane id")?;
                            let title = p["title"]
                                .as_str()
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or(id);
                            let mark = if link["panes"][id].is_string() {
                                "✓ "
                            } else {
                                ""
                            };
                            rows.push(Row {
                                target: target.clone(),
                                item: Item::Pane(id.into()),
                                label: format!("{mark}{title}"),
                                detail: p["kind"].as_str().unwrap_or_default().into(),
                            });
                        }
                    } else {
                        let linked = link["all"] == true
                            || link["tabs"]
                                .as_array()
                                .is_some_and(|tabs| tabs.iter().any(|n| n == id));
                        let names = panes
                            .iter()
                            .filter_map(|p| p["title"].as_str())
                            .take(3)
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let count = panes.len();
                        rows.push(Row {
                            target: target.clone(),
                            item: Item::Tab(id.into()),
                            label: if linked {
                                format!("✓ {label}")
                            } else {
                                label
                            },
                            detail: format!(
                                "{count} pane{}  {names}",
                                if count == 1 { "" } else { "s" }
                            ),
                        });
                    }
                }
            }
        }
        if rows == self.rows && heading == self.heading {
            return Ok(false);
        }
        let current = self.rows.get(self.selected);
        self.selected = current
            .and_then(|r| {
                rows.iter()
                    .position(|v| v.target == r.target && v.item == r.item)
            })
            .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
        self.heading = heading;
        self.rows = rows;
        Ok(true)
    }
}
