//! Start the same binary as an independent compositor. No broker stays around.
use std::{
    io::{BufRead, BufReader, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use smithay::reexports::rustix::process::setsid;

use super::{Info, Name, registry};
use crate::{
    compositor::{Compositor, SessionStart},
    config::Config,
    output::headless::VirtualSize,
};

const START_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(clap::Args, Default)]
pub(crate) struct Host {
    pub name: Option<Name>,
    #[arg(long)]
    pub size: Option<VirtualSize>,
    #[arg(long)]
    pub create: bool,
    #[arg(long)]
    pub splash: bool,
}

impl Host {
    pub fn launch(self) -> Result<Info> {
        let Self {
            name,
            size,
            create,
            splash,
        } = self;
        let deadline = Instant::now() + START_TIMEOUT;
        if let Some(name) = &name
            && let Some(info) = registry::lookup(name)?
        {
            ensure!(!create, "session '{name}' is already running");
            return Ok(info);
        }

        let executable = std::env::current_exe()?;
        // A user scope leaves the login session's cgroup, retaining the caller's
        // environment and working directory. Standalone systems only need setsid.
        let mut command = if dirs::runtime_dir().is_some_and(|p| p.join("systemd/private").exists())
            && std::path::Path::new("/usr/bin/systemd-run").exists()
        {
            let mut scope = Command::new("/usr/bin/systemd-run");
            scope
                .args(["--user", "--scope", "--quiet", "--collect", "--"])
                .arg(&executable);
            scope
        } else {
            Command::new(&executable)
        };

        let (reader, writer) = UnixStream::pair()?;
        reader.set_read_timeout(Some(START_TIMEOUT))?;
        command.arg("host");
        if let Some(name) = &name {
            command.arg(name.as_str());
        }
        if splash {
            command.arg("--splash");
        }
        if let Some(size) = size {
            command
                .arg("--size")
                .arg(format!("{}x{}", size.width, size.height));
        }
        if create {
            command.arg("--create");
        }
        command
            .env_remove("RATSPACE_SESSION")
            .env_remove("RATSPACE_SOCKET")
            .env_remove("RATSPACE_PANE")
            .stdin(Stdio::null())
            .stdout(Stdio::from(OwnedFd::from(writer)))
            .stderr(Stdio::null());
        let mut child = command.spawn().context("start Ratspace session host")?;
        drop(command);
        let mut line = String::new();
        if let Err(error) = BufReader::new(reader).read_line(&mut line) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error).context("waiting for session startup");
        }
        if line.is_empty() {
            let status = child.wait()?;
            bail!("session host exited before startup ({status}), try ratspace --headless");
        }
        let reply: serde_json::Value =
            serde_json::from_str(&line).context("invalid startup reply")?;
        if let Some(error) = reply["error"].as_str() {
            let _ = child.wait();
            // Another open can win the lease between our lookup and exec.
            if !create
                && let Some(name) = &name
                && let Some(info) = registry::wait_ready(name, deadline)?
            {
                return Ok(info);
            }
            bail!("{error}");
        }
        Ok(serde_json::from_value(reply)?)
    }

    /// Runs only in the new process. The one-line startup reply never shares
    /// descriptors with the launching terminal, including its redirected stderr.
    pub fn run(self) -> Result<()> {
        let run = || -> Result<()> {
            setsid().context("detach from the launching terminal")?;
            Compositor::run_headless(&Config::load()?, self, SessionStart::Background)
        };
        if let Err(error) = run() {
            let _ = writeln!(
                std::io::stdout(),
                "{}",
                serde_json::json!({"error":format!("{error:#}")})
            );
            return Err(error);
        }
        Ok(())
    }
}
