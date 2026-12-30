//! The journal files of a range of dates, which an editor searches when a reader searches
//! the text of one month, one year or any span of journals. Logseq 0.10.15 has no such
//! search.

use std::path::PathBuf;

use super::GardenIndex;
use crate::journals::JournalRange;

impl GardenIndex {
    /// The files of the journals whose date falls in `range`, newest first, relative to the
    /// garden root. Only documents the index reads as journals count, whatever the garden's
    /// `:journal/file-name-format` names them.
    pub fn journal_files(&self, range: JournalRange) -> Vec<PathBuf> {
        let mut journals: Vec<_> = self
            .documents()
            .filter_map(|document| {
                let date = document.journal?;
                range
                    .contains(date)
                    .then(|| (date, document.document.relative_path.clone()))
            })
            .collect();
        journals.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
        journals.into_iter().map(|(_, path)| path).collect()
    }
}
