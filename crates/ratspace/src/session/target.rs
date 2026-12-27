//! Pin a session action to one specific host or checkpoint, even if a name is reused.
use super::{Info, Name, store};
use anyhow::{Context, Result};
use ratspace_component::workspace::request;
use serde_json::json;
use std::{fs, os::unix::net::UnixStream};

pub(crate) enum Target {
    Live(Info),
    Saved(Name, fs::Metadata),
}

impl Target {
    pub fn find(name: Name) -> Result<Self> {
        if let Some(info) = super::lookup(&name)? {
            return Ok(Self::Live(info));
        }
        Self::saved(name)
    }

    pub(super) fn saved(name: Name) -> Result<Self> {
        let file =
            store::identify(&name).with_context(|| format!("no saved session named '{name}'"))?;
        Ok(Self::Saved(name, file))
    }

    pub fn rename(&self, new_name: &Name) -> Result<()> {
        match self {
            Self::Saved(name, file) => store::rename_saved(name, new_name, file),
            Self::Live(info) => {
                request(
                    UnixStream::connect(&info.socket).context("Session unavailable, try again")?,
                    "session.rename",
                    &json!({"name": info.name, "new_name": new_name}),
                )?;
                Ok(())
            }
        }
    }

    pub fn delete(self) -> Result<()> {
        match self {
            Self::Saved(name, file) => store::remove(&name, Some(&file)),
            Self::Live(info) => {
                // Each new host gets a fresh socket, even when reusing the name.
                request(
                    UnixStream::connect(&info.socket).context("Session unavailable, try again")?,
                    "session.delete",
                    &json!({"name": info.name, "attached": info.attached}),
                )?;
                Ok(())
            }
        }
    }
}
