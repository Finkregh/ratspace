//! Clipboard history storage and limits.
use rusqlite::{Connection, OptionalExtension, Result, TransactionBehavior, params};
use std::sync::Arc;

const MAX_TOTAL_BYTES: usize = 16 * 1024 * 1024;
const MAX_PREVIEW_BYTES: usize = 1024;

const CREATE_ENTRIES: &str = "
    CREATE TABLE entries (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        text TEXT NOT NULL,
        lines INTEGER NOT NULL,
        position INTEGER NOT NULL
    )";

const MOVE_TO_TOP: &str = "
    UPDATE entries SET position = (SELECT max(position) + 1 FROM entries)
    WHERE text = ?1";

const INSERT_AT_TOP: &str = "
    INSERT INTO entries (text, lines, position)
    SELECT ?1, ?2, coalesce(max(position), 0) + 1 FROM entries";

const EVICT_OLDEST: &str = "
    DELETE FROM entries WHERE id IN (
        SELECT id FROM (
            SELECT
                id,
                row_number() OVER newest AS entry_count,
                sum(octet_length(text)) OVER newest AS total_bytes
            FROM entries
            WINDOW newest AS (ORDER BY position DESC)
        )
        WHERE entry_count > ?1 OR total_bytes > ?2
    )";

const LIST_NEWEST: &str = "
    SELECT id, substr(CAST(text AS BLOB), 1, ?1), lines FROM entries
    ORDER BY position DESC";

pub(super) struct Preview {
    pub(super) id: i64,
    pub(super) text: String,
    pub(super) lines: i64,
}

pub(super) struct History {
    database: Connection,
    max_entries: usize,
}

impl History {
    pub(super) fn in_memory(max_entries: usize) -> Result<Self> {
        let database = Connection::open_in_memory()?;
        database.execute_batch(CREATE_ENTRIES)?;

        Ok(Self {
            database,
            max_entries,
        })
    }

    pub(super) fn record(&mut self, text: &str) -> Result<()> {
        if text.trim().is_empty() || text.len() > MAX_TOTAL_BYTES {
            return Ok(());
        }

        let transaction = self
            .database
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let already_recorded = transaction.execute(MOVE_TO_TOP, [text])? > 0;

        if !already_recorded {
            transaction.execute(INSERT_AT_TOP, params![text, text.lines().count() as i64])?;
            transaction.execute(
                EVICT_OLDEST,
                [self.max_entries as i64, MAX_TOTAL_BYTES as i64],
            )?;
        }

        transaction.commit()
    }

    pub(super) fn list(&self) -> Result<Vec<Preview>> {
        self.database
            .prepare(LIST_NEWEST)?
            .query_map([MAX_PREVIEW_BYTES as i64], |row| {
                let bytes: Vec<u8> = row.get(1)?;
                let text = bytes.utf8_chunks().next().map_or("", |chunk| chunk.valid());
                Ok(Preview {
                    id: row.get(0)?,
                    text: text.to_owned(),
                    lines: row.get(2)?,
                })
            })?
            .collect()
    }

    pub(super) fn get(&self, id: i64) -> Result<Option<Arc<str>>> {
        self.database
            .query_row("SELECT text FROM entries WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()
    }

    pub(super) fn delete(&mut self, id: i64) -> Result<bool> {
        let deleted = self
            .database
            .execute("DELETE FROM entries WHERE id = ?1", [id])?;
        Ok(deleted > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history_of(max_entries: usize, texts: &[&str]) -> History {
        let mut history = History::in_memory(max_entries).unwrap();
        for &text in texts {
            history.record(text).unwrap();
        }
        history
    }

    fn ids(history: &History) -> Vec<i64> {
        let previews = history.list().unwrap();
        previews.iter().map(|preview| preview.id).collect()
    }

    #[test]
    fn list_newest_first_without_blank_text() {
        let history = history_of(100, &["one", "", " \n\t", "two\nlines"]);
        let previews = history.list().unwrap();
        let previews: Vec<_> = previews
            .iter()
            .map(|preview| (preview.id, preview.text.as_str(), preview.lines))
            .collect();
        assert_eq!(previews, [(2, "two\nlines", 2), (1, "one", 1)]);
    }

    #[test]
    fn copying_again_moves_the_entry_up_and_keeps_its_id() {
        let history = history_of(100, &["one", "two", "three", "one"]);
        assert_eq!(ids(&history), [1, 3, 2]);
    }

    #[test]
    fn entry_limit_evicts_the_oldest() {
        let history = history_of(2, &["one", "two", "three"]);
        assert_eq!(ids(&history), [3, 2]);
        assert_eq!(history.get(1).unwrap(), None);
        assert_eq!(history.get(2).unwrap().as_deref(), Some("two"));
        assert!(ids(&history_of(0, &["one"])).is_empty());
    }

    #[test]
    fn byte_limit_evicts_the_oldest_but_skips_a_single_oversized_copy() {
        let half = MAX_TOTAL_BYTES / 2;
        let mut history = history_of(100, &["a".repeat(half).as_str(), &"b".repeat(half)]);
        assert_eq!(ids(&history), [2, 1]);
        history.record("c").unwrap();
        assert_eq!(ids(&history), [3, 2]);
        history.record(&"d".repeat(MAX_TOTAL_BYTES + 1)).unwrap();
        assert_eq!(ids(&history), [3, 2]);
    }

    #[test]
    fn preview_cuts_between_characters_but_get_returns_the_full_text() {
        let text = "€".repeat(MAX_PREVIEW_BYTES);
        let history = history_of(100, &[&text]);
        let previews = history.list().unwrap();
        let preview = previews.first().unwrap();
        assert_eq!(preview.text, "€".repeat(MAX_PREVIEW_BYTES / "€".len()));
        assert_eq!(
            history.get(preview.id).unwrap().as_deref(),
            Some(text.as_str())
        );
    }

    #[test]
    fn delete_removes_one_entry_without_reusing_its_id() {
        let mut history = history_of(100, &["one", "two"]);
        assert!(history.delete(2).unwrap());
        assert!(!history.delete(2).unwrap());
        assert_eq!(history.get(2).unwrap(), None);
        history.record("two").unwrap();
        assert_eq!(ids(&history), [3, 1]);
    }

    #[test]
    fn preview_continues_past_a_nul_byte() {
        let history = history_of(100, &["before\0after"]);
        assert_eq!(history.list().unwrap()[0].text, "before\0after");
    }
}
