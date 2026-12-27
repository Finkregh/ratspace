//! Local aliases are cheap to list. Contact a machine only when selected.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeMap, process::Command};

pub fn machines() -> Result<Value> {
    let mut hosts = BTreeMap::new();
    if let Some(path) = dirs::home_dir()
        && let Ok(config) = std::fs::read_to_string(path.join(".ssh/config"))
    {
        for line in config.lines() {
            let mut fields = line
                .split('#')
                .next()
                .unwrap_or_default()
                .split_whitespace();
            if fields
                .next()
                .is_some_and(|s| s.eq_ignore_ascii_case("host"))
            {
                for alias in fields {
                    if alias != "local"
                        && format!("{alias}:test")
                            .parse::<ratspace_client::Target>()
                            .is_ok()
                    {
                        hosts.insert(alias.to_owned(), "ssh");
                    }
                }
            }
        }
    }
    #[cfg(feature = "p2p")]
    for name in crate::p2p::names()? {
        hosts.insert(name, "p2p");
    }
    Ok(Value::Array(
        hosts
            .into_iter()
            .map(|(name, transport)| json!({"host":name,"transport":transport}))
            .collect(),
    ))
}

pub fn sessions(host: &str) -> Result<Value> {
    let _: ratspace_client::Target = format!("{host}:test").parse()?;
    #[cfg(feature = "p2p")]
    if crate::p2p::paired(host)? {
        return Ok(crate::p2p::call(json!({"cmd":"sessions","host":host}))?.0);
    }
    let result = Command::new("ssh")
        .args([
            "-T",
            "-o",
            "BatchMode=yes",
            "-o",
            "ConnectTimeout=10",
            "--",
            host,
            "ratspace",
            "--json",
            "session",
            "list",
        ])
        .output()?;
    ensure!(
        result.status.success(),
        "Could not list sessions. Check SSH and install Ratspace on {host}"
    );
    let list: Vec<Value> =
        serde_json::from_slice(&result.stdout).context("invalid session list")?;
    Ok(Value::Array(
        list.into_iter()
            .filter_map(|s| {
                s["name"]
                    .as_str()?
                    .parse::<super::Name>()
                    .ok()
                    .map(|n| json!(n))
            })
            .collect(),
    ))
}
