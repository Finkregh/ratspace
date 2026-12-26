//! The D-Bus service and outgoing signals run off the compositor thread.
use super::{CloseReason, Incoming, Notification, Signal};
use smithay::reexports::calloop::channel;
use std::{collections::HashMap, sync::mpsc, thread};
use zbus::{
    blocking::Connection, fdo, message::Header, object_server::SignalEmitter, zvariant::OwnedValue,
};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

pub(crate) enum Request {
    Notify(Box<Incoming>, async_channel::Sender<u32>),
    Close(u32, async_channel::Sender<bool>),
}

struct Service(channel::SyncSender<Request>);

fn clean(text: &str, limit: usize) -> String {
    text.chars()
        .take(limit)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_owned()
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Service {
    fn get_capabilities(&self) -> Vec<&str> {
        vec!["body", "actions", "persistence"]
    }

    #[zbus(out_args("name", "vendor", "version", "spec_version"))]
    fn get_server_information(&self) -> (&str, &str, &str, &str) {
        ("Ratspace", "Ratspace", env!("CARGO_PKG_VERSION"), "1.2")
    }

    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        _app_icon: &str,
        summary: &str,
        body: &str,
        actions: Vec<&str>,
        hints: HashMap<&str, OwnedValue>,
        expire_timeout: i32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] conn: &zbus::Connection,
    ) -> fdo::Result<u32> {
        let sender = header
            .sender()
            .ok_or_else(|| fdo::Error::Failed("missing sender".into()))?;
        let pid = match fdo::DBusProxy::new(conn).await {
            Ok(proxy) => proxy
                .get_connection_unix_process_id(sender.clone().into())
                .await
                .ok(),
            Err(_) => None,
        };
        let flag = |name: &str| {
            hints
                .get(name)
                .and_then(|v| bool::try_from(v).ok())
                .unwrap_or_default()
        };
        let desktop = hints
            .get("desktop-entry")
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or_default();
        let mut content = Notification {
            app: clean(app_name, 80),
            summary: clean(summary, 180),
            body: clean(body, 1024),
            urgent: hints.get("urgency").and_then(|v| u8::try_from(v).ok()) == Some(2),
            ..Default::default()
        };
        let category = hints
            .get("category")
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or_default();
        content.kind = super::appearance::Kind::classify(&content, category);
        if content.app.is_empty() {
            content.app = clean(desktop, 80)
        }
        if content.app.is_empty() {
            content.app = "Application".into()
        }
        let mut keys = Vec::new();
        for pair in actions.as_chunks::<2>().0.iter().take(16) {
            if pair[0].is_empty() || pair[0].len() > 1024 {
                continue;
            }
            let label = clean(pair[1], 64);
            let default = pair[0] == "default";
            let pos = if default { 0 } else { keys.len() };
            keys.insert(pos, pair[0].to_owned());
            content.actions.insert(
                pos,
                if label.is_empty() {
                    "Open".into()
                } else {
                    label
                },
            );
        }
        let message = Incoming {
            sender: sender.to_string(),
            pid,
            desktop: clean(desktop, 160),
            replaces: replaces_id,
            resident: flag("resident"),
            transient: flag("transient"),
            timeout: expire_timeout,
            keys,
            content,
        };
        let (tx, rx) = async_channel::bounded(1);
        self.0
            .try_send(Request::Notify(Box::new(message), tx))
            .map_err(|_| fdo::Error::LimitsExceeded("notification queue full".into()))?;
        rx.recv()
            .await
            .map_err(|_| fdo::Error::Failed("session stopped".into()))
    }

    async fn close_notification(&self, id: u32) -> fdo::Result<()> {
        let (tx, rx) = async_channel::bounded(1);
        self.0
            .try_send(Request::Close(id, tx))
            .map_err(|_| fdo::Error::LimitsExceeded("notification queue full".into()))?;
        match rx.recv().await {
            Ok(true) => Ok(()),
            Ok(false) => Err(fdo::Error::InvalidArgs("unknown notification".into())),
            Err(_) => Err(fdo::Error::Failed("session stopped".into())),
        }
    }

    #[zbus(signal)]
    async fn action_invoked(
        emitter: &SignalEmitter<'_>,
        id: u32,
        action_key: &str,
    ) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn notification_closed(
        emitter: &SignalEmitter<'_>,
        id: u32,
        reason: u32,
    ) -> zbus::Result<()>;
}

type Outgoing = (String, u32, Signal);

fn serve(
    requests: channel::SyncSender<Request>,
    signals: mpsc::Receiver<Outgoing>,
) -> zbus::Result<()> {
    let conn = Connection::session()?;
    // A nested desktop may have an activation file for a daemon that is asleep.
    if (std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some())
        && zbus::blocking::fdo::DBusProxy::new(&conn)?
            .list_activatable_names()?
            .iter()
            .any(|name| name.as_str() == NAME)
    {
        return Ok(());
    }
    conn.object_server().at(PATH, Service(requests))?;
    // The default zbus flags would allow replacing another desktop's daemon.
    conn.request_name_with_flags(NAME, fdo::RequestNameFlags::DoNotQueue.into())?;
    for (sender, id, signal) in signals {
        let to = Some(sender.as_str());
        let reason = match signal {
            Signal::Action { key, close } => {
                let _ = conn.emit_signal(to, PATH, NAME, "ActionInvoked", &(id, key));
                if !close {
                    continue;
                }
                CloseReason::Dismissed
            }
            Signal::Closed(reason) => reason,
        };
        let _ = conn.emit_signal(to, PATH, NAME, "NotificationClosed", &(id, reason as u32));
    }
    Ok(())
}

pub(crate) fn start(
    requests: channel::SyncSender<Request>,
) -> std::io::Result<mpsc::SyncSender<Outgoing>> {
    let (tx, rx) = mpsc::sync_channel(256);
    thread::Builder::new()
        .name("ratspace-notifications".into())
        .spawn(move || {
            if let Err(e) = serve(requests, rx)
                && !matches!(e, zbus::Error::NameTaken)
            {
                eprintln!("ratspace: desktop notifications unavailable: {e}");
            }
        })?;
    Ok(tx)
}
