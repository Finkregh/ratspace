//! Run clipboard I/O off the compositor thread. A client can take time to
//! respond and may itself need the Wayland event loop to make progress.
use super::{Message, PaneId};
use copypasta::ClipboardProvider;
use smithay::reexports::{
    calloop::channel,
    rustix::{
        event::{PollFd, PollFlags, poll},
        fs::{OFlags, fcntl_getfl, fcntl_setfl},
    },
};
use std::{
    fs::File,
    io::{self, Read, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    sync::{
        Arc,
        mpsc::{self, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const MAX_BYTES: usize = 8 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(2);

pub(super) enum Input {
    Host,
    Client(UnixStream),
    Text(Arc<str>),
    Bytes(Arc<[u8]>),
}

pub(super) enum Destination {
    Host,
    Client(OwnedFd),
    Terminal(PaneId, u64),
    PasteClient(OwnedFd),
    Paste(PaneId, u64),
    Image(PaneId, u64),
    Share(u64),
}

enum Job {
    Install(Box<dyn ClipboardProvider>),
    Transfer(Input, Destination),
}

pub(super) struct Worker {
    jobs: Option<SyncSender<Job>>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    pub(super) fn new(sender: channel::Sender<Message>) -> io::Result<Self> {
        let (jobs, receiver) = mpsc::sync_channel(16);
        let thread = thread::Builder::new()
            .name("ratspace-clipboard".into())
            .spawn(move || {
                let mut host: Option<Box<dyn ClipboardProvider>> = None;
                for job in receiver {
                    let (input, destination) = match job {
                        Job::Install(provider) => {
                            host = Some(provider);
                            continue;
                        }
                        Job::Transfer(input, destination) => (input, destination),
                    };
                    if let Destination::PasteClient(fd) = destination {
                        // Only the explicit paste shortcut can ask the outer desktop for an image.
                        // Ordinary clipboard reads and sharing remain text only.
                        let text = host.as_mut().and_then(|host| host.get_contents().ok());
                        if let Some(text) = text.filter(|t| !t.is_empty()) {
                            if text.len() <= MAX_BYTES {
                                let _ = write_client(fd, text.as_bytes());
                            }
                        } else if let Ok(png) = desktop_png() {
                            let _ = write_client(fd, &png);
                        }
                        continue;
                    }
                    if let Destination::Paste(id, generation) | Destination::Image(id, generation) =
                        destination
                    {
                        if let Input::Client(reader) = input {
                            let _ = sender.send(read_paste(
                                reader,
                                id,
                                generation,
                                matches!(destination, Destination::Paste(..)),
                            ));
                        }
                        continue;
                    }
                    let text = match input {
                        Input::Host => host.as_mut().and_then(|host| host.get_contents().ok()),
                        Input::Client(reader) => read_client(reader).ok(),
                        Input::Bytes(bytes) => {
                            if let Destination::Client(fd) = destination {
                                let _ = write_client(fd, &bytes);
                            }
                            continue;
                        }
                        Input::Text(text) => {
                            if let Destination::Client(fd) = destination {
                                let _ = write_client(fd, text.as_bytes());
                                continue;
                            }
                            Some(text.to_string())
                        }
                    };
                    let Some(text) = text.filter(|text| text.len() <= MAX_BYTES) else {
                        continue;
                    };
                    match destination {
                        Destination::Image(..)
                        | Destination::Paste(..)
                        | Destination::PasteClient(_) => unreachable!(),
                        Destination::Host => {
                            if let Some(host) = host.as_mut() {
                                let _ = host.set_contents(text);
                            }
                        }
                        Destination::Share(g) => {
                            let _ = sender.send(Message::Share(g, text));
                        }
                        Destination::Terminal(id, generation) => {
                            let _ = sender.send(Message::Paste(id, generation, text));
                        }
                        Destination::Client(fd) => {
                            let _ = write_client(fd, text.as_bytes());
                        }
                    }
                }
            })?;
        Ok(Self {
            jobs: Some(jobs),
            thread: Some(thread),
        })
    }

    pub(super) fn install(&self, provider: Box<dyn ClipboardProvider>) {
        let _ = self.jobs.as_ref().unwrap().try_send(Job::Install(provider));
    }

    pub(super) fn transfer(&self, input: Input, destination: Destination) {
        let _ = self
            .jobs
            .as_ref()
            .unwrap()
            .try_send(Job::Transfer(input, destination));
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn read_paste(reader: UnixStream, id: PaneId, generation: u64, from_viewer: bool) -> Message {
    // Native selections have an image MIME type. A nested viewer returns a
    // PNG or plain UTF-8. A PNG signature can never prefix valid UTF-8.
    let bytes = read_bytes(reader, 16 * 1024 * 1024);
    if from_viewer
        && let Ok(data) = &bytes
        && !data.starts_with(b"\x89PNG\r\n\x1a\n")
    {
        if data.len() > MAX_BYTES {
            return Message::Image(
                id,
                generation,
                Err(io::Error::from(io::ErrorKind::FileTooLarge).into()),
            );
        }
        let text = bytes
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_default();
        return Message::Paste(id, generation, text);
    }
    Message::Image(id, generation, bytes.map(Arc::from).map_err(Into::into))
}

// copypasta only exposes text. Ask the outer display for PNG data on demand,
// never at startup or while updating another client's clipboard selection.
fn desktop_png() -> io::Result<Vec<u8>> {
    use std::process::{Command, Stdio};
    let (reader, writer) = UnixStream::pair()?;
    let mut command = if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        let mut cmd = Command::new("wl-paste");
        cmd.args(["--no-newline", "--type", "image/png"]);
        cmd
    } else {
        let mut cmd = Command::new("xclip");
        cmd.args(["-selection", "clipboard", "-t", "image/png", "-o"]);
        cmd
    };
    let mut child = command
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(OwnedFd::from(writer))
        .spawn()?;
    drop(command);
    let bytes = read_bytes(reader, 16 * 1024 * 1024);
    let _ = child.kill();
    let _ = child.wait();
    bytes.and_then(|data| {
        if data.starts_with(b"\x89PNG\r\n\x1a\n") {
            Ok(data)
        } else {
            Err(io::ErrorKind::InvalidData.into())
        }
    })
}

pub(super) fn read_client(reader: UnixStream) -> io::Result<String> {
    String::from_utf8(read_bytes(reader, MAX_BYTES)?).map_err(|_| io::ErrorKind::InvalidData.into())
}

fn read_bytes(mut reader: UnixStream, limit: usize) -> io::Result<Vec<u8>> {
    let deadline = Instant::now() + TIMEOUT;
    let mut bytes = Vec::new();
    let mut buf = [0; 8192];
    loop {
        reader.set_read_timeout(Some(deadline.saturating_duration_since(Instant::now())))?;
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        if bytes.len() + n > limit {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        bytes.extend_from_slice(&buf[..n]);
    }
    Ok(bytes)
}

pub(super) fn write_client(fd: OwnedFd, mut data: &[u8]) -> io::Result<()> {
    fcntl_setfl(&fd, fcntl_getfl(&fd)? | OFlags::NONBLOCK)?;
    let mut file = File::from(fd);
    let deadline = Instant::now() + TIMEOUT;
    while !data.is_empty() {
        if Instant::now() >= deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        match file.write(data) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(n) => data = &data[n..],
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                let timeout = deadline
                    .saturating_duration_since(Instant::now())
                    .try_into()
                    .unwrap();
                poll(&mut [PollFd::new(&file, PollFlags::OUT)], Some(&timeout))?;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_transfer_preserves_unicode_across_chunks() {
        let text = "a鼠🌌".repeat(100_000);
        let source = text.clone();
        let (reader, writer) = UnixStream::pair().unwrap();
        let send = thread::spawn(move || write_client(writer.into(), source.as_bytes()));
        assert_eq!(read_client(reader).unwrap(), text);
        send.join().unwrap().unwrap();
    }
}
