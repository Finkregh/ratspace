//! Text art shared with the interactive notification examples.
use super::Notification;
use ratatui::style::Color;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub const COLS: u16 = 7;
pub const ROWS: u16 = 3;
pub const FRAMES: usize = 16;

#[derive(Deserialize)]
pub struct Sprite {
    color: [u8; 3],
    pub frames: [[String; ROWS as usize]; FRAMES],
}

static SKY: LazyLock<FxHashMap<Kind, Sprite>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("sky.json")).expect("invalid notification artwork")
});

// The most important visible message sets the group's symbol.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Message,
    Success,
    Warning,
    Alert,
}

impl Kind {
    pub fn sprite(self) -> &'static Sprite {
        &SKY[&self]
    }

    pub fn color(self) -> Color {
        let [r, g, b] = self.sprite().color;
        Color::Rgb(r, g, b)
    }

    /// Presentation only. Never change the sender's urgency or expiry policy.
    pub fn classify(message: &Notification, category: &str) -> Self {
        if message.urgent {
            return Self::Alert;
        }
        match category.rsplit('.').next() {
            Some("error" | "failed" | "critical") => return Self::Alert,
            Some("warning") => return Self::Warning,
            Some("complete" | "success") => return Self::Success,
            _ => {}
        }
        if category.starts_with("im.") || category.starts_with("email.") {
            return Self::Message;
        }
        let mut kind = Self::Message;
        for text in [&message.summary, &message.body] {
            let lower = text.to_ascii_lowercase();
            let mut previous = "";
            for word in lower
                .split(|c: char| !c.is_alphanumeric())
                .filter(|s| !s.is_empty())
            {
                if !matches!(previous, "0" | "no" | "without" | "not") {
                    kind = kind.max(match word {
                        "priority" if previous == "high" => Self::Alert,
                        "error" | "errors" | "failed" | "failure" | "failures" | "fatal"
                        | "critical" | "crashed" | "urgent" => Self::Alert,
                        "warning" | "warnings" | "attention" => Self::Warning,
                        "passed" | "success" | "successful" | "successfully" | "succeeded"
                        | "completed" | "complete" => Self::Success,
                        _ => Self::Message,
                    });
                }
                previous = word;
            }
        }
        kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Kind::*;

    #[test]
    fn urgency_and_category_take_precedence_over_text() {
        let classify = |urgent, category, body: &str| {
            Kind::classify(
                &Notification {
                    urgent,
                    body: body.into(),
                    ..Default::default()
                },
                category,
            )
        };
        assert_eq!(classify(true, "transfer.complete", "Success"), Alert);
        assert_eq!(classify(false, "transfer.error", "Retry"), Alert);
        assert_eq!(classify(false, "transfer.complete", "Done"), Success);
        assert_eq!(classify(false, "im.received", "I fixed the error"), Message);
        assert_eq!(classify(false, "", "28 passed, 0 failed"), Success);
        assert_eq!(classify(false, "", "2 passed, 1 failed"), Alert);
        assert_eq!(classify(false, "", "Warning: low battery"), Warning);
        assert_eq!(classify(false, "", "No errors found"), Message);
        assert_eq!(classify(false, "", "New message"), Message);
        assert_eq!(classify(false, "", "High priority"), Alert);
    }

    #[test]
    fn sprites_loop_and_fit_the_reserved_cells() {
        for kind in [Message, Success, Warning, Alert] {
            let frames = &kind.sprite().frames;
            assert_eq!(frames.first(), frames.last());
            assert!(frames.iter().any(|frame| frame != &frames[0]));
            for row in frames.iter().flatten() {
                assert_eq!(
                    ratatui::text::Line::from(row.as_str()).width(),
                    usize::from(COLS)
                );
            }
        }
    }
}
