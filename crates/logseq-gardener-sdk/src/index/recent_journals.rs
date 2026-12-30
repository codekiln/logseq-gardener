//! The journals that Logseq's Journals view shows, newest first.
//!
//! Logseq 0.10.15 opens on its Journals view: today's journal and then each journal before
//! it, newest first, each with its blocks and its linked references. It lists every journal
//! page dated today or earlier, a journal that only links name included, and shows three at
//! first and seven more each time the reader scrolls to the end
//! ([`get-latest-journals`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1090-L1111),
//! [`journals`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L75-L93),
//! [`load-more-journals!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L671-L679)).
//! Logseq creates today's journal when the view opens, so the list always starts with today.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::references::Subject;
use super::{GardenIndex, IndexedDocument, PageId, Reference, ReferenceBlock};
use crate::journals::JournalDate;

/// How many journals Logseq's Journals view shows when it opens.
pub const FIRST_JOURNALS: usize = 3;

/// How many more journals the Journals view shows each time the reader reaches its end.
pub const MORE_JOURNALS: usize = 7;

/// One journal of the Journals view.
#[derive(Debug, Clone, PartialEq)]
pub struct RecentJournal<'a> {
    pub date: JournalDate,
    /// The journal's title, in the garden's `:journal/page-title-format`.
    pub title: String,
    /// The journal's file, or the file Logseq would create for it.
    pub path: PathBuf,
    /// The journal's document, `None` for a journal with no file.
    pub document: Option<&'a IndexedDocument>,
    /// Each place in another page or journal that names the journal, in path and then
    /// source order.
    pub references: Vec<Reference>,
    /// The blocks that hold `references`, as Logseq's linked references show them.
    pub blocks: Vec<ReferenceBlock>,
}

/// A part of the Journals view, and whether more journals come after it.
#[derive(Debug, Clone, PartialEq)]
pub struct RecentJournals<'a> {
    pub journals: Vec<RecentJournal<'a>>,
    pub more: bool,
}

impl GardenIndex {
    /// The journals dated `today` or earlier, newest first, as Logseq's Journals view lists
    /// them, skipping the first `skip` and taking at most `take`. Today's journal is always
    /// first, with or without a file; an earlier journal needs a file or a link that names it.
    pub fn recent_journals(
        &self,
        today: JournalDate,
        skip: usize,
        take: usize,
    ) -> RecentJournals<'_> {
        let mut days: BTreeSet<JournalDate> = self
            .documents
            .values()
            .filter_map(|document| document.journal)
            .collect();
        days.extend(
            self.link_only_pages()
                .iter()
                .filter_map(|page| page.journal),
        );
        days.insert(today);
        let mut dates = days
            .into_iter()
            .rev()
            .filter(|day| *day <= today)
            .skip(skip);
        let journals: Vec<RecentJournal<'_>> = dates
            .by_ref()
            .take(take)
            .map(|date| self.recent_journal(date))
            .collect();
        let more = dates.next().is_some();
        RecentJournals { journals, more }
    }

    fn recent_journal(&self, date: JournalDate) -> RecentJournal<'_> {
        let destination = self.journal_destination(date);
        let document = self.documents.get(&destination.path);
        let page = match document {
            Some(_) => PageId::Document(destination.path.clone().into()),
            None => PageId::Journal(date),
        };
        let references: Vec<Reference> = self
            .references(&Subject::Page(page), false)
            .into_iter()
            .filter(|reference| reference.path != destination.path)
            .collect();
        let blocks = self.reference_blocks(&references);
        RecentJournal {
            date,
            title: document
                .and_then(|document| document.title.clone())
                .unwrap_or_else(|| self.journal_title(date)),
            path: destination.path,
            document,
            references,
            blocks,
        }
    }
}
