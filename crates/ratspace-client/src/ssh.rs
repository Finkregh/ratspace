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

/// Non-interactive OpenSSH transport. The remote shell joins all trailing arguments.
pub fn ssh_command(host: &str) -> Result<Command> {
    ensure!(valid_host(host), "invalid SSH host");
    let mut command = Command::new("ssh");
    command.args([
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
        host,
    ]);
    Ok(command)
}

/// A non-interactive SSH shell often skips the user's PATH setup. Keep system
/// commands first, then check both user installation locations. The marker
/// distinguishes a missing executable from a failed login or broken binary.
pub const SSH_RATSPACE: &str = r#"sh -c 'PATH="$PATH:$HOME/.local/bin:$HOME/.cargo/bin"
if ! command -v ratspace >/dev/null; then
    echo RATSPACE_MISSING >&2
    exit 127
fi
exec ratspace "$@"' ratspace"#;

pub fn ssh(target: &Target) -> Result<UnixStream> {
    // OpenSSH joins the remote command into a shell string. Validate even
    // manually constructed targets and keep all other data on the stream.
    let safe: Target = format!("{}:{}", target.host, target.session).parse()?;
    let (client, child) = UnixStream::pair()?;
    let mut process = ssh_command(&safe.host)?
        .args([SSH_RATSPACE, "bridge", &safe.session])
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
