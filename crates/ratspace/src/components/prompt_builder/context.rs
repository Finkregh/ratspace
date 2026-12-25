//! Read a bounded snapshot only when the user asks to review the prompt.
use super::{Source, workspace};
use anyhow::{Result, ensure};
use rustix::fs::{Mode, OFlags, open};
use serde_json::json;
use std::{fs::File, io::Read, path::Path};

fn excerpt(text: &str, tail: bool) -> String {
    const LIMIT: usize = 1500;
    let clean: String = text
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .collect();
    if clean.len() <= LIMIT {
        return clean;
    }
    if tail {
        format!(
            "…{}",
            &clean[clean.ceil_char_boundary(clean.len() - LIMIT)..]
        )
    } else {
        format!("{}…", &clean[..clean.floor_char_boundary(LIMIT)])
    }
}

fn file_text(path: &Path) -> Result<String> {
    ensure!(path.is_absolute(), "Expected an absolute file path");
    let file = File::from(open(
        path,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
        Mode::empty(),
    )?);
    ensure!(file.metadata()?.is_file(), "Select a regular file");
    let mut bytes = Vec::new();
    file.take(1504).read_to_end(&mut bytes)?;
    ensure!(!bytes.contains(&0), "Select a text file");
    Ok(excerpt(
        &String::from_utf8_lossy(&bytes).replace('\t', "    "),
        false,
    ))
}

pub(super) fn compose(draft: &str, sources: &[Source]) -> Result<String> {
    ensure!(!draft.trim().is_empty(), "Describe your task first");
    let mut text = draft.trim().to_owned();
    for source in sources {
        match source {
            Source::File(path) => text.push_str(&format!(
                "\n\nFile: {path}\n{}",
                file_text(Path::new(path))?
            )),
            Source::Image(path) => {
                let image = Path::new(path);
                ensure!(
                    image.is_absolute() && image.is_file(),
                    "Screenshot unavailable"
                );
                text.push_str(&format!("\n\nScreenshot: {path}"));
            }
            Source::Terminal(id) => {
                let capture = workspace::call("pane.capture", &json!({"id":id}))?;
                let output = capture["text"].as_str().unwrap_or_default().trim();
                if !output.is_empty() {
                    text.push_str(&format!("\n\nTerminal {id}:\n{}", excerpt(output, true)));
                }
            }
        }
        ensure!(text.len() <= 8192, "Too much context. Disconnect a source");
    }
    ensure!(
        !text.chars().any(|c| c.is_control() && c != '\n'),
        "Unsupported control character"
    );
    ensure!(
        serde_json::to_string(&text)?.len() <= 8192,
        "Prompt exceeds 8 KiB. Shorten it or disconnect a source"
    );
    Ok(text)
}

#[test]
fn context_is_bounded_and_does_not_follow_links() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("hello.rs");
    std::fs::write(&file, "🐀".repeat(900)).unwrap();
    let source = Source::File(file.display().to_string());
    let text = compose("Review", &[source]).unwrap();
    assert!(text.ends_with("🐀…") && text.len() < 1700);
    let link = dir.path().join("alias");
    std::os::unix::fs::symlink(&file, &link).unwrap();
    assert!(file_text(&link).is_err());
    assert!(excerpt(&format!("{}end", "🐀".repeat(900)), true).ends_with("end"));
}
