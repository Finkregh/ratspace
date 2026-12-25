//! Resources shared by every process launched in a workspace.
use smithay::reexports::calloop::LoopSignal;
use std::{
    collections::HashMap,
    ffi::OsString,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
};

pub(crate) struct PaneHost {
    pub headless: bool,
    pub display: OsString,
    pub environment: HashMap<String, String>,
    pub signal: LoopSignal,
}

impl PaneHost {
    pub(super) fn set_pane_env(&self, command: &mut Command, id: super::PaneId) {
        command
            .envs(&self.environment)
            .env_remove("WAYLAND_SOCKET")
            .env("WAYLAND_DISPLAY", &self.display)
            .env("RATSPACE_PANE", id.external());
        if self.headless {
            command.env_remove("DISPLAY");
        }
    }

    /// Open with the desktop's handler, outside the shell and the compositor loop.
    pub fn open_web_link(&self, id: super::PaneId, link: &fux_vt::Hyperlink) {
        let mut command = Command::new("xdg-open");
        self.set_pane_env(&mut command, id);
        command
            .arg(link.uri())
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        if let Err(error) = std::thread::Builder::new()
            .name("ratspace-open".into())
            .spawn(move || match command.status() {
                Ok(status) if status.success() => {}
                Ok(status) => eprintln!("ratspace: xdg-open exited with {status}"),
                Err(error) => eprintln!("ratspace: run xdg-open: {error}"),
            })
        {
            eprintln!("ratspace: open link: {error}");
        }
    }

    pub fn output_channel<T>(&self, capacity: usize) -> (OutputSender<T>, Receiver<T>) {
        // Interactive outputs already drain their queues on the animation clock.
        OutputSender::channel(capacity, self.headless.then(|| self.signal.clone()))
    }
}

/// Bounded output with a wakeup for both data and EOF. Drop order matters here.
/// The queue must be disconnected before the final wakeup reaches the compositor.
pub(crate) struct OutputSender<T> {
    queue: SyncSender<T>,
    wake: WakeOnDrop,
}

impl<T> OutputSender<T> {
    pub fn channel(capacity: usize, signal: Option<LoopSignal>) -> (Self, Receiver<T>) {
        let (queue, receiver) = mpsc::sync_channel(capacity);
        (
            Self {
                queue,
                wake: WakeOnDrop(signal),
            },
            receiver,
        )
    }

    pub fn send(&self, value: T) -> Result<(), mpsc::SendError<T>> {
        self.queue.send(value)?;
        self.wake.notify();
        Ok(())
    }
}

struct WakeOnDrop(Option<LoopSignal>);

impl WakeOnDrop {
    fn notify(&self) {
        if let Some(signal) = &self.0 {
            signal.wakeup();
        }
    }
}

impl Drop for WakeOnDrop {
    fn drop(&mut self) {
        self.notify();
    }
}
