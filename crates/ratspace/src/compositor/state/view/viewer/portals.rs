//! D-Bus starts file choosers outside the requesting app's process tree.
//! Publish the active TTY's Wayland socket, even for an already running host.
use std::{
    env, fs,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
};

use super::State;

impl State {
    pub(crate) fn activate_tty_portals(&self) {
        if self.tty_pointer.is_none() {
            return;
        }
        let Some(peer) = self.viewer.as_ref().and_then(|v| v.socket.peer_addr().ok()) else {
            return;
        };
        let Some(display) = peer.as_pathname().and_then(display_path) else {
            return;
        };

        // Service activation can take seconds. Serialize rapid session switches
        // off the render thread and skip any that have already been superseded.
        static LATEST: AtomicU64 = AtomicU64::new(0);
        static UPDATE: Mutex<()> = Mutex::new(());
        let ticket = LATEST.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = thread::Builder::new()
            .name("ratspace-portals".into())
            .spawn(move || {
                let _guard = UPDATE.lock().unwrap_or_else(|e| e.into_inner());
                if LATEST.load(Ordering::Relaxed) == ticket {
                    publish(&display);
                }
            });
    }
}

// The viewer socket follows session handoffs, including ones received by FD.
// The UI and Wayland sockets share the session's unique launch nonce.
fn display_path(peer: &Path) -> Option<PathBuf> {
    let nonce = peer.file_name()?.to_str()?.strip_prefix("ui-")?;
    Some(peer.with_file_name(format!("wl-{nonce}")))
}

fn publish(display: &Path) {
    let runtime = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let systemd = runtime
        .as_ref()
        .is_some_and(|p| p.join("systemd/private").exists());
    let mut command = Command::new("dbus-update-activation-environment");
    if env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
        let Some(bus) = runtime.map(|p| p.join("bus")).filter(|p| p.exists()) else {
            return;
        };
        command.env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", bus.display()),
        );
    }
    if systemd {
        command.arg("--systemd");
    }
    let status = command
        .env("WAYLAND_DISPLAY", display)
        .env("XDG_CURRENT_DESKTOP", "ratspace")
        .env("XDG_SESSION_TYPE", "wayland")
        .args(["WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "XDG_SESSION_TYPE"])
        .status();
    if !status.is_ok_and(|s| s.success()) {
        eprintln!("ratspace: could not publish the TTY display to D-Bus");
    } else if systemd {
        refresh_chooser(display);
    }
}

const GTK: &str = "xdg-desktop-portal-gtk.service";

fn refresh_chooser(display: &Path) {
    let Ok(result) = Command::new("systemctl")
        .args(["--user", "show", "-p", "ActiveState", "-p", "MainPID", GTK])
        .output()
    else {
        return;
    };
    let properties = String::from_utf8_lossy(&result.stdout);
    if properties.lines().any(|line| line == "ActiveState=failed") {
        // A missing display can exhaust systemd's service start limit.
        let _ = Command::new("systemctl")
            .args(["--user", "reset-failed", GTK])
            .output();
        let _ = Command::new("systemctl")
            .args(["--user", "--no-block", "start", GTK])
            .output();
    } else if let Some(pid) = properties
        .lines()
        .find_map(|line| line.strip_prefix("MainPID=")?.parse::<u32>().ok())
        && pid != 0
        && let Ok(environ) = fs::read(format!("/proc/{pid}/environ"))
        && needs_rebind(&environ, display)
    {
        // A detached Ratspace session still accepts Wayland connections.
        // Leave the portal frontend and unrelated desktop services alone.
        let _ = Command::new("systemctl")
            .args(["--user", "--no-block", "try-restart", GTK])
            .output();
    }
}

fn needs_rebind(environ: &[u8], display: &Path) -> bool {
    let mut vars = environ.split(|b| *b == 0);
    vars.clone().any(|v| v == b"XDG_CURRENT_DESKTOP=ratspace")
        && vars.any(|v| {
            v.strip_prefix(b"WAYLAND_DISPLAY=")
                .is_some_and(|old| old != display.as_os_str().as_bytes())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_rebind_a_chooser_from_another_ratspace_session() {
        let display = display_path(Path::new("/run/session/ui-123")).unwrap();
        assert_eq!(display, Path::new("/run/session/wl-123"));
        assert!(!needs_rebind(
            b"XDG_CURRENT_DESKTOP=ratspace\0WAYLAND_DISPLAY=/run/session/wl-123\0",
            &display
        ));
        assert!(needs_rebind(
            b"WAYLAND_DISPLAY=/run/other/wl-456\0XDG_CURRENT_DESKTOP=ratspace\0",
            &display
        ));
        assert!(!needs_rebind(
            b"XDG_CURRENT_DESKTOP=sway\0WAYLAND_DISPLAY=wayland-1\0",
            &display
        ));
    }
}
