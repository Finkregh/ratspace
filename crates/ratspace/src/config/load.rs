use std::{env, fs, io::ErrorKind, path::PathBuf};

use anyhow::{Context, Result};
use toml::{Table, Value};

use super::Config;

const DEFAULT_CONFIG: &str = include_str!("../../config/ratspace.toml");
const CONFIG_FILE: &str = "ratspace/ratspace.toml";

impl Config {
    /// Use the first config in XDG search order, with built-in defaults for missing settings.
    pub(crate) fn load() -> Result<Self> {
        let system = env::var_os("XDG_CONFIG_DIRS")
            .filter(|dirs| !dirs.is_empty())
            .unwrap_or_else(|| "/etc/xdg".into());
        Self::load_from(
            dirs::config_dir()
                .into_iter()
                .chain(env::split_paths(&system)),
        )
    }

    fn load_from(dirs: impl IntoIterator<Item = PathBuf>) -> Result<Self> {
        for dir in dirs.into_iter().filter(|dir| dir.is_absolute()) {
            let path = dir.join(CONFIG_FILE);
            let contents = match fs::read_to_string(&path) {
                Ok(contents) => contents,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(error).with_context(|| format!("read {}", path.display()));
                }
            };
            let mut settings: Table =
                toml::from_str(DEFAULT_CONFIG).context("parse built-in config")?;
            let overrides =
                toml::from_str(&contents).with_context(|| format!("parse {}", path.display()))?;
            apply_overrides(&mut settings, overrides);
            return settings
                .try_into()
                .with_context(|| format!("parse {}", path.display()));
        }
        toml::from_str(DEFAULT_CONFIG).context("parse built-in config")
    }
}

/// Merge sections recursively, but replace lists such as key bindings as a unit.
fn apply_overrides(settings: &mut Table, overrides: Table) {
    for (key, value) in overrides {
        match (settings.get_mut(&key), value) {
            (Some(Value::Table(section)), Value::Table(changes)) => {
                apply_overrides(section, changes)
            }
            (_, value) => {
                settings.insert(key, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_config_overrides_only_the_settings_it_contains() {
        let root = tempfile::tempdir().unwrap();
        let user = root.path().join("user");
        let system = root.path().join("system");
        let load = || Config::load_from([user.clone(), system.clone()]).unwrap();
        let defaults = load();
        fs::create_dir_all(system.join("ratspace")).unwrap();
        fs::write(system.join(CONFIG_FILE), "[font]\nsize = 19.0").unwrap();
        assert_eq!(load().font.size, 19.0);

        fs::create_dir_all(user.join("ratspace")).unwrap();
        fs::write(
            user.join(CONFIG_FILE),
            r#"
                [bindings.multiplexer]
                leader = "super"
                [bindings.space]
                keys = []
            "#,
        )
        .unwrap();
        let config = load();
        assert_eq!(config.font.size, defaults.font.size);
        assert_eq!(config.bindings.multiplexer.leader, "super");
        assert_eq!(
            config.bindings.multiplexer.keys.len(),
            defaults.bindings.multiplexer.keys.len()
        );
        assert!(config.bindings.space.keys.is_empty());
    }

    #[test]
    fn clipboard_history_defaults_to_100_entries_and_can_be_disabled() {
        let root = tempfile::tempdir().unwrap();
        let load = || Config::load_from([root.path().to_owned()]).unwrap();
        assert_eq!(load().clipboard.history_entries, 100);
        fs::create_dir_all(root.path().join("ratspace")).unwrap();
        fs::write(
            root.path().join(CONFIG_FILE),
            "[clipboard]\nhistory_entries = 0",
        )
        .unwrap();
        assert_eq!(load().clipboard.history_entries, 0);
    }

    #[test]
    fn clipboard_history_over_the_limit_is_an_error() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(CONFIG_FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let load = |entries: usize| {
            fs::write(&path, format!("clipboard.history_entries = {entries}")).unwrap();
            Config::load_from([root.path().to_owned()])
        };
        assert_eq!(load(1000).unwrap().clipboard.history_entries, 1000);
        let error = format!("{:#}", load(1001).unwrap_err());
        assert!(error.contains(path.to_str().unwrap()));
        assert!(error.contains("history_entries"));
        assert!(error.contains("must be between 0 and 1000, got 1001"));
    }

    #[test]
    fn invalid_config_reports_its_path_instead_of_falling_back() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(CONFIG_FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        for contents in ["[font", "font.size = false"] {
            fs::write(&path, contents).unwrap();
            let error = Config::load_from([root.path().to_owned()]).unwrap_err();
            assert!(error.to_string().contains(path.to_str().unwrap()));
        }
    }
}
