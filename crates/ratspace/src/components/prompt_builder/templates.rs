//! Keep the draft only. Linked files, command output and agent input stay out of storage.
use anyhow::{Context, Result, ensure};
use std::{io::Read, path::PathBuf};

fn path() -> Result<PathBuf> {
    Ok(dirs::state_dir()
        .context("No state directory")?
        .join("ratspace/prompts.json"))
}

fn saved() -> Result<Vec<String>> {
    let path = path()?;
    if !path.try_exists()? {
        return Ok(Vec::new());
    }
    let file = std::fs::File::open(path)?;
    ensure!(file.metadata()?.is_file(), "Expected a templates file");
    let list: Vec<String> = serde_json::from_reader(file.take(300_000))?;
    ensure!(
        list.len() <= 32
            && list
                .iter()
                .all(|s| s.len() <= 4096 && !s.chars().any(|c| c.is_control() && c != '\n')),
        "Invalid saved template"
    );
    Ok(list)
}

pub(super) fn save(draft: &str) -> Result<()> {
    ensure!(!draft.trim().is_empty(), "Write a template first");
    let path = path()?;
    let dir = path.parent().unwrap();
    std::fs::create_dir_all(dir)?;
    let mut list = saved()?;
    list.retain(|t| t != draft);
    list.insert(0, draft.into());
    ensure!(list.len() <= 32, "Template limit reached");
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut file, &list)?;
    file.persist(path)?;
    Ok(())
}

pub(super) fn choices() -> Result<Vec<String>> {
    let mut list = saved()?;
    list.push("Fix these failures and rerun the tests.\n\n{{errors}}".into());
    list.push("Review this change against the failing tests.\n\n{{diff}}\n\n{{errors}}".into());
    list.push("Review this change.\n\n{{diff}}".into());
    list.push("Investigate the visual change in {{screenshot}}".into());
    Ok(list)
}
