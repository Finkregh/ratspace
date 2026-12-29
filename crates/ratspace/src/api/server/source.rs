//! Route component reads using a live connection. The owner resolves the
//! directory. Neither a workspace socket nor a shell command crosses the wire.
mod read;

use super::{
    Dispatch, Request, Response,
    stream::{self, Sample},
};
use crate::config::RemoteRead;
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use ratspace_protocol::{Kind, Packet};
use serde::{Deserialize, Serialize};
use serde_json::json;
use smithay::reexports::calloop::channel::Sender;
use std::{
    path::PathBuf,
    sync::mpsc::{self, SyncSender},
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Query {
    GitStatus,
    ReadFile { path: String },
}

impl Query {
    fn permission(&self) -> RemoteRead {
        match self {
            Self::GitStatus => RemoteRead::GitStatus,
            Self::ReadFile { .. } => RemoteRead::ReadFile,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Read {
    pub token: u64,
    pub query: Query,
}

pub(crate) struct Lookup {
    pub component: u64,
    pub pid: u32,
    pub source: String,
    pub read: Read,
    pub deadline: Instant,
    pub answer: SyncSender<Result<Route>>,
}

pub(crate) enum Route {
    Local(PathBuf, Query),
    Remote(Reply),
}

pub(crate) struct Pending {
    pub token: u64,
    pub deadline: Instant,
    pub answer: SyncSender<Result<Route>>,
}

/// On the wire only a status byte precedes the raw bytes, so an exact-limit
/// read always fits. Base64 is confined to the local JSON API worker.
pub(crate) struct Reply(pub Vec<u8>);

impl Reply {
    fn json(self) -> Result<serde_json::Value> {
        match self.0.as_slice() {
            [status @ (0 | 1), data @ ..] => {
                Ok(json!({"bytes": STANDARD.encode(data), "truncated": *status == 1}))
            }
            [2, error @ ..] if error.len() <= 1024 => anyhow::bail!(
                "{}",
                crate::notifications::clean(&String::from_utf8_lossy(error), 256)
            ),
            _ => anyhow::bail!("invalid source reply"),
        }
    }
}

pub(super) fn handle(req: Request, pid: u32, tx: &Sender<Dispatch>) -> Response {
    let result = (|| {
        let component = req
            .numeric_id("pane")
            .map_err(|e| anyhow::anyhow!(e.message))?;
        let source = req.params["source"]
            .as_str()
            .context("missing source")?
            .to_owned();
        let query = serde_json::from_value(req.params["query"].clone())?;
        let read = Read {
            token: crate::session::remote::Launch::next_token(),
            query,
        };
        ensure!(
            serde_json::to_vec(&read)?.len() <= 4096,
            "source query too large"
        );
        let (answer, rx) = mpsc::sync_channel(1);
        let timeout = Duration::from_secs(4);
        tx.send(Dispatch::Source(Lookup {
            component,
            pid,
            source,
            read,
            deadline: Instant::now() + timeout,
            answer,
        }))
        .map_err(|_| anyhow::anyhow!("workspace unavailable"))?;
        let reply = match rx
            .recv_timeout(timeout)
            .context("source disconnected or timed out")??
        {
            Route::Local(dir, query) => {
                let _slot = crate::session::source_slot()?;
                read::run(&dir, &query)?
            }
            Route::Remote(reply) => reply,
        };
        reply.json()
    })();
    match result {
        Ok(value) => Response::success(req.id, value),
        Err(e) => Response::error(req.id, -32000, e.to_string()),
    }
}

/// Called by the peer reader. Resolve permissions on the event loop, then
/// move filesystem work off both the event loop and the input path.
pub(super) fn serve(
    id: u64,
    packet: Packet,
    tx: &Sender<Dispatch>,
    samples: &SyncSender<Sample>,
) -> Result<()> {
    let Read { token, query } = serde_json::from_slice(&packet.bytes)?;
    let result = (|| -> Result<()> {
        let (reply, rx) = mpsc::sync_channel(1);
        stream::dispatch(
            tx,
            id,
            stream::Message::Source(packet.pane, query.permission(), reply),
        )?;
        let dir = rx.try_recv().context("source reads unavailable")??;
        let slot = crate::session::source_slot()?;
        let samples = samples.clone();
        std::thread::Builder::new()
            .name("component-source".into())
            .spawn(move || {
                let _slot = slot;
                let _ = samples.send(answer(token, read::run(&dir, &query)));
            })?;
        Ok(())
    })();
    if let Err(e) = result {
        samples
            .send(answer(token, Err(e)))
            .map_err(|_| anyhow::anyhow!("peer disconnected"))?;
    }
    Ok(())
}

fn answer(token: u64, result: Result<Reply>) -> Sample {
    let bytes = match result {
        Ok(reply) => reply.0,
        Err(e) => {
            let mut bytes = vec![2];
            bytes.extend(e.to_string().bytes().take(1024));
            bytes
        }
    };
    Sample::Source(Packet::new(Kind::SourceReply, token, bytes))
}
