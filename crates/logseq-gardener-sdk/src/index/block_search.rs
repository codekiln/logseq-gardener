//! Logseq's search box for blocks: the blocks of the whole graph whose text holds the typed
//! words, each with its page and the first line of each block above it, as the "Current
//! page" and "Blocks" groups of Logseq 0.10.15's `mod+k` search show them
//! (`load-results :blocks` in `frontend/components/cmdk.cljs`).

use std::path::{Path, PathBuf};

use super::GardenIndex;
use super::completion::{BlockQuery, block_text, bullet_at, higher};

/// How many blocks Logseq 0.10.15's search box asks for: `{:limit 100}` in
/// `load-results :blocks`.
pub const BLOCK_SEARCH_LIMIT: usize = 100;

/// A block the search box found.
#[derive(Debug, Clone, PartialEq)]
pub struct FoundBlock {
    /// The block's file, relative to the garden root.
    pub path: PathBuf,
    /// The start of the block's bullet line.
    pub start: usize,
    /// The title of the block's page, or its path when it has none.
    pub page: String,
    /// The first line of each block above this one, outermost first.
    pub parents: Vec<String>,
    /// Every line of the block without its dash and the properties Logseq hides.
    pub text: String,
    /// Whether the block is on the page the search started from.
    pub current_page: bool,
}

impl GardenIndex {
    /// The best `keep` blocks whose text holds every word of `typed`, matched as the `((`
    /// menu matches them, best first, with the blocks of the page at `current` before the
    /// rest, as Logseq shows its "Current page" group above "Blocks". Typed text with no word,
    /// such as `#` alone, finds nothing.
    pub fn search_blocks(
        &self,
        typed: &str,
        keep: usize,
        current: Option<&Path>,
    ) -> Vec<FoundBlock> {
        let search = BlockQuery::new(typed);
        if search.has_no_words() || keep == 0 {
            return Vec::new();
        }
        struct Hit<'a> {
            score: f64,
            document: &'a super::IndexedDocument,
            start: usize,
        }
        let mut hits: Vec<Hit<'_>> = Vec::new();
        for document in self.documents() {
            for bullet in &document.bullets {
                if !bullet.searched.is_empty() && search.matches(&bullet.searched) {
                    hits.push(Hit {
                        score: search.score(&bullet.searched),
                        document,
                        start: bullet.start,
                    });
                }
            }
        }
        let order = |a: &Hit<'_>, b: &Hit<'_>| {
            higher(a.score, b.score)
                .then_with(|| a.document.title.cmp(&b.document.title))
                .then_with(|| a.document.path().cmp(b.document.path()))
                .then_with(|| a.start.cmp(&b.start))
        };
        if hits.len() > keep {
            hits.select_nth_unstable_by(keep - 1, order);
            hits.truncate(keep);
        }
        hits.sort_by(order);
        let on_current = |hit: &Hit<'_>| current.is_some_and(|path| path == hit.document.path());
        // A stable sort keeps the score order inside each group.
        hits.sort_by_key(|hit| !on_current(hit));
        hits.into_iter()
            .map(|hit| {
                let document = hit.document;
                let source = document.source();
                let mut parents: Vec<String> = std::iter::successors(
                    bullet_at(document, hit.start).and_then(|bullet| bullet.parent),
                    |&start| bullet_at(document, start).and_then(|bullet| bullet.parent),
                )
                .map(|start| block_text(source, start))
                .collect();
                parents.reverse();
                FoundBlock {
                    path: document.path().to_path_buf(),
                    start: hit.start,
                    page: document
                        .title
                        .clone()
                        .unwrap_or_else(|| document.path().to_string_lossy().into_owned()),
                    parents,
                    text: self.shown_block_text(document, hit.start),
                    current_page: on_current(&hit),
                }
            })
            .collect()
    }
}
