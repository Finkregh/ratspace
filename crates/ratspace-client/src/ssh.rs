//! OpenSSH owns authentication, host verification and SSH config resolution.
use anyhow::{Context, Result, ensure};
use std::{
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::Command,
    str::FromStr,
    thread,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub session: String,
}

pub fn valid_host(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-@".contains(&b))
}

impl FromStr for Target {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let (host, name) = s.split_once(':').context("expected HOST:SESSION")?;
        ensure!(
            valid_host(host),
            "invalid host. Use an SSH config alias for custom addresses"
        );
        ensure!(
            name.len() <= 32
                && name.starts_with(|c: char| c.is_ascii_alphanumeric())
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
            "invalid session name"
        );
        Ok(Self {
            host: host.to_string(),
            session: name.to_string(),
        })
    }
}

pub fn ssh(target: &Target) -> Result<UnixStream> {
    // OpenSSH joins the remote command into a shell string. Validate even
    // manually constructed targets and keep all other data on the stream.
    let safe: Target = format!("{}:{}", target.host, target.session).parse()?;
    let (client, child) = UnixStream::pair()?;
    let mut process = Command::new("ssh")
        .args([
            "-T",
            "-o",
            "BatchMode=yes",
            "-o",
            "ConnectTimeout=10",
            "-o",
            "ServerAliveInterval=10",
            "-o",
            "ServerAliveCountMax=3",
            "--",
            &safe.host,
            "ratspace",
            "bridge",
            &safe.session,
        ])
        .stdin(OwnedFd::from(child.try_clone()?))
        .stdout(OwnedFd::from(child))
        .spawn()
        .context("start OpenSSH")?;
    thread::spawn(move || {
        let _ = process.wait();
    });
    Ok(client)
}

#[test]
fn accepts_ssh_aliases_without_allowing_shell_or_option_injection() {
    for s in ["bee:work", "orhun@bee.local:x-2"] {
        assert!(s.parse::<Target>().is_ok())
    }
    for s in [
        "-V:x",
        "bee:--tty",
        "bee:x;ls",
        "bee:$(id)",
        "a b:x",
        "bee:x:y",
        "bee:",
        "bee:..",
    ] {
        assert!(s.parse::<Target>().is_err(), "{s}")
    }
}
