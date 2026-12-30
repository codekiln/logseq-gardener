//! The order in which the Logseq app saves a garden's files when it first loads the garden,
//! which decides how it spells a page that no file holds.
//!
//! Logseq 0.10.15's app reads the files in the order `filter-files` gives
//! ([`crate::block_ids::read_order`]), parses each one against the database as it stood
//! before the current batch, and saves the batch after every 100th file and after each
//! whiteboard ([`parse-files-and-create-default-files-inner!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs#L174-L246)).
//! [`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306)
//! keeps the spelling of a page already in the database, so a page that an earlier batch
//! made keeps its spelling. Within one batch the database holds none of the batch's pages,
//! each file gives the page its own spelling, and the last file saved wins.
//!
//! So the file that spells a page is the first, in [`FirstLoad::spelling_order`], of the
//! files that refer to it: the earliest batch first, and within a batch the last file read.
//!
//! The batches count every file Logseq reads, not only the Markdown files `lsg` indexes:
//! `logseq/config.edn`, `custom.css`, whiteboards, Org files and files that hold only
//! whitespace each take a place ([`get-files`](https://github.com/logseq/logseq/blob/0.10.15/deps/common/src/logseq/common/graph.cljs)
//! and `remove-hidden-files` in `src/main/frontend/handler/repo.cljs`).

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::block_ids::read_order;
use crate::garden::{GardenDocument, hidden_path};
use unicode_normalization::UnicodeNormalization;

/// The number of files the app parses before it saves them.
const BATCH: usize = 100;

/// The extensions of the files Logseq's first load reads: those `get-files` lists that
/// `filter-files` keeps. Both compare the extension as written, so `.MD` is not among them.
const READ: [&str; 5] = ["org", "markdown", "md", "edn", "css"];

/// Where each file of a garden falls in the Logseq app's first load.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FirstLoad {
    /// Every file the app reads, as a path from the garden root with `/` separators, in read
    /// order.
    files: Vec<String>,
    /// The batch of each file in `files`.
    batches: Vec<usize>,
    /// The place of each path in `files`.
    places: HashMap<String, usize>,
}

/// A file's batch and its place among the files the app reads. A path the app did not read
/// takes the place it would have, just before the file that would follow it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Slot {
    batch: usize,
    /// Twice the place of a file the app read, plus one; twice the place of the file it
    /// would come before, for a path it did not read.
    place: usize,
}

impl FirstLoad {
    /// List the files Logseq's first load reads from the garden at `root`, leaving out those
    /// an entry of `hidden` (`:hidden` in `logseq/config.edn`) hides. An unreadable folder
    /// adds no file.
    pub fn read(root: &Path, hidden: &[String]) -> Self {
        let mut files = Vec::new();
        list(root, "", &mut files);
        files.retain(|path| !ignored(path) && !hidden_path(hidden, path));
        Self::from_paths(files)
    }

    /// The first load of a garden whose files are `paths`, each a path from the garden root
    /// with `/` separators.
    pub fn from_paths(paths: impl IntoIterator<Item = String>) -> Self {
        let mut files: Vec<String> = paths
            .into_iter()
            .map(|path| nfc(&path).into_owned())
            .collect();
        files.sort_by(|a, b| read_order(a, b).then_with(|| a.cmp(b)));
        files.dedup();
        let mut batches = Vec::with_capacity(files.len());
        let mut batch = 0;
        for (place, path) in files.iter().enumerate() {
            batches.push(batch);
            if whiteboard(path) || (place + 1) % BATCH == 0 {
                batch += 1;
            }
        }
        let places = files
            .iter()
            .enumerate()
            .map(|(place, path)| (path.clone(), place))
            .collect();
        Self {
            files,
            batches,
            places,
        }
    }

    fn slot(&self, path: &str) -> Slot {
        let path = &*nfc(path);
        if let Some(&place) = self.places.get(path) {
            return Slot {
                batch: self.batches[place],
                place: place * 2 + 1,
            };
        }
        let place = self.files.partition_point(|file| {
            read_order(file, path).then_with(|| file.as_str().cmp(path)) == Ordering::Less
        });
        let batch = match (
            self.batches.get(place),
            self.files.last(),
            self.batches.last(),
        ) {
            (Some(&batch), _, _) => batch,
            (None, Some(last), Some(&batch)) => {
                batch + usize::from(whiteboard(last) || self.files.len().is_multiple_of(BATCH))
            }
            _ => 0,
        };
        Slot {
            batch,
            place: place * 2,
        }
    }

    /// The batch of the file at `path` and its place in the order the app reads files, a
    /// path the app did not read taking the place it would have. Both are paths from the
    /// garden root with `/` separators. Compare two places only to order two files.
    pub(crate) fn position(&self, path: &str) -> (usize, usize) {
        let slot = self.slot(path);
        (slot.batch, slot.place)
    }

    /// Whether the app reads a file at `path`, a path from the garden root with `/`
    /// separators.
    pub fn reads(&self, path: &str) -> bool {
        self.places.contains_key(&*nfc(path))
    }

    /// Whether the file at `a` spells a page that both files refer to (`Less`), or the file
    /// at `b` does (`Greater`). The file in the earlier batch wins, and within a batch the
    /// file read last. Both are paths from the garden root with `/` separators.
    pub fn spelling_order(&self, a: &str, b: &str) -> Ordering {
        if a == b {
            return Ordering::Equal;
        }
        let (left, right) = (self.slot(a), self.slot(b));
        left.batch
            .cmp(&right.batch)
            .then_with(|| right.place.cmp(&left.place))
            .then_with(|| read_order(b, a))
            .then_with(|| b.cmp(a))
    }

    /// The indexes of `documents`, the first file to spell a page first, as
    /// [`Self::spelling_order`] ranks them.
    pub(crate) fn ranked<'d>(
        &self,
        documents: impl Iterator<Item = &'d GardenDocument>,
    ) -> Vec<usize> {
        let paths: Vec<String> = documents
            .map(|document| slash_path(&document.relative_path))
            .collect();
        let mut order: Vec<usize> = (0..paths.len()).collect();
        order.sort_by(|a, b| self.spelling_order(&paths[*a], &paths[*b]));
        order
    }
}

/// `path`, relative to the garden root, with `/` separators, as [`FirstLoad`] compares paths.
pub(crate) fn slash_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Logseq's `whiteboard?`: a `.edn` file beneath a `whiteboards/` folder.
fn whiteboard(path: &str) -> bool {
    path.contains("whiteboards/") && path.ends_with(".edn")
}

/// A path as Logseq reads it from the file system: in Unicode normalization form C
/// (`path-normalize` in `deps/graph-parser/src/logseq/graph_parser/util.cljs`).
fn nfc(path: &str) -> Cow<'_, str> {
    if path.is_ascii() {
        Cow::Borrowed(path)
    } else {
        Cow::Owned(path.nfc().collect())
    }
}

/// Whether the app leaves out the file or folder at `path`, a path from the garden root, by
/// `ignored-path?` in `deps/common/src/logseq/common/graph.cljs` or by the one in
/// `src/main/frontend/util/fs.cljs`, which `remove-ignore-files` in
/// `src/main/frontend/handler/web/nfs.cljs` applies when the app opens or re-indexes a
/// garden. A folder's path ends with `/`.
fn ignored(path: &str) -> bool {
    const NAMES: [&str; 6] = [
        ".",
        ".recycle",
        "node_modules",
        "logseq/bak",
        "logseq/version-files",
        "logseq/graphs-txid.edn",
    ];
    NAMES
        .iter()
        .any(|name| path.starts_with(name) || path.contains(&format!("{name}/")))
        || ["logseq/.recycle", "logseq/pages-metadata.edn"]
            .iter()
            .any(|prefix| path.starts_with(prefix))
        || path.contains(".git/")
}

/// Logseq's `readdir`: every file beneath the folder, leaving out each name that starts
/// with `.` and each symlink, with the extensions in [`READ`].
fn list(folder: &Path, relative: &str, files: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let child = if relative.is_empty() {
            name.to_owned()
        } else {
            format!("{relative}/{name}")
        };
        if kind.is_dir() {
            if !ignored(&format!("{child}/")) {
                list(&entry.path(), &child, files);
            }
        } else if !kind.is_symlink()
            && name
                .rsplit_once('.')
                .is_some_and(|(_, extension)| READ.contains(&extension))
        {
            files.push(child);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages(count: usize) -> Vec<String> {
        (0..count).map(|n| format!("pages/f{n:03}.md")).collect()
    }

    #[test]
    fn within_a_batch_the_last_file_spells_the_page() {
        let load = FirstLoad::from_paths(pages(3));
        assert_eq!(
            load.spelling_order("pages/f002.md", "pages/f000.md"),
            Ordering::Less
        );
    }

    #[test]
    fn an_earlier_batch_spells_the_page() {
        let mut paths = pages(150);
        paths.push("logseq/config.edn".into());
        let load = FirstLoad::from_paths(paths);
        // `logseq/config.edn` is read before the pages, so `f098.md` is the 100th file.
        assert_eq!(
            load.spelling_order("pages/f098.md", "pages/f099.md"),
            Ordering::Less
        );
        assert_eq!(
            load.spelling_order("pages/f098.md", "pages/f097.md"),
            Ordering::Less
        );
        assert_eq!(
            load.spelling_order("pages/f099.md", "pages/f100.md"),
            Ordering::Greater
        );
    }

    #[test]
    fn a_whiteboard_ends_a_batch() {
        let mut paths = pages(3);
        paths.push("whiteboards/board.edn".into());
        paths.push("journals/2024_01_01.md".into());
        let load = FirstLoad::from_paths(paths);
        // Journals, then the whiteboard, which ends the first batch, then the pages.
        assert_eq!(
            load.spelling_order("journals/2024_01_01.md", "pages/f002.md"),
            Ordering::Less
        );
    }

    #[test]
    fn a_path_the_load_left_out_takes_its_place() {
        let load = FirstLoad::from_paths(pages(3));
        assert_eq!(
            load.spelling_order("pages/f001x.md", "pages/f001.md"),
            Ordering::Less
        );
        assert_eq!(
            load.spelling_order("pages/f001x.md", "pages/f002.md"),
            Ordering::Greater
        );
        let empty = FirstLoad::default();
        assert_eq!(
            empty.spelling_order("pages/b.md", "pages/a.md"),
            Ordering::Less
        );
    }

    #[test]
    fn reads_the_files_logseq_reads() {
        let root = std::env::temp_dir().join(format!("gardener-first-load-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for path in [
            "logseq/config.edn",
            "logseq/custom.css",
            "logseq/bak/pages/old.md",
            "pages/a.md",
            "pages/b.org",
            "pages/c.MD",
            "pages/.hidden.md",
            "pages/notes.txt",
            "archive/old.md",
            "drafts/node_modules/x.md",
            "node_modules/y.md",
            "pages/Mr./z.md",
        ] {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "- x\n").unwrap();
        }
        let load = FirstLoad::read(&root, &["/archive".to_owned()]);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            load.files,
            [
                "logseq/config.edn",
                "logseq/custom.css",
                "pages/a.md",
                "pages/b.org"
            ]
        );
    }
}
