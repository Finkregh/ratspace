//! Ratspace is an optional client of the public, version-independent JSON API.
use super::{Action, Item, Settings, Tone, Update};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use smithay_client_toolkit::reexports::calloop::channel::SyncSender;
use std::{
    collections::{BTreeSet, HashMap},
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

impl Workspace {
    pub fn from_snapshot(v: &Value, config: &Settings) -> Self {
        let mut m = HashMap::new();
        if v.is_null() || v["mode"] == "splash" {
            return Self::default();
        }
        let panes = list(&v["panes"]);
        let active = panes.iter().find(|p| p["active"] == true);
        let mut index = HashMap::with_capacity(panes.len());
        let mut reports = HashMap::new();
        let mut remote = BTreeSet::new();
        let mut components = 0;
        let mut attention = 0;
        let mut best = 0;
        for pane in panes {
            let Some(id) = pane["id"].as_str() else {
                continue;
            };
            index.insert(id, pane);
            if let Some(target) = pane["remote"]["target"].as_str() {
                remote.insert((target, pane["remote"]["connected"] == false));
            }
            if pane["component"].is_string() {
                components += 1;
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
            }
            reports.insert(id, (rank, tone, progress));
            if rank <= best {
                continue;
            }
            best = rank;
            let name = status["app"]
                .as_str()
                .filter(|n| !n.is_empty())
                .unwrap_or("Task");
            let label = match rank {
                5 => format!("◆ {name} needs approval"),
                4 => format!("◆ {name} needs attention"),
                3 => format!("× {name} failed"),
                1 => format!("✓ {name} finished"),
                _ => format!("· {name}"),
            };
            let mut text = approval
                .or_else(|| status["message"].as_str())
                .filter(|s| !s.is_empty())
                .map_or(label, str::to_owned);
            if let Some(percent) = progress {
                text.push_str(&format!("  {percent}%"));
            }
            let mut item = Item::new(text, tone).click(action("pane.focus", id));
            item.progress = progress;
            item.limit = config.activity.max_length;
            m.insert("activity".into(), vec![item.clone()]);
            if rank >= 3 {
                m.insert(
                    "attention".into(),
                    vec![Item::new(format!("! {attention}"), tone).click(item.action)],
                );
            }
        }
        if let Some(item) = m.get_mut("attention").and_then(|items| items.first_mut()) {
            item.text = format!("! {attention}");
        }
        let mut tabs = vec![];
        for tab in list(&v["tabs"]) {
            let Some(id) = tab["id"].as_str() else {
                continue;
            };
            let focused = tab["focused"] == true;
            if focused && let Some(layout) = tab["layout"].as_str() {
                m.insert("layout".into(), vec![Item::new(layout, Tone::Muted)]);
            }
            let ids = list(&tab["panes"]);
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
            if let Some(&(rank, tone, progress)) = report {
                if config.tabs.attention && rank >= 3 {
                    item.text.push('!');
                    item.tone = tone;
                }
                if config.tabs.progress {
                    item.progress = progress;
                }
            }
            if config.tabs.layout_preview && ids.len() > 1 {
                for pane in ids
                    .iter()
                    .filter_map(|id| index.get(id.as_str()?))
                    .filter(|p| p["floating"] != true)
                    .take(12)
                {
                    let g = &pane["geometry"];
                    if let [Some(x), Some(y), Some(w), Some(h)] =
                        ["x", "y", "width", "height"].map(|k| g[k].as_u64())
                    {
                        item.tiles.push([x as u16, y as u16, w as u16, h as u16]);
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
                .map(|(target, offline)| {
                    Item::new(
                        format!("↗ {target}"),
                        if offline { Tone::Warning } else { Tone::Muted },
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
