//! Writes the SDK's search index as format version 5 files beside the generated HTML.
use std::collections::{BTreeMap, BTreeSet};

use crate::garden::GardenDocument;
use crate::page_names::PageNameIndex;
use crate::reference_only::ReferenceOnlyPage;
use crate::search::{FileOptions, PageRecord, Records, SearchIndex, SearchOptions};
use crate::transclusion::ReferenceTargets;

/// The marker in `search.mjs` and `all-pages.js` that the shared fuzzy score replaces.
pub(super) const FUZZY_MARKER: &str = "// __LSG_FUZZY__";

/// The marker in `search.mjs` that the page search replaces.
pub(super) const PAGE_SEARCH_MARKER: &str = "// __LSG_PAGE_SEARCH__";
/// The marker in `page-search.js` that the accent table replaces.
const ACCENTS_MARKER: &str = "// __LSG_ACCENTS__";

/// Logseq's page search for the browser, with `remove-accents`' table, which the SDK's
/// [`crate::page_search`] also reads.
pub(super) fn page_search_script() -> String {
    // Each sequence and its replacement, all separated by spaces, which no entry holds: half
    // the size of the JSON table.
    let pairs: Vec<(String, String)> =
        serde_json::from_str(include_str!("remove-accents.json")).expect("accent table");
    let words: Vec<String> = pairs
        .into_iter()
        .flat_map(|(from, to)| [from, to])
        .collect();
    let table = format!(
        "const ACCENT_PAIRS = {};",
        serde_json::to_string(&words.join(" ")).expect("accent string")
    );
    include_str!("page-search.js").replacen(ACCENTS_MARKER, &table, 1)
}

/// The browser engine: the shared fuzzy score and the page search spliced into
/// `search.mjs`.
pub(super) fn engine() -> String {
    include_str!("search.mjs")
        .replacen(FUZZY_MARKER, include_str!("fuzzy.js"), 1)
        .replacen(PAGE_SEARCH_MARKER, &page_search_script(), 1)
}

pub(super) struct Search {
    records: Records,
    pub anchors: BTreeMap<String, BTreeSet<usize>>,
    admitted: BTreeMap<String, BTreeSet<usize>>,
}

impl Search {
    pub fn new(
        selected: &[(String, String, &GardenDocument)],
        reference_only: &BTreeMap<String, ReferenceOnlyPage>,
        names: &PageNameIndex<String>,
        targets: &ReferenceTargets<String>,
        options: &SearchOptions,
    ) -> Self {
        let mut records = Records::build(selected, names, targets, options);
        // Reference-only pages are found by title; they hold no blocks.
        records
            .pages
            .extend(reference_only.values().map(|page| PageRecord {
                id: page.route.clone(),
                title: page.title.clone(),
                aliases: Vec::new(),
            }));
        let mut anchors: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for block in &records.blocks {
            anchors
                .entry(block.page.clone())
                .or_default()
                .insert(block.position);
        }
        Self {
            records,
            anchors,
            admitted: BTreeMap::new(),
        }
    }

    /// The anchors [`Self::anchors`] holds for one page, computed from `document` alone.
    pub fn page_anchors(
        page: (&str, &str, &GardenDocument),
        names: &PageNameIndex<String>,
        targets: &ReferenceTargets<String>,
        options: &SearchOptions,
    ) -> BTreeSet<usize> {
        let (title, route, document) = page;
        Records::build(
            &[(title.to_owned(), route.to_owned(), document)],
            names,
            targets,
            options,
        )
        .blocks
        .iter()
        .filter(|block| block.page == route)
        .map(|block| block.position)
        .collect()
    }

    pub fn admit(&mut self, route: &str, emitted: &BTreeSet<usize>) {
        self.admitted.insert(route.to_owned(), emitted.clone());
    }

    /// Every search file, as [`artifacts`](Self::artifacts) gives them, for a preview that
    /// renders a page only when it is asked for: every block that asks for an anchor is
    /// indexed, without waiting for its page to be rendered. A block whose anchor the renderer
    /// leaves out opens at the top of its page.
    pub fn preview_artifacts(mut self, readable: bool) -> BTreeMap<String, String> {
        self.admitted = self.anchors.clone();
        self.artifacts(readable)
    }

    /// Every search file by route, the manifest at its fixed route among them. A block is
    /// indexed only when the renderer emitted its anchor.
    pub fn artifacts(mut self, readable: bool) -> BTreeMap<String, String> {
        self.records.blocks.retain(|record| {
            self.admitted
                .get(&record.page)
                .is_some_and(|anchors| anchors.contains(&record.position))
        });
        let engine = if readable {
            super::readable::search(&engine())
        } else {
            engine()
        };
        let engine_route = format!("lsg-search-engine-{}.mjs", super::digest(&engine));
        let files = SearchIndex::new(self.records).files(
            &engine_route,
            &FileOptions {
                page_urls: if readable {
                    crate::page_urls::PageUrls::Readable
                } else {
                    crate::page_urls::PageUrls::Digest
                },
                ..FileOptions::default()
            },
        );
        let mut artifacts = files.files;
        artifacts.insert(engine_route, engine);
        artifacts
    }
}
