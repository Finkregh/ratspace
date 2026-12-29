//! An ordinary terminal is a viewer. The host owns PTYs and component processes.
mod graphics;
mod help;
mod input;
mod layout;
mod render;

use anyhow::{Result, bail};
use crossterm::{
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, KeyModifiers,
    },
    execute,
};
use ratatui::{buffer::Buffer, layout::Rect};
use ratatui_image::protocol::Protocol;
use ratspace_client::{Change, Client, Image, Sender, model::Workspace};
use rustc_hash::FxHashMap;
use std::{
    io::stdout,
    net::Shutdown,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

enum Message {
    Input(Event),
    Update(Change),
    Closed(anyhow::Error),
}

#[derive(Default)]
struct Surface {
    grid: Option<Buffer>,
    viewport: Option<(u16, u16)>,
    image: Option<Image>,
    encoded: Option<Protocol>,
    changed: Option<Instant>,
}

#[derive(Default)]
struct View {
    meta: Option<Workspace>,
    active: u64,
    tab: usize,
    space: bool,
    frames: FxHashMap<u64, Surface>,
    camera: layout::Camera,
    last: (f64, f64),
    drag: Option<input::Drag>,
    help_offset: Option<usize>,
    mode: Option<char>,
    kitty: bool,
    notice: Option<(String, Instant)>,
    follow_new: bool,
    focus: Option<u64>,
    blurred: bool,
    latency: Option<u64>,
    subscribed: Option<(Vec<u64>, u16, u16)>,
    regions: Vec<layout::Region>,
    bounds: Rect,
    leader: Option<KeyModifiers>,
}

struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        let _ = execute!(
            stdout(),
            event::DisableFocusChange,
            DisableMouseCapture,
            DisableBracketedPaste
        );
        ratatui::restore();
    }
}

pub fn run(mut client: Client, leader: &str) -> Result<()> {
    let leader = match leader.to_ascii_lowercase().as_str() {
        "alt" => KeyModifiers::ALT,
        "ctrl" | "control" => KeyModifiers::CONTROL,
        "super" => KeyModifiers::SUPER,
        _ => bail!("TUI leader must be alt, ctrl or super"),
    };
    let sender = client.sender.clone();
    let socket = client.socket().try_clone()?;
    let (tx, rx) = mpsc::sync_channel(16);
    let inputs = tx.clone();
    let mut term = ratatui::try_init()?;
    let _restore = Restore;
    execute!(
        stdout(),
        event::EnableFocusChange,
        EnableMouseCapture,
        EnableBracketedPaste
    )?;
    thread::spawn(move || {
        loop {
            match client.receive() {
                Ok(c) => {
                    if tx.send(Message::Update(c)).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let _ = tx.send(Message::Closed(e));
                    break;
                }
            }
        }
    });
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stopped = stop.clone();
    let reader = thread::spawn(move || {
        while !stopped.load(std::sync::atomic::Ordering::Relaxed) {
            let result = event::poll(Duration::from_millis(100)).and_then(|ready| {
                if ready {
                    event::read().map(Some)
                } else {
                    Ok(None)
                }
            });
            match result {
                Ok(Some(e)) => {
                    if inputs.send(Message::Input(e)).is_err() {
                        break;
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = inputs.send(Message::Closed(e.into()));
                    break;
                }
            }
        }
    });
    let result = (|| -> Result<()> {
        let mut view = View {
            kitty: std::env::var("RATSPACE_TUI_GRAPHICS").is_ok_and(|s| s == "kitty"),
            leader: Some(leader),
            ..View::default()
        };
        loop {
            let pulse = view.space
                && view.frames.values().any(|f| {
                    f.changed
                        .is_some_and(|t| t.elapsed() < Duration::from_millis(350))
                });
            let first = if pulse {
                rx.recv_timeout(Duration::from_millis(40)).ok()
            } else if let Some((_, time)) = &view.notice {
                rx.recv_timeout(Duration::from_secs(3).saturating_sub(time.elapsed()))
                    .ok()
            } else {
                Some(rx.recv()?)
            };
            for msg in first.into_iter().chain(rx.try_iter().take(31)) {
                match msg {
                    Message::Closed(e) => return Err(e),
                    Message::Input(Event::FocusGained) => view.blurred = false,
                    Message::Input(Event::FocusLost) => view.blurred = true,
                    Message::Input(event) => {
                        if !view.input(&sender, event)? {
                            return Ok(());
                        }
                    }
                    Message::Update(change) => view.update(&sender, change)?,
                }
            }
            if view
                .notice
                .as_ref()
                .is_some_and(|(_, t)| t.elapsed() >= Duration::from_secs(3))
            {
                view.notice = None;
            }
            term.draw(|frame| {
                let bounds = frame.area();
                view.arrange(bounds);
                view.draw(frame.buffer_mut());
            })?;
            view.subscribe(&sender)?;
        }
    })();
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    drop(rx);
    let _ = socket.shutdown(Shutdown::Both);
    let _ = reader.join();
    result
}

impl View {
    fn update(&mut self, tx: &Sender, change: Change) -> Result<()> {
        self.latency = tx.latency_ms();
        match change {
            Change::Workspace(meta) => {
                if meta.panes.is_empty() {
                    self.mode = None;
                    self.drag = None;
                    self.camera.zoom = 0.;
                }
                self.camera
                    .positions
                    .retain(|id, _| meta.panes.iter().any(|p| p.id == *id));
                self.frames
                    .retain(|id, _| meta.panes.iter().any(|p| p.id == *id));
                self.tab = self.tab.min(meta.tabs.len().saturating_sub(1));
                if !meta
                    .tabs
                    .get(self.tab)
                    .is_some_and(|t| t.panes.contains(&self.active))
                {
                    self.active = meta
                        .tabs
                        .get(self.tab)
                        .and_then(|t| t.panes.first())
                        .copied()
                        .unwrap_or_default();
                }
                let new = if self.follow_new {
                    self.meta.as_ref().and_then(|old| {
                        meta.panes
                            .iter()
                            .find(|p| !old.panes.iter().any(|a| a.id == p.id))
                            .map(|p| p.id)
                    })
                } else {
                    None
                };
                self.meta = Some(meta);
                if let Some(id) = new {
                    self.select(id);
                    self.follow_new = false;
                }
            }
            Change::Grid(id, mut update) => {
                if self
                    .meta
                    .as_ref()
                    .is_some_and(|m| m.panes.iter().any(|p| p.id == id))
                {
                    let s = self.frames.entry(id).or_default();
                    if let Some(image) = update.image.take() {
                        s.image = image;
                        s.encoded = None;
                    }
                    update.apply(&mut s.grid)?;
                    s.changed = Some(Instant::now());
                }
                tx.ack(id)?;
            }
            Change::Other(p) if p.kind == ratspace_protocol::Kind::Notice => {
                if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&p.bytes)
                    && value["withdrawn"] != true
                    && value["expired"] != true
                    && let Some(s) = value["summary"].as_str()
                {
                    self.notice = Some((s.chars().take(128).collect(), Instant::now()));
                }
            }
            Change::Other(_) => {}
        }
        Ok(())
    }

    fn subscribe(&mut self, tx: &Sender) -> Result<()> {
        let ids = self
            .regions
            .iter()
            .map(|r| r.id)
            .take(128)
            .collect::<Vec<_>>();
        let w = self.regions.iter().map(|r| r.area.width).max().unwrap_or(1);
        let h = self
            .regions
            .iter()
            .map(|r| r.area.height)
            .max()
            .unwrap_or(1)
            .saturating_mul(2);
        let (w, h) = if self.kitty_pane().is_some() {
            (w.saturating_mul(8).min(800), h.saturating_mul(8).min(480))
        } else {
            (w, h)
        };
        let next = (ids, w, h);
        if self.subscribed.as_ref() != Some(&next) {
            tx.subscribe(next.0.clone(), w, h)?;
            // Hidden panes need only their original pixels for the next visit.
            for (id, frame) in &mut self.frames {
                if !next.0.contains(id) {
                    frame.encoded = None;
                    frame.viewport = None;
                }
            }
            self.focus = self.focus.filter(|n| next.0.contains(n));
            self.subscribed = Some(next);
        }
        // The layout can change without changing the subscription's maximum
        // image size. Only send the new inner dimensions of affected panes.
        for region in self.regions.iter().take(128) {
            let frame = self.frames.entry(region.id).or_default();
            if frame.viewport != region.viewport {
                if let Some((cols, rows)) = region.viewport {
                    tx.input(region.id, &Event::Resize(cols, rows))?;
                }
                frame.viewport = region.viewport;
            }
        }
        let focus = (!self.blurred && self.regions.iter().any(|r| r.id == self.active))
            .then_some(self.active);
        if focus != self.focus {
            if let Some(id) = focus {
                tx.input(id, &Event::FocusGained)?;
            } else if let Some(id) = self.focus {
                tx.input(id, &Event::FocusLost)?;
            }
            self.focus = focus;
        }
        Ok(())
    }
}

#[cfg(test)]
mod demo;

#[test]
fn report_inner_sizes_on_subscribe_resize_and_return() {
    use ratspace_protocol::{self as wire, Kind, Packet};
    use std::os::unix::net::UnixStream;
    let (mut host, socket) = UnixStream::pair().unwrap();
    host.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    wire::hello(&mut host, wire::CAPABILITIES).unwrap();
    let client = Client::connect(socket).unwrap();
    wire::negotiate(&mut host, wire::CAPABILITIES).unwrap();
    let mut view = View {
        meta: Some(
            serde_json::from_value(serde_json::json!({
                "host":"server","session":"work","generation":"test",
                "tabs":[{"id":"tab-1","number":"1","layout":"split","panes":[1]}],
                "panes":[{"id":1,"title":"Costs","component":"costs","graphical":false,
                    "sources":[],"floating":false,"statuses":"",
                    "area":{"x":0,"y":0,"width":80,"height":24}}]
            }))
            .unwrap(),
        ),
        ..Default::default()
    };
    for width in [120, 160, 1, 160] {
        view.arrange(Rect::new(0, 0, width, 45));
        view.subscribe(&client.sender).unwrap();
        view.subscribe(&client.sender).unwrap(); // An identical frame sends nothing.
        assert_eq!(Packet::read(&mut host).unwrap().kind, Kind::Subscribe);
        if width > 1 {
            let input = Packet::read(&mut host).unwrap();
            assert_eq!((input.kind, input.pane), (Kind::Input, 1));
            assert_eq!(
                serde_json::from_slice::<Event>(&input.bytes).unwrap(),
                Event::Resize(width - 2, 42)
            );
        }
    }
}
