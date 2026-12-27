//! One debounced worker per editor. Never walk the project on the UI thread.
use super::{EventSender, PathBuf, VecDeque, Wake, watch::Filter};
use std::{sync::mpsc, time::Duration};
type Query = (u64, PathBuf, String);
pub(super) type Tester = mpsc::Sender<Query>;

pub(super) fn start(events: EventSender<(u64, Wake)>) -> Tester {
    let (tx, rx) = mpsc::channel::<Query>();
    std::thread::spawn(move || {
        while let Ok(mut query) = rx.recv() {
            'latest: loop {
                while let Ok(next) = rx.recv_timeout(Duration::from_millis(120)) {
                    query = next;
                }
                let (generation, root, pattern) = &query;
                let filter = match Filter::new(pattern) {
                    Ok(filter) => filter,
                    Err(e) => {
                        events.send((*generation, Wake::Matches(Err(e.to_string()))));
                        break;
                    }
                };
                let mut matches = VecDeque::new();
                let walk = ignore::WalkBuilder::new(root)
                    .hidden(false)
                    .parents(false)
                    .require_git(false)
                    .git_global(false)
                    .git_exclude(false)
                    .filter_entry(|e| e.file_name() != ".git")
                    .build();
                for entry in walk.flatten() {
                    match rx.try_recv() {
                        Ok(next) => {
                            query = next;
                            continue 'latest;
                        }
                        Err(mpsc::TryRecvError::Disconnected) => return,
                        _ => {}
                    }
                    if entry.file_type().is_some_and(|t| t.is_file())
                        && let Ok(path) = entry.path().strip_prefix(root)
                        && filter.matches(path)
                    {
                        matches.push_back(path.to_string_lossy().replace(char::is_control, " "));
                        if matches.len() == 100 {
                            break;
                        }
                    }
                }
                matches.make_contiguous().sort();
                events.send((*generation, Wake::Matches(Ok(matches))));
                break;
            }
        }
    });
    tx
}
