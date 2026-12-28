mod agent;
mod api;
mod components;
mod compositor;
mod config;
mod multiplexer;
mod notifications;
mod output;
#[cfg(feature = "p2p")]
mod p2p;
mod session;
mod terminal;
mod ui;

use clap::Parser;
use compositor::Compositor;
use config::Config;

fn main() -> anyhow::Result<()> {
    match std::env::args_os()
        .nth(1)
        .as_deref()
        .and_then(|s| s.to_str())
    {
        Some("__check-handoff-v1") => return compositor::state::upgrade::check(),
        Some("__adopt-handoff-v1") => return compositor::state::upgrade::adopt(),
        _ => {}
    }
    let cli = api::cli::Cli::parse();
    if cli.command.is_some() {
        if cli.tty || cli.headless {
            anyhow::bail!("output options cannot be used with a command");
        }
        return api::cli::run(cli);
    }
    if cli.socket.is_some() {
        anyhow::bail!("--socket requires a command");
    }
    if cli.headless {
        return Compositor::run_headless(
            &Config::load()?,
            session::Host {
                name: cli.session,
                size: cli.size,
                ..Default::default()
            },
            compositor::SessionStart::Foreground { json: cli.json },
        );
    }
    if cli.session.is_some() {
        anyhow::bail!(
            "use ratspace open NAME to start a session, or --session NAME with a command"
        );
    }
    if cli.json {
        anyhow::bail!("--json requires a command or --headless");
    }
    Compositor::attach(&Config::load()?, None, cli.tty || output::detect_tty())
}
