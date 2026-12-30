//! The places in one document that name what the cursor is on, for an editor to highlight.

use std::path::Path;

use super::planning_dates::planning_date_at;
use super::references::in_own_alias;
use super::{GardenIndex, IndexedDocument, OccurrenceKind, PageId, SourceRange, Subject, Target};

/// One place in a document that names a page, a block or a property key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Highlight {
    pub range: SourceRange,
    /// Whether this place gives the subject its name: a name in the page's own `alias::`
    /// property, or the `id::` value of the block Logseq gives the id.
    pub declaration: bool,
}

impl GardenIndex {
    /// What the link, tag, embed, block reference, property key or planning date at an
    /// offset names. `None` in plain text, and when the index holds no document at the path.
    pub fn named_subject_at(&self, path: &Path, offset: usize) -> Option<Subject> {
        self.named_subject_in(self.documents.get(path)?, offset)
    }

    /// [`Self::named_subject_at`] in a document, which may be one [`Self::detached`] made.
    pub fn named_subject_in(&self, document: &IndexedDocument, offset: usize) -> Option<Subject> {
        match document.occurrence_at(offset) {
            Some(occurrence) => Some(match &occurrence.target {
                Target::Page(name) => Subject::Page(self.page_id(name)),
                Target::Block(id) => Subject::Block(id.clone()),
                Target::Property(key) => Subject::Property(key.clone()),
            }),
            None => planning_date_at(document.source(), offset)
                .map(|(_, date)| Subject::Page(self.page_id(&self.journal_title(date)))),
        }
    }

    /// Every place in the document at `path` that names what the offset names, as
    /// [`Self::references`] lists them, in source order. For a journal that includes each
    /// planning date of its day. Empty in plain text and when the index holds no document at
    /// the path.
    pub fn highlights(&self, path: &Path, offset: usize) -> Vec<Highlight> {
        match self.documents.get(path) {
            Some(document) => self.highlights_in(document, offset),
            None => Vec::new(),
        }
    }

    /// [`Self::highlights`] in a document, which may be one [`Self::detached`] made.
    pub fn highlights_in(&self, document: &IndexedDocument, offset: usize) -> Vec<Highlight> {
        let Some(subject) = self.named_subject_in(document, offset) else {
            return Vec::new();
        };
        let path = document.path();
        let mut found = Vec::new();
        match &subject {
            Subject::Page(page) => {
                let own = matches!(page, PageId::Document(own) if **own == *path);
                for occurrence in &document.occurrences {
                    if let Target::Page(name) = &occurrence.target
                        && &self.page_id(name) == page
                    {
                        found.push(Highlight {
                            range: occurrence.range,
                            declaration: own && in_own_alias(document, occurrence),
                        });
                    }
                }
                let day = match page {
                    PageId::Journal(date) => Some(*date),
                    PageId::Document(page) => self.documents.get(&**page).and_then(|d| d.journal),
                    _ => None,
                };
                if let Some(day) = day {
                    found.extend(
                        document
                            .planning_dates
                            .iter()
                            .filter(|(_, date)| *date == day)
                            .map(|(range, _)| Highlight {
                                range: *range,
                                declaration: false,
                            }),
                    );
                }
            }
            Subject::Block(id) => {
                let named = self
                    .block(id)
                    .filter(|block| block.document.path() == path)
                    .map(|block| block.site.range);
                for occurrence in &document.occurrences {
                    if occurrence.target != Target::Block(id.clone()) {
                        continue;
                    }
                    if occurrence.kind != OccurrenceKind::BlockId {
                        found.push(Highlight {
                            range: occurrence.range,
                            declaration: false,
                        });
                    } else if named == Some(occurrence.range) {
                        found.push(Highlight {
                            range: occurrence.range,
                            declaration: true,
                        });
                    }
                }
            }
            Subject::Property(key) => found.extend(
                document
                    .occurrences
                    .iter()
                    .filter(|occurrence| {
                        occurrence.kind == OccurrenceKind::PropertyKey
                            && occurrence.target == Target::Property(key.clone())
                    })
                    .map(|occurrence| Highlight {
                        range: occurrence.range,
                        declaration: false,
                    }),
            ),
        }
        found.sort();
        found.dedup();
        found
    }
}
