use std::{collections::VecDeque, sync::Arc};

const MAX_TOTAL_BYTES: usize = 16 * 1024 * 1024;
const MAX_PREVIEW_BYTES: usize = 1024;

struct Entry {
    id: u64,
    text: Arc<str>,
}

pub(super) struct Preview<'a> {
    pub(super) id: u64,
    pub(super) text: &'a str,
    pub(super) lines: usize,
}

pub(super) struct History {
    entries: VecDeque<Entry>,
    next_id: u64,
    max_entries: usize,
    total_bytes: usize,
}

impl History {
    pub(super) fn new(max_entries: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            next_id: 0,
            max_entries,
            total_bytes: 0,
        }
    }

    pub(super) fn record(&mut self, text: Arc<str>) {
        if text.trim().is_empty() || text.len() > MAX_TOTAL_BYTES {
            return;
        }

        let existing_index = self.entries.iter().position(|entry| entry.text == text);
        if let Some(entry) = existing_index.and_then(|index| self.entries.remove(index)) {
            self.entries.push_front(entry);
            return;
        }

        self.total_bytes += text.len();
        self.entries.push_front(Entry {
            id: self.next_id,
            text,
        });
        self.next_id += 1;
        self.evict_oldest();
    }

    pub(super) fn list(&self) -> impl Iterator<Item = Preview<'_>> {
        self.entries.iter().map(|entry| Preview {
            id: entry.id,
            text: &entry.text[..entry.text.floor_char_boundary(MAX_PREVIEW_BYTES)],
            lines: entry.text.lines().count(),
        })
    }

    pub(super) fn get(&self, id: u64) -> Option<Arc<str>> {
        self.entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.text.clone())
    }

    fn evict_oldest(&mut self) {
        while self.entries.len() > self.max_entries || self.total_bytes > MAX_TOTAL_BYTES {
            let Some(evicted) = self.entries.pop_back() else {
                break;
            };
            self.total_bytes -= evicted.text.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history_of(max_entries: usize, texts: &[&str]) -> History {
        let mut history = History::new(max_entries);
        for &text in texts {
            history.record(text.into());
        }
        history
    }

    fn ids(history: &History) -> Vec<u64> {
        history.list().map(|preview| preview.id).collect()
    }

    #[test]
    fn list_newest_first_without_blank_text() {
        let history = history_of(100, &["one", "", " \n\t", "two\nlines"]);
        let previews: Vec<_> = history
            .list()
            .map(|preview| (preview.id, preview.text, preview.lines))
            .collect();
        assert_eq!(previews, [(1, "two\nlines", 2), (0, "one", 1)]);
    }

    #[test]
    fn copying_again_moves_the_entry_up_and_keeps_its_id() {
        let history = history_of(100, &["one", "two", "three", "one"]);
        assert_eq!(ids(&history), [0, 2, 1]);
    }

    #[test]
    fn entry_limit_evicts_the_oldest() {
        let history = history_of(2, &["one", "two", "three"]);
        assert_eq!(ids(&history), [2, 1]);
        assert_eq!(history.get(0), None);
        assert_eq!(history.get(1).as_deref(), Some("two"));
        assert!(ids(&history_of(0, &["one"])).is_empty());
    }

    #[test]
    fn byte_limit_evicts_the_oldest_but_skips_a_single_oversized_copy() {
        let half = MAX_TOTAL_BYTES / 2;
        let mut history = history_of(100, &["a".repeat(half).as_str(), &"b".repeat(half)]);
        assert_eq!(ids(&history), [1, 0]);
        history.record("c".into());
        assert_eq!(ids(&history), [2, 1]);
        history.record("d".repeat(MAX_TOTAL_BYTES + 1).into());
        assert_eq!(ids(&history), [2, 1]);
    }

    #[test]
    fn preview_cuts_between_characters_but_get_returns_the_full_text() {
        let text = "€".repeat(MAX_PREVIEW_BYTES);
        let history = history_of(100, &[&text]);
        let preview = history.list().next().unwrap();
        assert_eq!(preview.text, "€".repeat(MAX_PREVIEW_BYTES / "€".len()));
        assert_eq!(history.get(preview.id).as_deref(), Some(text.as_str()));
    }
}
