//! Slow operations run outside Wayland dispatch. Only configured modules wake up.
use super::{Action, Item, Settings, Tone, Update, workspace};
use serde_json::json;
use smithay_client_toolkit::reexports::calloop::channel::SyncSender;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn first_device(root: &str, test: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|d| d.path())
        .find(|p| test(p))
}

fn read(path: &Path, file: &str) -> Option<String> {
    fs::read_to_string(path.join(file))
        .ok()
        .map(|s| s.trim().into())
}

fn battery(cfg: &Settings) -> Option<Item> {
    let path = first_device("/sys/class/power_supply", |p| {
        read(p, "type").as_deref() == Some("Battery") && p.join("capacity").exists()
    })?;
    let percent = read(&path, "capacity")?.parse::<u8>().ok()?;
    let charging = read(&path, "status").as_deref() == Some("Charging");
    let icon = if charging { "+" } else { "▰" };
    let text = cfg
        .battery
        .format
        .replace("{icon}", icon)
        .replace("{percent}", &percent.to_string());
    Some(Item::new(
        text,
        if percent <= cfg.battery.warning && !charging {
            Tone::Warning
        } else {
            Tone::Normal
        },
    ))
}

fn cpu(previous: &mut Option<(u64, u64)>) -> Option<String> {
    let raw = fs::read_to_string("/proc/stat").ok()?;
    let values = raw
        .lines()
        .next()?
        .split_whitespace()
        .skip(1)
        .take(8)
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let idle = *values.get(3)? + values.get(4).copied().unwrap_or_default();
    let total = values.into_iter().sum::<u64>();
    let (a, b) = previous.replace((total, idle))?;
    let delta = total.saturating_sub(a).max(1);
    Some(format!(
        "CPU {}%",
        100 * delta.saturating_sub(idle.saturating_sub(b)) / delta
    ))
}

fn memory() -> Option<String> {
    let data = fs::read_to_string("/proc/meminfo").ok()?;
    let number = |key: &str| {
        data.lines()
            .find(|line| line.starts_with(key))?
            .split_whitespace()
            .nth(1)?
            .parse::<u64>()
            .ok()
    };
    Some(format!(
        "{:.1} GiB",
        number("MemTotal:")?.saturating_sub(number("MemAvailable:")?) as f64 / 1048576.0
    ))
}

fn sample(
    name: &str,
    cfg: &Settings,
    previous: &mut Option<(u64, u64)>,
    socket: Option<&Path>,
) -> Option<Item> {
    let text = match name {
        "cpu" => cpu(previous)?,
        "memory" => memory()?,
        "disk" => {
            let stats = rustix::fs::statvfs("/").ok()?;
            format!(
                "/ {}%",
                100 * stats.f_blocks.saturating_sub(stats.f_bfree) / stats.f_blocks.max(1)
            )
        }
        "battery" => return battery(cfg),
        "network" => {
            let path = first_device("/sys/class/net", |p| {
                p.file_name().is_some_and(|s| s != "lo")
                    && read(p, "operstate").as_deref() == Some("up")
            })?;
            format!("↗ {}", path.file_name()?.to_str()?)
        }
        "bluetooth" => {
            let path = first_device("/sys/class/rfkill", |p| {
                read(p, "type").as_deref() == Some("bluetooth")
            })?;
            if read(&path, "state")? == "1" {
                "BT on"
            } else {
                "BT off"
            }
            .into()
        }
        "temperature" => {
            let path = first_device("/sys/class/thermal", |p| p.join("temp").exists())?;
            format!("{}°C", read(&path, "temp")?.parse::<i32>().ok()? / 1000)
        }
        "costs" => {
            let total =
                workspace::call(socket?, "cost.list", json!({})).ok()?["usd_micros"].as_u64()?;
            return Some(
                Item::new(format!("${:.2}", total as f64 / 1e6), Tone::Normal)
                    .click(workspace::component("costs")),
            );
        }
        "notifications" => {
            let count = workspace::call(socket?, "notification.list", json!({}))
                .ok()?
                .as_array()?
                .len();
            return Some(
                Item::new(format!("◉ {count}"), Tone::Normal)
                    .click(workspace::component("notifications")),
            );
        }
        _ => return None,
    };
    Some(Item::new(text, Tone::Normal))
}

fn custom(command: &str) -> Option<String> {
    let mut child = Command::new("sh")
        .args(["-c", command])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let mut bytes = Vec::new();
    child
        .stdout
        .take()?
        .take(4096)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() == 4096 {
        let _ = child.kill();
    }
    child
        .wait()
        .ok()?
        .success()
        .then(|| String::from_utf8_lossy(&bytes).trim().to_owned())
}

pub fn start(
    cfg: &Settings,
    socket: Option<PathBuf>,
    tx: SyncSender<Update>,
) -> std::io::Result<()> {
    let mut jobs = std::collections::BTreeMap::new();
    for name in cfg.modules() {
        let seconds = match name {
            "cpu" | "memory" => 2,
            "network" | "temperature" | "bluetooth" => 5,
            "battery" | "disk" => 30,
            "costs" | "notifications" if socket.is_some() => 5,
            _ => continue,
        };
        jobs.insert(
            name.to_string(),
            (Instant::now(), Duration::from_secs(seconds)),
        );
    }
    for (name, cmd) in &cfg.custom {
        let key = format!("custom.{name}");
        if !cfg.has(&key) {
            continue;
        }
        let tx = tx.clone();
        let cmd = cmd.clone();
        thread::Builder::new()
            .name("spacebar-custom".into())
            .spawn(move || {
                loop {
                    let item = custom(&cmd.command).map(|s| {
                        Item::new(s, Tone::Normal)
                            .click(cmd.on_click.clone().map_or(Action::None, Action::Command))
                    });
                    if tx.send(Update::Module(key.clone(), item)).is_err() {
                        break;
                    }
                    thread::sleep(Duration::from_secs(cmd.interval));
                }
            })?;
    }
    if cfg.has("volume") {
        super::volume::start(tx.clone())?;
    }
    if jobs.is_empty() {
        return Ok(());
    }
    let cfg = cfg.clone();
    thread::Builder::new()
        .name("spacebar-system".into())
        .spawn(move || {
            let mut previous = None;
            loop {
                let now = Instant::now();
                let mut next = now + Duration::from_secs(60);
                for (name, (at, period)) in &mut jobs {
                    if *at <= now {
                        let item = sample(name, &cfg, &mut previous, socket.as_deref());
                        if tx.send(Update::Module(name.clone(), item)).is_err() {
                            return;
                        }
                        *at = now + *period;
                    }
                    next = next.min(*at);
                }
                thread::sleep(next.saturating_duration_since(Instant::now()));
            }
        })?;
    Ok(())
}
