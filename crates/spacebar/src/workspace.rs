//! Ratspace is an optional client of the public, version-independent JSON API.
mod activity;

use super::{Action, Item, Settings, Tile, Tone, Update};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use smithay_client_toolkit::reexports::calloop::channel::SyncSender;
use std::{
    collections::{BTreeMap, HashMap},
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::Path,
    thread,
    time::Duration,
};

fn connect(path: &Path, method: &str, params: Value) -> Result<BufReader<UnixStream>> {
    let mut stream = UnixStream::connect(path)?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    writeln!(
        stream,
        "{}",
        json!({"jsonrpc":"2.0","id":1,"method":method,"params":params})
    )?;
    Ok(BufReader::new(stream))
}

fn receive(socket: &mut BufReader<UnixStream>) -> Result<Value> {
    let mut line = Vec::new();
    socket.take(8 * 1024 * 1024).read_until(b'\n', &mut line)?;
    ensure!(line.last() == Some(&b'\n'), "Ratspace connection ended");
    let mut value: Value = serde_json::from_slice(&line)?;
    ensure!(value["error"].is_null(), "{}", value["error"]["message"]);
    Ok(if value["method"] == "event" {
        value["params"].take()
    } else {
        value["result"].take()
    })
}

pub fn call(path: &Path, method: &str, params: Value) -> Result<Value> {
    receive(&mut connect(path, method, params)?)
}

pub fn subscribe(path: &Path, tx: SyncSender<Update>) -> Result<()> {
    let path = path.to_owned();
    thread::Builder::new()
        .name("spacebar-workspace".into())
        .spawn(move || {
            loop {
                let watch = || -> Result<()> {
                    let mut stream = connect(&path, "events.subscribe", json!({}))?;
                    loop {
                        let mut data = receive(&mut stream)?;
                        let snapshot = data
                            .get_mut("workspace")
                            .context("missing workspace")?
                            .take();
                        if tx.send(Update::Workspace(snapshot)).is_err() {
                            return Ok(());
                        }
                        stream.get_ref().set_read_timeout(None)?;
                    }
                };
                if watch().is_ok() || tx.send(Update::Workspace(Value::Null)).is_err() {
                    break;
                }
                thread::sleep(Duration::from_secs(3));
            }
        })?;
    Ok(())
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct Workspace {
    pub modules: HashMap<String, Vec<Item>>,
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn remote_label(target: &str, name: Option<&str>) -> String {
    match (name, target.split_once(':')) {
        (Some(host), Some((_, session))) => format!("{host}:{session}"),
        _ => target.to_owned(),
    }
}

fn remote_color(remote: &Value) -> Option<[u8; 3]> {
    let [r, g, b] = remote["color"].as_array()?.as_slice() else {
        return None;
    };
    let channel = |v: &Value| u8::try_from(v.as_u64()?).ok();
    Some([channel(r)?, channel(g)?, channel(b)?])
}

fn blend(accent: [u8; 3], remote: [u8; 3]) -> [u8; 3] {
    std::array::from_fn(|i| accent[i].midpoint(remote[i]))
}

fn priority(s: &Value) -> u8 {
    match s["state"].as_str() {
        Some("blocked") => 4,
        Some("error") => 3,
        Some("working") => 2,
        Some("done") => 1,
        _ => 0,
    }
}

fn action(method: &'static str, id: &str) -> Action {
    Action::Api(method, json!({"id":id}))
}

pub fn component(name: &str) -> Action {
    Action::Api("component.open", json!({"component":name, "popup":true}))
}

/// Only locally configured names can launch a program. Live labels always
/// reference the exact pane, even when supplied by an imported component.
fn summaries(panes: &[Value], config: &Settings) -> HashMap<String, Vec<Item>> {
    let mut modules = HashMap::<String, Vec<Item>>::new();
    let live = config.has("live");
    for pane in panes {
        let (Some(id), Some(name)) = (pane["id"].as_str(), pane["component"].as_str()) else {
            continue;
        };
        let remote = &pane["remote"];
        if pane["open"] == false || remote["connected"] == false {
            continue;
        }
        let name = if name == "activity" {
            "notifications"
        } else {
            name
        };
        let text = pane["compact"].as_str().filter(|s| !s.trim().is_empty());
        let pinned = super::config::component_label(name).filter(|_| config.has(name));
        let (module, summary) = match (pinned, text) {
            (Some(label), _) => (name, text.unwrap_or(label)),
            (None, Some(summary)) if live => ("live", summary),
            _ => continue,
        };
        let mut item = Item::new(summary, Tone::Normal).click(action("component.popup", id));
        if let Some(target) = remote["target"].as_str() {
            item.text.push_str(" · ");
            item.text
                .push_str(&remote_label(target, remote["name"].as_str()));
            item.tone = remote_color(remote).map_or(Tone::Muted, Tone::Color);
        }
        modules.entry(module.into()).or_default().push(item);
    }
    for name in config.modules() {
        if let Some(label) = super::config::component_label(name)
            && !matches!(name, "costs" | "notifications" | "ports" | "processes")
        {
            modules
                .entry(name.into())
                .or_insert_with(|| vec![Item::new(label, Tone::Muted).click(component(name))]);
        }
    }
    modules
}

impl Workspace {
    pub fn from_snapshot(v: &Value, config: &Settings) -> Self {
        if v.is_null() || v["mode"] == "splash" {
            return Self::default();
        }
        let panes = list(&v["panes"]);
        let mut m = summaries(panes, config);
        let active = panes.iter().find(|p| p["active"] == true);
        let mut index = HashMap::with_capacity(panes.len());
        let mut reports = HashMap::new();
        let mut remote = BTreeMap::new();
        let mut components = 0;
        let mut attention = 0;
        let mut attention_target = None;
        let mut activity = activity::Activity::default();
        let show_activity = config.has("activity");
        let runner_summary = config.has("live") || config.has("runner");
        for pane in panes {
            let Some(id) = pane["id"].as_str() else {
                continue;
            };
            index.insert(id, pane);
            if let Some(target) = pane["remote"]["target"].as_str() {
                let info = &pane["remote"];
                let offline = info["connected"] == false;
                let color = remote_color(info);
                remote.insert(target, (info["name"].as_str(), offline, color));
            }
            if pane["component"].is_string() {
                components += 1;
            }
            if pane["open"] == false || pane["remote"]["connected"] == false {
                continue;
            }
            if show_activity {
                activity.observe(
                    pane,
                    id,
                    runner_summary && pane["component"] == "runner" && pane["compact"].is_string(),
                );
            }
            let status = list(&pane["statuses"])
                .iter()
                .max_by_key(|s| priority(s))
                .unwrap_or(&Value::Null);
            let approval = pane["approval"]["question"].as_str();
            let rank = if approval.is_some() {
                5
            } else {
                priority(status)
            };
            if rank == 0 {
                continue;
            }
            let progress = status["progress"]
                .as_u64()
                .filter(|_| rank == 2)
                .map(|p| p.min(100) as u8);
            let tone = match rank {
                1 => Tone::Success,
                3 => Tone::Warning,
                _ => Tone::Accent,
            };
            if rank >= 3 {
                attention += 1;
                if attention_target.is_none_or(|(best, _, _)| rank > best) {
                    attention_target = Some((rank, tone, id));
                }
            }
            reports.insert(id, (rank, tone, progress));
        }
        if let Some(item) = activity.into_item(config.activity.max_length) {
            m.insert("activity".into(), vec![item]);
        }
        if let Some((_, tone, id)) = attention_target {
            m.insert(
                "attention".into(),
                vec![Item::new(format!("! {attention}"), tone).click(action("pane.focus", id))],
            );
        }
        let mut tabs = vec![];
        let accent = super::config::rgb(&config.appearance.accent).expect("validated color");
        for tab in list(&v["tabs"]) {
            let Some(id) = tab["id"].as_str() else {
                continue;
            };
            let focused = tab["focused"] == true;
            if focused && let Some(layout) = tab["layout"].as_str() {
                m.insert(
                    "layout".into(),
                    vec![Item::new(layout.replace('-', " "), Tone::Muted)],
                );
            }
            let ids = list(&tab["panes"]);
            if focused {
                let count = ids.len();
                let label = if count == 1 {
                    "1 pane".to_owned()
                } else {
                    format!("{count} panes")
                };
                m.insert("panes".into(), vec![Item::new(label, Tone::Muted)]);
            }
            let report = ids
                .iter()
                .filter_map(|id| reports.get(id.as_str()?))
                .max_by_key(|r| r.0);
            let mut item = Item::new(
                tab["number"].as_str().unwrap_or("?"),
                if focused { Tone::Accent } else { Tone::Muted },
            )
            .click(action("tab.focus", id));
            item.selected = focused;
            if config.tabs.remote_colors {
                // Prefer the active remote, then the first remote in tab order.
                let source = ids
                    .iter()
                    .filter_map(|id| index.get(id.as_str()?))
                    .filter(|pane| pane["remote"].is_object())
                    .min_by_key(|pane| pane["active"] != true);
                if let Some(color) = source.and_then(|pane| remote_color(&pane["remote"])) {
                    item.tone = Tone::Color(if focused { blend(accent, color) } else { color });
                }
            }
            if let Some(&(rank, tone, progress)) = report {
                if config.tabs.attention && rank >= 3 {
                    item.text.push('!');
                    item.marker = Some(tone);
                } else if config.tabs.progress && rank <= 2 {
                    item.text.push(if rank == 1 { '✓' } else { ' ' });
                    item.marker = Some(tone);
                    item.progress = progress;
                }
            }
            if config.tabs.layout_preview {
                let local = if focused { Tone::Accent } else { Tone::Muted };
                for pane in ids.iter().filter_map(|id| index.get(id.as_str()?)).take(12) {
                    let g = if v["mode"] == "space" && pane["space"].is_object() {
                        &pane["space"]
                    } else {
                        &pane["geometry"]
                    };
                    if let [Some(x), Some(y), Some(w), Some(h)] =
                        ["x", "y", "width", "height"].map(|k| g[k].as_f64())
                        && w > 0.
                        && h > 0.
                    {
                        let tone = if config.tabs.remote_colors {
                            remote_color(&pane["remote"]).map_or(local, Tone::Color)
                        } else {
                            local
                        };
                        item.tiles.push(Tile {
                            bounds: [x, y, w, h],
                            tone,
                        });
                    }
                }
                // Normalize once per layout change, including negative Space
                // positions. Animated paints only scale these fractions.
                if let Some([left, top, right, bottom]) = item
                    .tiles
                    .iter()
                    .map(|t| {
                        let [x, y, w, h] = t.bounds;
                        [x, y, x + w, y + h]
                    })
                    .reduce(|a, b| {
                        [
                            a[0].min(b[0]),
                            a[1].min(b[1]),
                            a[2].max(b[2]),
                            a[3].max(b[3]),
                        ]
                    })
                {
                    for tile in &mut item.tiles {
                        let [x, y, w, h] = tile.bounds;
                        tile.bounds = [
                            (x - left) / (right - left),
                            (y - top) / (bottom - top),
                            w / (right - left),
                            h / (bottom - top),
                        ];
                    }
                }
            }
            tabs.push(item);
        }
        m.insert("tabs".into(), tabs);
        let space = v["mode"] == "space";
        m.insert(
            "mode".into(),
            vec![
                Item::new(if space { "✦ Space" } else { "✦ Tiles" }, Tone::Normal).click(
                    Action::Api(
                        "workspace.mode",
                        json!({"mode":if space {"multiplexer"} else {"space"}}),
                    ),
                ),
            ],
        );
        if let Some(name) = v["session"].as_str() {
            m.insert(
                "session".into(),
                vec![Item::new(name, Tone::Normal).click(component("sessions"))],
            );
        }
        if let Some(pane) = active {
            let title = list(&v["apps"])
                .iter()
                .find(|app| {
                    app["pane"] == pane["id"]
                        && app["frontmost"] == true
                        && app["hidden_by_terminal"] != true
                })
                .and_then(|app| app["app_id"].as_str())
                .or_else(|| pane["component"].as_str())
                .or_else(|| pane["title"].as_str());
            if let Some(title) = title {
                m.insert("pane".into(), vec![Item::new(title, Tone::Muted)]);
            }
        }
        if components > 0 {
            m.insert(
                "components".into(),
                vec![Item::new(
                    if components == 1 {
                        "1 component".to_owned()
                    } else {
                        format!("{components} components")
                    },
                    Tone::Muted,
                )],
            );
        }
        m.insert(
            "remotes".into(),
            remote
                .into_iter()
                .map(|(target, (name, offline, color))| {
                    let label = format!("↗ {}", remote_label(target, name));
                    Item::new(
                        label,
                        if offline {
                            Tone::Warning
                        } else {
                            color.map_or(Tone::Muted, Tone::Color)
                        },
                    )
                    .click(component("remotes"))
                })
                .collect(),
        );
        Self { modules: m }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn summaries_follow_instances_across_machines_and_tabs() {
        let mut v = json!({"panes":[
            {"id":"pane-2","component":"costs","compact":"$3.14"},
            {"id":"pane-7","component":"costs","compact":"≈ $100.00","remote":{"target":"server:work","name":"Dev","color":[90,150,240]}},
            {"id":"pane-5","component":"@build","compact":"2 tests"},
            {"id":"pane-6","component":"costs","compact":"$2","remote":{"connected":false}},
            {"id":"pane-4","component":"costs","compact":"$4","open":false}
        ]});
        let mut cfg = Settings::default();
        let w = Workspace::from_snapshot(&v, &cfg);
        let live = &w.modules["live"];
        assert_eq!(live.len(), 3);
        assert_eq!(live[0].text, "$3.14");
        assert_eq!(live[1].text, "≈ $100.00 · Dev:work");
        assert_eq!(live[1].tone, Tone::Color([90, 150, 240]));
        assert_eq!(live[1].action, action("component.popup", "pane-7"));

        cfg.center = vec![
            "costs".into(),
            "live".into(),
            "@build".into(),
            "ports".into(),
        ];
        cfg.validate().unwrap();
        let w = Workspace::from_snapshot(&v, &cfg);
        assert_eq!(w.modules["costs"].len(), 2);
        assert_eq!(w.modules["@build"][0].text, "2 tests");
        assert!(!w.modules.contains_key("live"));
        v["panes"] = json!([]);
        let w = Workspace::from_snapshot(&v, &cfg);
        assert!(!w.modules.contains_key("live"));
        assert_eq!(w.modules["@build"][0].action, component("@build"));
    }

    #[test]
    fn remote_tabs_blend_the_selected_host_with_the_accent() {
        let v = json!({
            "mode":"multiplexer",
            "tabs":[{"id":"a","number":"1","focused":true,"panes":["1","2"]},
                    {"id":"b","number":"2","panes":["2"]}],
            "panes":[{"id":"1","remote":{"target":"other:work","color":[90,150,240]}},
                     {"id":"2","active":true,"remote":{"target":"server:work","name":"Dev","color":[244,100,101]}}]
        });
        let mut settings = Settings::default();
        let w = Workspace::from_snapshot(&v, &settings);
        assert_eq!(w.modules["tabs"][0].tone, Tone::Color([245, 148, 92]));
        assert_eq!(w.modules["tabs"][1].tone, Tone::Color([244, 100, 101]));
        assert_eq!(w.modules["remotes"][1].text, "↗ Dev:work");
        assert_eq!(w.modules["panes"][0].text, "2 panes");
        settings.tabs.remote_colors = false;
        let w = Workspace::from_snapshot(&v, &settings);
        assert_eq!(w.modules["tabs"][0].tone, Tone::Accent);
        assert_eq!(w.modules["tabs"][1].tone, Tone::Muted);
    }

    #[test]
    fn tab_activity_keeps_the_host_color_even_without_a_percentage() {
        let mut v = json!({"tabs":[{"id":"a","number":"10","panes":["a"]}],
            "panes":[{"id":"a","remote":{"target":"server:work","color":[90,150,240]},
                "statuses":[{"state":"working"}]}]});
        for (state, label) in [("working", "10 "), ("done", "10✓"), ("error", "10!")] {
            v["panes"][0]["statuses"][0]["state"] = json!(state);
            let w = Workspace::from_snapshot(&v, &Settings::default());
            let tab = &w.modules["tabs"][0];
            assert_eq!(tab.text, label);
            assert!(tab.marker.is_some());
            assert_eq!(tab.tone, Tone::Color([90, 150, 240]));
        }
    }

    #[test]
    fn miniature_uses_the_space_positions_and_each_machine_color() {
        let w = Workspace::from_snapshot(
            &json!({"mode":"space","tabs":[{"id":"tab-1","number":"1","panes":["a","b"]}],
              "panes":[{"id":"a","space":{"x":-24.5,"y":1,"width":10,"height":10}},
              {"id":"b","floating":true,"space":{"x":-4.5,"y":1,"width":20,"height":20},
              "remote":{"color":[255,111,22]}}]}),
            &Settings::default(),
        );
        let tiles = &w.modules["tabs"][0].tiles;
        assert_eq!(tiles[0].bounds, [0., 0., 0.25, 0.5]);
        assert_eq!(tiles[0].tone, Tone::Muted);
        assert_eq!(tiles[1].bounds, [0.5, 0., 0.5, 1.]);
        assert_eq!(tiles[1].tone, Tone::Color([255, 111, 22]));
    }

    #[test]
    fn unnamed_work_only_pulses_the_tab_and_finished_work_leaves_the_center() {
        let mut v = json!({"tabs":[{"id":"a", "number":"2", "panes":["p"]}],
            "panes":[{"id":"p","title":"bee:work · codex · ~/project",
                "remote":{"target":"bee:work","color":[90,150,240]},
                "statuses":[{"state":"working","app":"codex","message":"Codex"}]}]});
        let snapshot = |v: &Value| Workspace::from_snapshot(v, &Settings::default());
        let w = snapshot(&v);
        assert!(w.modules["tabs"][0].marker.is_some());
        assert!(!w.modules.contains_key("activity"));
        v["panes"][0]["title"] = json!("bee:work · Codex · Fix search");
        let w = snapshot(&v);
        let job = &w.modules["activity"][0];
        assert_eq!(job.text, "bee:work · Fix search");
        assert_eq!(job.tone, Tone::Color([90, 150, 240]));
        assert_eq!(job.action, action("pane.focus", "p"));

        v["panes"][0]["statuses"][0] =
            json!({"state":"done","app":"codex","message":"Codex completed"});
        let w = snapshot(&v);
        assert!(!w.modules.contains_key("activity"));
        assert_eq!(w.modules["tabs"][0].text, "2✓");
    }

    #[test]
    fn stale_results_do_not_hide_progress_or_replay_alerts() {
        let mut v = json!({"panes":[
            {"id":"p","statuses":[{"state":"error","message":"Old error"},
                {"state":"working","title":"Index files","progress":42}]},
            {"id":"q","remote":{"target":"server:work","connected":false},
                "approval":{"question":"Run tests?"}}
        ]});
        let w = Workspace::from_snapshot(&v, &Settings::default());
        assert_eq!(w.modules["activity"][0].text, "42%  Index files");
        assert_eq!(w.modules["attention"][0].text, "! 1");
        v["panes"][0]["statuses"][1]["state"] = json!("done");
        let w = Workspace::from_snapshot(&v, &Settings::default());
        assert!(!w.modules.contains_key("activity"));
        assert_eq!(w.modules["attention"][0].action, action("pane.focus", "p"));
    }

    #[test]
    fn an_actionable_request_takes_priority_until_resolved() {
        let mut v = json!({"panes":[
            {"id":"a","statuses":[{"state":"working","progress":71}]},
            {"id":"b","statuses":[{"state":"blocked","kind":"permission","message":"Run tests?"}]}
        ]});
        let w = Workspace::from_snapshot(&v, &Settings::default());
        assert_eq!(w.modules["activity"][0].text, "Permission · Run tests?");
        assert_eq!(w.modules["activity"][0].action, action("pane.focus", "b"));
        v["panes"][1]["statuses"] = json!([]);
        let w = Workspace::from_snapshot(&v, &Settings::default());
        assert_eq!(w.modules["activity"][0].progress, Some(71));
    }

    #[test]
    fn attention_outranks_work_and_links_to_its_pane() {
        let w = Workspace::from_snapshot(
            &json!({"mode":"space","tabs":[{"id":"tab-1","number":"1","panes":["a","b"]}],
            "panes":[{"id":"a","statuses":[{"state":"working","progress":71}]},{"id":"b","approval":{"question":"Run tests?"}}]}),
            &Settings::default(),
        );
        assert_eq!(w.modules["activity"][0].text, "Run tests?");
        assert_eq!(w.modules["activity"][0].action, action("pane.focus", "b"));
        assert_eq!(w.modules["tabs"][0].text, "1!");
    }
}
