//! The pages a document links that have no file, and the file Logseq would create for each.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{GardenIndex, OccurrenceKind, PageId, SourceRange, Target};
use crate::journals::JournalDate;

/// The text of a new page's file: one empty bullet, as Logseq saves an empty block. Logseq
/// reads no page from an empty file.
pub const NEW_PAGE_TEXT: &str = "-";

/// A page that a document names and that has no file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPage {
    /// The page's name as the document writes it, or the journal's title in the garden's
    /// `:journal/page-title-format` for a name that spells a date.
    pub name: String,
    /// The file Logseq would create for the page, relative to the garden root.
    pub path: PathBuf,
    /// The journal's date, when the page is a journal.
    pub journal: Option<JournalDate>,
}

impl GardenIndex {
    /// The pages without a file that a document names inside `range`, in source order, each
    /// once under the name written first. A page link, tag, page embed or page name in a property value names a page
    /// when it touches the range, also at the range's ends. A page gets no entry when the
    /// index holds a document at the path Logseq would create, such as a file whose
    /// `title::` gives it another name, or when its name makes no file name.
    pub fn new_pages(&self, path: &Path, range: SourceRange) -> Vec<NewPage> {
        let Some(document) = self.documents.get(path) else {
            return Vec::new();
        };
        let mut seen = BTreeSet::new();
        document
            .occurrences
            .iter()
            .filter(|occurrence| {
                matches!(
                    occurrence.kind,
                    OccurrenceKind::PageLink
                        | OccurrenceKind::Tag
                        | OccurrenceKind::PageEmbed
                        | OccurrenceKind::PropertyValue
                ) && occurrence.range.start <= range.end
                    && range.start <= occurrence.range.end
            })
            .filter_map(|occurrence| {
                let Target::Page(written) = &occurrence.target else {
                    return None;
                };
                let page = self.page_id(written);
                let (name, journal) = match &page {
                    PageId::Journal(date) => (self.journal_title(*date), Some(*date)),
                    PageId::Name(_) => (written.clone(), None),
                    PageId::Document(_) | PageId::Ambiguous(_) => return None,
                };
                let path = self.new_page_path(written)?;
                (!self.documents.contains_key(&path) && seen.insert(page)).then_some(NewPage {
                    name,
                    path,
                    journal,
                })
            })
            .collect()
    }
}
