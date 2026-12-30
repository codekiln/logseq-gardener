//! A file watcher that looks at the garden's files on a timer, for macOS.
//!
//! `lsg` builds without notify's FSEvents backend, whose Apple framework bindings publish no
//! license text, so on macOS `lsg lsp` and `lsg preview` look for changes on a timer.
//! notify's own `PollWatcher` keeps a file's modification time in whole seconds and ignores
//! its size, so it misses a second save within the same second as the first (issue #1445).
//! [`PollWatcher`] compares the modification time to the precision the file system keeps,
//! nanoseconds on APFS, together with the file's size and, on Unix, its inode, which a save
//! that writes a new file and renames it over the old one changes.
//!
//! It reads only metadata, as notify's watcher does, so a poll costs one `stat` a file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use notify::event::{CreateKind, DataChange, ModifyKind, RemoveKind};
use notify::{Config, Event, EventHandler, EventKind, RecursiveMode, Watcher, WatcherKind};

/// How often to look when the [`Config`] names no interval; notify's own default.
const DEFAULT_INTERVAL: Duration = Duration::from_secs(30);

/// What the watcher remembers about a file or folder between polls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    modified: Option<SystemTime>,
    len: u64,
    inode: u64,
    folder: bool,
}

impl Stamp {
    fn of(metadata: &Metadata) -> Self {
        #[cfg(unix)]
        let inode = std::os::unix::fs::MetadataExt::ino(metadata);
        #[cfg(not(unix))]
        let inode = 0;
        Self {
            modified: metadata.modified().ok(),
            len: metadata.len(),
            inode,
            folder: metadata.is_dir(),
        }
    }
}

struct State {
    handler: Box<dyn EventHandler>,
    roots: BTreeMap<PathBuf, RecursiveMode>,
    seen: BTreeMap<PathBuf, Stamp>,
}

struct Shared {
    state: Mutex<State>,
    stop: Mutex<bool>,
    wake: Condvar,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        // A handler that panicked leaves the data whole, so keep watching.
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Watches folders by comparing each file's modification time, size and inode on a timer.
/// The timer stops when the watcher drops.
pub struct PollWatcher {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl PollWatcher {
    /// Look at every watched folder now and send an event for each change since the last look.
    fn poll(shared: &Shared) {
        let mut state = shared.state();
        let now = scan_all(&state.roots);
        let events = differences(&state.seen, &now);
        state.seen = now;
        for event in events {
            state.handler.handle_event(Ok(event));
        }
    }
}

impl Watcher for PollWatcher {
    fn new<F: EventHandler>(event_handler: F, config: Config) -> notify::Result<Self> {
        let interval = config.poll_interval().unwrap_or(DEFAULT_INTERVAL);
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                handler: Box::new(event_handler),
                roots: BTreeMap::new(),
                seen: BTreeMap::new(),
            }),
            stop: Mutex::new(false),
            wake: Condvar::new(),
        });
        let thread = std::thread::Builder::new()
            .name("lsg poll watcher".to_owned())
            .spawn({
                let shared = Arc::clone(&shared);
                move || {
                    loop {
                        let stop = shared.stop.lock().unwrap_or_else(|p| p.into_inner());
                        let (stop, _) = shared
                            .wake
                            .wait_timeout_while(stop, interval, |stop| !*stop)
                            .unwrap_or_else(|p| p.into_inner());
                        if *stop {
                            return;
                        }
                        drop(stop);
                        Self::poll(&shared);
                    }
                }
            })
            .map_err(notify::Error::io)?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    /// Remember what `path` holds now, without an event, and look for changes in it from the
    /// next poll on.
    fn watch(&mut self, path: &Path, recursive_mode: RecursiveMode) -> notify::Result<()> {
        if fs::metadata(path).is_err() {
            return Err(notify::Error::path_not_found().add_path(path.to_owned()));
        }
        let mut state = self.shared.state();
        let mut found = BTreeMap::new();
        scan(path, recursive_mode, &mut found);
        state.roots.insert(path.to_owned(), recursive_mode);
        state.seen.extend(found);
        Ok(())
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        let mut state = self.shared.state();
        if state.roots.remove(path).is_none() {
            return Err(notify::Error::watch_not_found().add_path(path.to_owned()));
        }
        // Forget what only that folder held.
        let kept = scan_all(&state.roots);
        state.seen.retain(|path, _| kept.contains_key(path));
        Ok(())
    }

    fn kind() -> WatcherKind {
        WatcherKind::PollWatcher
    }
}

impl Drop for PollWatcher {
    fn drop(&mut self) {
        *self.shared.stop.lock().unwrap_or_else(|p| p.into_inner()) = true;
        self.shared.wake.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn scan_all(roots: &BTreeMap<PathBuf, RecursiveMode>) -> BTreeMap<PathBuf, Stamp> {
    let mut found = BTreeMap::new();
    for (root, mode) in roots {
        scan(root, *mode, &mut found);
    }
    found
}

/// Add `root`, its entries, and with [`RecursiveMode::Recursive`] everything beneath it, to
/// `found`. Symbolic links are followed, and each folder is read once, so a link that points
/// back up the tree ends.
fn scan(root: &Path, mode: RecursiveMode, found: &mut BTreeMap<PathBuf, Stamp>) {
    let Ok(metadata) = fs::metadata(root) else {
        return;
    };
    found.insert(root.to_owned(), Stamp::of(&metadata));
    if !metadata.is_dir() {
        return;
    }
    let mut read = BTreeSet::new();
    let mut folders = vec![root.to_owned()];
    while let Some(folder) = folders.pop() {
        if let Ok(real) = fs::canonicalize(&folder)
            && !read.insert(real)
        {
            continue;
        }
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(metadata) = fs::metadata(&path) else {
                continue;
            };
            if metadata.is_dir() && mode == RecursiveMode::Recursive {
                folders.push(path.clone());
            }
            found.insert(path, Stamp::of(&metadata));
        }
    }
}

/// The events that turn `before` into `after`, in path order.
fn differences(before: &BTreeMap<PathBuf, Stamp>, after: &BTreeMap<PathBuf, Stamp>) -> Vec<Event> {
    let mut events = Vec::new();
    for (path, stamp) in after {
        let kind = match before.get(path) {
            None => EventKind::Create(if stamp.folder {
                CreateKind::Folder
            } else {
                CreateKind::File
            }),
            Some(old) if old != stamp => EventKind::Modify(ModifyKind::Data(DataChange::Any)),
            Some(_) => continue,
        };
        events.push(Event::new(kind).add_path(path.clone()));
    }
    for (path, stamp) in before {
        if !after.contains_key(path) {
            let kind = if stamp.folder {
                RemoveKind::Folder
            } else {
                RemoveKind::File
            };
            events.push(Event::new(EventKind::Remove(kind)).add_path(path.clone()));
        }
    }
    events
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::sync::mpsc::{Receiver, channel};
    use std::time::UNIX_EPOCH;

    use super::*;

    const INTERVAL: Duration = Duration::from_millis(50);

    fn folder(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("lsg-poll-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn start(root: &Path, mode: RecursiveMode) -> (PollWatcher, Receiver<Event>) {
        let (sender, events) = channel();
        let mut watcher = PollWatcher::new(
            move |event: notify::Result<Event>| {
                let _ = sender.send(event.unwrap());
            },
            Config::default().with_poll_interval(INTERVAL),
        )
        .unwrap();
        watcher.watch(root, mode).unwrap();
        (watcher, events)
    }

    /// Write `text` to `path` and date it `at`.
    fn save(path: &Path, text: &str, at: SystemTime) {
        fs::write(path, text).unwrap();
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(at)
            .unwrap();
    }

    /// The first event for `path` within a few polls.
    fn next_for(events: &Receiver<Event>, path: &Path) -> Option<EventKind> {
        let deadline = std::time::Instant::now() + INTERVAL * 20;
        while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
            match events.recv_timeout(left) {
                Ok(event) if event.paths.iter().any(|p| p == path) => return Some(event.kind),
                Ok(_) => {}
                Err(_) => return None,
            }
        }
        None
    }

    #[test]
    fn a_second_save_in_the_same_second_is_noticed() {
        let root = folder("same-second");
        let page = root.join("page.md");
        // A whole second, so both saves fall within it.
        let second = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        save(&page, "- first", second + Duration::from_millis(100));
        let (_watcher, events) = start(&root, RecursiveMode::Recursive);
        // The same length and the same second; only the time below a second differs.
        save(&page, "- again", second + Duration::from_millis(600));
        assert_eq!(
            next_for(&events, &page),
            Some(EventKind::Modify(ModifyKind::Data(DataChange::Any)))
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_save_with_the_same_time_and_a_new_length_is_noticed() {
        let root = folder("same-time");
        let page = root.join("page.md");
        let at = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        save(&page, "- first", at);
        let (_watcher, events) = start(&root, RecursiveMode::Recursive);
        save(&page, "- a longer second save", at);
        assert!(next_for(&events, &page).is_some());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn creates_and_removes_are_noticed_beneath_a_recursive_folder() {
        let root = folder("recursive");
        fs::create_dir(root.join("pages")).unwrap();
        let (_watcher, events) = start(&root, RecursiveMode::Recursive);
        let page = root.join("pages").join("new.md");
        fs::write(&page, "- new").unwrap();
        assert_eq!(
            next_for(&events, &page),
            Some(EventKind::Create(CreateKind::File))
        );
        fs::remove_file(&page).unwrap();
        assert_eq!(
            next_for(&events, &page),
            Some(EventKind::Remove(RemoveKind::File))
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_folder_watched_alone_leaves_out_its_subfolders() {
        let root = folder("non-recursive");
        fs::create_dir(root.join("deep")).unwrap();
        let (_watcher, events) = start(&root, RecursiveMode::NonRecursive);
        let deep = root.join("deep").join("page.md");
        let top = root.join("top.md");
        fs::write(&deep, "- deep").unwrap();
        fs::write(&top, "- top").unwrap();
        assert!(next_for(&events, &top).is_some());
        assert!(events.try_iter().all(|event| !event.paths.contains(&deep)));
        fs::remove_dir_all(root).unwrap();
    }
}
