//! Named components are resolved only against this machine's configuration.
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};

#[derive(Debug, Default, Deserialize, Clone)]
pub(crate) struct Components {
    #[serde(default)]
    pub remote_reads: Vec<RemoteRead>,
    #[serde(default)]
    pub registered: BTreeMap<String, Registration>,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum RemoteRead {
    GitStatus,
    ReadFile,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(crate) struct Registration {
    pub executable: String,
    #[serde(default)]
    pub placement: Placement,
}

#[derive(Debug, Default, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Placement {
    #[default]
    Local,
    Source,
}

fn valid(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

pub(crate) fn registered_id(name: &str) -> Option<&str> {
    name.strip_prefix('@').filter(|id| valid(id))
}

impl Components {
    pub(super) fn validate(&self) -> Result<()> {
        for (id, entry) in &self.registered {
            ensure!(valid(id), "invalid registered component ID {id:?}");
            ensure!(
                Path::new(&entry.executable).is_absolute()
                    && !entry.executable.chars().any(char::is_control),
                "component @{id} needs an absolute executable path"
            );
        }
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&Registration> {
        self.registered.get(registered_id(name)?)
    }

    pub fn allows_launch(&self, name: &str) -> bool {
        self.get(name)
            .is_some_and(|entry| entry.placement == Placement::Source)
    }

    pub fn catalog(&self) -> Vec<serde_json::Value> {
        let mut entries = crate::components::Builtin::catalog();
        for (id, entry) in &self.registered {
            let description = match entry.placement {
                Placement::Source => "Runs on the source machine",
                Placement::Local => "Runs on this machine",
            };
            entries.push(serde_json::json!({"name":format!("@{id}"),"description":description}));
        }
        entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_source_registrations_are_remotely_runnable() {
        let config: Components = toml::from_str(
            r#"
            [registered.private]
            executable = "/path/to/private"
            [registered.git-panel]
            executable = "/path/to/panel"
            placement = "source"
        "#,
        )
        .unwrap();
        config.validate().unwrap();
        assert!(config.allows_launch("@git-panel"));
        for name in [
            "@private",
            "@missing",
            "git-panel",
            "/path/to/panel",
            "@../git-panel",
            "@",
        ] {
            assert!(!config.allows_launch(name));
        }
    }
}
