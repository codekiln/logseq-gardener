//! The pages of a page's page graph, as Logseq's Page graph panel draws them, with the
//! direction of each page's link, for an editor that lists them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::queries::{PageIds, QueryIndex, page_of};
use super::{GardenIndex, PageId};
use crate::graph::{GraphIndex, GraphSource};
use crate::journals::parse_journal_reference;
use crate::page_names::lookup_key;
use crate::references::{PageEntry, ReferenceIndex};

/// The page graph's references and graph, kept between requests. The references are read
/// again only for the documents that changed, and the graph is built again after a change.
#[derive(Default)]
pub struct PageGraphIndex {
    references: Option<ReferenceIndex<PageId>>,
    graph: Option<GraphIndex<PageId>>,
    /// Each document's title and aliases when the references were read.
    names: BTreeMap<PathBuf, (Option<String>, Vec<String>)>,
    /// The documents that changed since the last page graph.
    pub(super) changed: BTreeSet<PathBuf>,
}

/// A page linked to or from the page at the centre of a page graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedPage {
    /// The page's title, or the spelling of its first reference for a page without a file.
    pub name: String,
    /// The page's file, or the file Logseq would create for it, relative to the garden root.
    pub path: PathBuf,
    /// Whether the file exists.
    pub exists: bool,
    /// The centre page names this page, or a page under it.
    pub to: bool,
    /// This page names the centre page.
    pub from: bool,
    /// This page is in the centre page's `tags::`.
    pub tag: bool,
    /// This page is a journal.
    pub journal: bool,
}

/// A page's page graph: its title and the pages linked to and from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageGraph {
    pub name: String,
    /// Sorted by name without regard to letter case.
    pub pages: Vec<LinkedPage>,
}

impl GardenIndex {
    /// The page graph of the document at `path`, as Logseq 0.10.15's `build-page-graph` picks
    /// its pages. With `journals`, journals that only name the page are included, as Logseq's
    /// Show Journals switch adds them. `None` for a path the index does not hold.
    pub fn page_graph(
        &self,
        queries: &mut QueryIndex,
        path: &Path,
        journals: bool,
    ) -> Option<PageGraph> {
        let document = self.documents.get(path)?;
        let graph = self.refreshed_page_graph(&mut queries.page_graph, &queries.pages);
        let links = graph.page_links(&page_of(path), journals)?;
        let mut pages: Vec<LinkedPage> = links
            .into_iter()
            .map(|link| {
                let placed = match &link.page {
                    Some(PageId::Document(file)) => super::PlacedPage {
                        name: link.title.clone(),
                        path: file.to_path_buf(),
                        exists: true,
                    },
                    _ => self.placed(&link.title),
                };
                LinkedPage {
                    name: link.title,
                    path: placed.path,
                    exists: placed.exists,
                    to: link.to,
                    from: link.from,
                    tag: link.tag,
                    journal: link.journal,
                }
            })
            .collect();
        pages.sort_by_key(|page| lookup_key(&page.name));
        Some(PageGraph {
            name: document.title.clone().unwrap_or_default(),
            pages,
        })
    }

    /// The garden's graph, with the documents marked as changed read again.
    fn refreshed_page_graph<'q>(
        &self,
        cache: &'q mut PageGraphIndex,
        pages: &PageIds,
    ) -> &'q GraphIndex<PageId> {
        let changed = std::mem::take(&mut cache.changed);
        let renamed = self.renamed(&changed, &cache.names);
        match (&mut cache.references, renamed) {
            (Some(references), false) => {
                for path in &changed {
                    if let Some(document) = self.documents.get(path) {
                        references.replace(self.graph_contribution(document, pages));
                    }
                }
                if !changed.is_empty() {
                    cache.graph = None;
                }
            }
            _ => {
                let entries = self.documents.values().filter_map(|document| {
                    Some(PageEntry {
                        id: pages.of(document.path()),
                        title: document.title.clone()?,
                        aliases: document.aliases.clone(),
                    })
                });
                let contributions = self
                    .documents
                    .values()
                    .map(|document| self.graph_contribution(document, pages))
                    .collect();
                cache.references = Some(ReferenceIndex::build_without_mentions(
                    entries,
                    contributions,
                ));
                cache.names = self.query_names();
                cache.graph = None;
            }
        }
        let references = cache.references.as_ref().expect("read above");
        cache.graph.get_or_insert_with(|| {
            let journals: BTreeSet<PageId> = self
                .documents
                .values()
                .filter(|document| document.journal.is_some())
                .map(|document| pages.of(document.path()))
                .collect();
            let journal_title = |name: &str| {
                parse_journal_reference(name, self.journal_formats())
                    .map(|date| self.journal_title(date))
            };
            GraphIndex::new(&GraphSource {
                index: references,
                journals: &journals,
                reference_only: &BTreeSet::new(),
                hidden: &BTreeSet::new(),
                journal_title: &journal_title,
            })
        })
    }
}
