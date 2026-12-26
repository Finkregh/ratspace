use crate::session::{Name, snapshots};
use anyhow::Result;
use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub(crate) enum Action {
    /// List this user's saved workflows.
    List,
    /// Save a set of panes from Space. Defaults to the active tab.
    Save {
        name: Name,
        #[arg(long, value_delimiter = ',')]
        panes: Vec<String>,
    },
    /// Launch a fresh copy in a new tab.
    Restore { name: Name },
    /// Copy an existing snapshot under a new name.
    Duplicate { name: Name, copy: Name },
    /// Import a shared JSON file without launching it.
    Import { file: PathBuf, name: Name },
    /// Write a shareable JSON file without overwriting anything.
    Export { name: Name, file: PathBuf },
    /// Delete a saved snapshot without closing any panes.
    Delete { name: Name },
}

impl Action {
    pub(super) fn local(self, json: bool) -> Result<()> {
        match self {
            Self::List => {
                let names = snapshots::list()?;
                if json {
                    println!("{}", serde_json::to_string(&names)?);
                } else {
                    for name in names {
                        println!("{name}");
                    }
                }
                return Ok(());
            }
            Self::Import { file, name } => snapshots::save(&name, &snapshots::read(&file)?)?,
            Self::Export { name, file } => snapshots::write(&file, &snapshots::load(&name)?)?,
            Self::Duplicate { name, copy } => snapshots::save(&copy, &snapshots::load(&name)?)?,
            Self::Delete { name } => snapshots::remove(&name)?,
            Self::Restore { .. } | Self::Save { .. } => unreachable!(),
        }
        if json {
            println!("true");
        }
        Ok(())
    }
}
