//! A Datalog `:query` over the garden's pages and blocks, for a query block and for the
//! journal default queries.
//!
//! The blocks come from the same [`QueryGraph`] the simple query language reads, so a
//! block's marker, priority, properties and references mean the same in both languages.

use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use super::queries::{QueryFailure, QueryIndex, QueryMatches, page_of};
use super::{GardenIndex, PageId, Reference, SourceRange};
use crate::journals::JournalDate;
use crate::page_names::reference_key;
use crate::query::{AdvancedQuery, QueryGraph, leading_properties};
use crate::query_advanced::{DatalogOutput, Shown, run_datalog};
use crate::query_clock::LocalClock;
use crate::query_datalog::{
    DatalogSource, Found, InputContext, PageLinks, entity_value, linked_page_names, parent_of,
};
use crate::query_page::{PageRecord, Row};
use crate::references::{BlockId, ReferenceIndex};

/// A page the query can name: a titled document, or a page a block names that has no file.
struct Page {
    id: PageId,
    row: Rc<Row>,
    journal: Option<JournalDate>,
}

/// The garden as the Datalog engine reads it. Pages are in lower-case name order, blocks in
/// path order and then source order.
struct GardenSource<'a> {
    graph: &'a QueryGraph<'a, PageId>,
    index: &'a ReferenceIndex<PageId>,
    pages: Vec<Page>,
    page_numbers: BTreeMap<PageId, usize>,
    blocks: Vec<BlockId>,
    /// The number of each document's first block, for a document whose blocks are listed.
    offsets: Vec<Option<usize>>,
    links: PageLinks,
}

impl GardenSource<'_> {
    fn block_number(&self, id: BlockId) -> Option<usize> {
        Some(self.offsets.get(id.document).copied()?? + id.block)
    }

    fn page_numbers_of<'p>(&self, pages: impl IntoIterator<Item = &'p PageId>) -> Vec<usize> {
        pages
            .into_iter()
            .filter_map(|page| self.page_numbers.get(page).copied())
            .collect()
    }
}

impl DatalogSource for GardenSource<'_> {
    fn page_count(&self) -> usize {
        self.pages.len()
    }

    fn page_row(&self, page: usize) -> Rc<Row> {
        self.pages[page].row.clone()
    }

    fn journal_day(&self, page: usize) -> Option<JournalDate> {
        self.pages[page].journal
    }

    fn block_count(&self) -> usize {
        self.blocks.len()
    }

    fn block_page(&self, block: usize) -> usize {
        self.page_numbers[self.index.page(self.blocks[block])]
    }

    fn block_parent(&self, block: usize) -> Option<usize> {
        let parent = self.graph.block_parent(self.blocks[block])?;
        self.block_number(parent)
    }

    fn block_marker(&self, block: usize) -> Option<&str> {
        self.graph.block_marker(self.blocks[block])
    }

    fn block_priority(&self, block: usize) -> Option<&str> {
        self.graph.block_priority(self.blocks[block])
    }

    fn block_content(&self, block: usize) -> String {
        content(self.graph.block_text(self.blocks[block]))
    }

    fn block_refs(&self, block: usize) -> Vec<usize> {
        let id = self.blocks[block];
        self.page_numbers_of(self.index.expanded_refs(id))
    }

    fn block_path_refs(&self, block: usize) -> Vec<usize> {
        self.page_numbers_of(&self.index.path_refs(self.blocks[block]))
    }

    fn block_properties(&self, block: usize) -> Vec<(String, String)> {
        self.graph.block_properties(self.blocks[block]).to_vec()
    }

    fn block_scheduled(&self, block: usize) -> Option<JournalDate> {
        planning_day(self.graph.block_text(self.blocks[block]), "SCHEDULED: <")
    }

    fn block_deadline(&self, block: usize) -> Option<JournalDate> {
        planning_day(self.graph.block_text(self.blocks[block]), "DEADLINE: <")
    }

    fn page_tags(&self, page: usize) -> Vec<usize> {
        self.links.tags(page)
    }

    fn page_namespace(&self, page: usize) -> Option<usize> {
        self.links.namespace(page)
    }
}

/// The date of the last planning date in a block's text that `opener` starts, as Logseq
/// 0.10.15 keeps one date of each kind
/// (<https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L254-L270>).
fn planning_day(text: &str, opener: &str) -> Option<JournalDate> {
    super::planning_dates::dated_planning_dates(text)
        .into_iter()
        .rev()
        .find(|(range, _)| text[..range.start + 1].ends_with(opener))
        .map(|(_, date)| date)
}

/// A block's own text as Logseq's `:block/content` holds it: the bullet and the indentation
/// of the block's lines taken off.
fn content(text: &str) -> String {
    let mut lines = text.lines();
    let Some(first) = lines.next() else {
        return String::new();
    };
    let indent = first.len() - first.trim_start().len();
    let first = first.trim_start();
    let first = first
        .strip_prefix("- ")
        .or_else(|| first.strip_prefix('-'))
        .unwrap_or(first);
    let mut out = first.to_owned();
    for line in lines {
        let rest = line
            .get(indent..)
            .filter(|_| line.is_char_boundary(indent))
            .unwrap_or(line.trim_start());
        let rest = rest
            .strip_prefix("  ")
            .unwrap_or(rest.trim_start_matches('\t'));
        out.push('\n');
        out.push_str(rest);
    }
    out.trim_end().to_owned()
}

impl GardenIndex {
    /// What a Datalog `:query` matches over the garden's pages and blocks, after its
    /// `:result-transform`, in the order the transform leaves them. `place` is the document
    /// and offset where the query block starts, which gives the query's own block and its
    /// page; a default query has none. Pages answer with the start of their file, blocks
    /// with their first line.
    pub(super) fn datalog_matches(
        &self,
        queries: &mut QueryIndex,
        map: &AdvancedQuery,
        place: Option<(&Path, usize)>,
        today: JournalDate,
    ) -> Result<QueryMatches, QueryFailure> {
        self.refresh_queries(queries);
        let clock = queries.clock();
        let index = queries.index.as_ref().expect("refreshed above");
        self.with_query_graph(index, today, |graph| {
            self.datalog_in(index, graph, map, place, today, clock)
        })
    }

    /// [`Self::datalog_matches`] with the reference index and the graph built from it.
    pub(super) fn datalog_in(
        &self,
        index: &ReferenceIndex<PageId>,
        graph: &QueryGraph<'_, PageId>,
        map: &AdvancedQuery,
        place: Option<(&Path, usize)>,
        today: JournalDate,
        clock: Arc<dyn LocalClock>,
    ) -> Result<QueryMatches, QueryFailure> {
        let formats = self.journal_formats();
        // Every titled document, and every page a block names, as records first.
        let mut records: Vec<(PageId, PageRecord, Option<JournalDate>)> = Vec::new();
        for document in self.documents.values() {
            let Some(title) = &document.title else {
                continue;
            };
            let id = page_of(document.path());
            records.push((
                id,
                PageRecord {
                    key: String::new(),
                    original_name: title.clone(),
                    properties: leading_properties(&document.document),
                },
                document.journal,
            ));
        }
        // A page a block names by a name or a date has no file; a page with a file is a
        // document above.
        for page in index.linked_pages() {
            let (name, journal) = match page {
                // The spelling Logseq keeps, not the lookup key.
                PageId::Name(key) => (
                    self.link_spelling(key, &Default::default())
                        .map_or_else(|| key.clone(), Into::into),
                    None,
                ),
                PageId::Journal(date) => (formats.title.format(*date).into(), Some(*date)),
                _ => continue,
            };
            records.push((
                page.clone(),
                PageRecord {
                    key: String::new(),
                    original_name: name.to_string(),
                    properties: Vec::new(),
                },
                journal,
            ));
        }
        // Logseq creates a page for each name a `tags::` property or a namespace gives.
        let mut known: std::collections::BTreeSet<PageId> =
            records.iter().map(|(id, ..)| id.clone()).collect();
        // A journal's file is keyed by its path, so a journal name in another date format
        // finds it by its date.
        let mut known_days: std::collections::BTreeSet<JournalDate> = records
            .iter()
            .filter_map(|(_, _, journal)| *journal)
            .collect();
        let named: Vec<&PageRecord> = records.iter().map(|(_, record, _)| record).collect();
        for name in linked_page_names(&named) {
            // An alias is a page of its own in Logseq's database, so a name that resolves
            // to another page's file still gets a page here.
            let found = self.query_page(&name);
            let (id, journal) = match found {
                Some(PageId::Journal(date)) => (PageId::Journal(date), Some(date)),
                _ => (PageId::Name(reference_key(&name).into()), None),
            };
            // A page no file holds takes the spelling Logseq keeps for it.
            let name = match found {
                Some(PageId::Name(_)) | None => self
                    .link_spelling(&reference_key(&name), &Default::default())
                    .unwrap_or(name),
                _ => name,
            };
            let new_day = journal.is_none_or(|date| known_days.insert(date));
            if !new_day || !known.insert(id.clone()) {
                continue;
            }
            records.push((
                id,
                PageRecord {
                    key: String::new(),
                    original_name: match journal {
                        Some(date) => formats.title.format(date),
                        None => name,
                    },
                    properties: Vec::new(),
                },
                journal,
            ));
        }
        records.sort_by_cached_key(|(_, record, _)| record.original_name.to_lowercase());
        let pages: Vec<Page> = records
            .into_iter()
            .enumerate()
            .map(|(position, (id, record, journal))| Page {
                id,
                row: Rc::new(Row::new(position, &record)),
                journal,
            })
            .collect();
        let page_numbers: BTreeMap<PageId, usize> = pages
            .iter()
            .enumerate()
            .map(|(position, page)| (page.id.clone(), position))
            .collect();

        // Blocks in path order and then source order; each document's blocks are numbered
        // from its offset. A document with no page, such as a journal file whose name is no
        // date, has no blocks a query can find.
        let mut documents: Vec<usize> = index
            .contributions()
            .iter()
            .enumerate()
            .filter(|(_, contribution)| {
                matches!(contribution.page, PageId::Document(_))
                    && page_numbers.contains_key(&contribution.page)
            })
            .map(|(document, _)| document)
            .collect();
        documents.sort_by(|a, b| {
            index.contributions()[*a]
                .page
                .cmp(&index.contributions()[*b].page)
        });
        let mut offsets = vec![None; index.contributions().len()];
        let mut blocks: Vec<BlockId> = Vec::new();
        for document in documents {
            offsets[document] = Some(blocks.len());
            let count = index.contributions()[document].blocks.len();
            blocks.extend((0..count).map(|block| BlockId { document, block }));
        }
        let rows: Vec<Rc<Row>> = pages.iter().map(|page| page.row.clone()).collect();
        let journal_pages: BTreeMap<JournalDate, usize> = pages
            .iter()
            .enumerate()
            .filter_map(|(position, page)| Some((page.journal?, position)))
            .collect();
        let page_numbers_for_links = page_numbers.clone();
        let source = GardenSource {
            graph,
            index,
            pages,
            page_numbers,
            blocks,
            offsets,
            links: PageLinks::with_fallback(&rows, |name| match self.query_page(name)? {
                PageId::Journal(date) => journal_pages.get(&date).copied(),
                id @ PageId::Name(_) => page_numbers_for_links.get(&id).copied(),
                _ => None,
            }),
        };

        let own_block = place.and_then(|(path, start)| {
            index
                .blocks_of(&page_of(path))
                .into_iter()
                .filter(|id| {
                    index
                        .block(*id)
                        .anchor
                        .is_some_and(|anchor| anchor <= start)
                })
                .max_by_key(|id| index.block(*id).anchor)
                .and_then(|id| source.block_number(id))
        });
        let page_name = |path: &Path| {
            self.documents
                .get(path)
                .and_then(|document| document.title.as_ref())
                .map(|title| title.to_lowercase())
        };
        let context = InputContext {
            today,
            query_page: place.and_then(|(path, _)| page_name(path)),
            current_page: place
                .and_then(|(path, _)| page_name(path))
                .or_else(|| Some(formats.title.format(today).to_lowercase())),
            current_block: own_block.map(|block| entity_value(&source, Found::Block(block))),
            parent_block: own_block.map(|block| entity_value(&source, parent_of(&source, block))),
            clock,
        };
        let result = run_datalog(map, &source, &context, own_block)
            .map_err(|failure| QueryFailure::Datalog(failure.message))?;

        let shown = match result.output {
            DatalogOutput::Shown(shown) => shown,
            DatalogOutput::Values(values) => return Ok(QueryMatches::Values(values)),
        };
        let blocks_first = matches!(shown.first(), Some(Shown::Block(_)));
        let mut references = Vec::new();
        for shown in shown {
            match (shown, blocks_first) {
                (Shown::Page(page), false) => {
                    if let PageId::Document(path) = &source.pages[page].id {
                        references.push(Reference {
                            path: path.to_path_buf(),
                            range: SourceRange::new(0, 0),
                        });
                    }
                }
                (Shown::Block(block), true) => {
                    let id = source.blocks[block];
                    let PageId::Document(path) = index.page(id) else {
                        continue;
                    };
                    let Some(document) = self.documents.get(&**path) else {
                        continue;
                    };
                    let text = document.source();
                    let start = index.block(id).anchor.unwrap_or(0);
                    let end = text[start..].find('\n').map_or(text.len(), |at| start + at);
                    references.push(Reference {
                        path: path.to_path_buf(),
                        range: SourceRange::new(start, end),
                    });
                }
                _ => {}
            }
        }
        Ok(if blocks_first {
            QueryMatches::Blocks(references)
        } else {
            QueryMatches::Pages(references)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::content;

    #[test]
    fn content_drops_the_bullet_and_the_indentation() {
        assert_eq!(content("- TODO Write\n"), "TODO Write");
        assert_eq!(
            content("\t- NOW Plan\n\t  id:: 1\n\t  more\n"),
            "NOW Plan\nid:: 1\nmore"
        );
        assert_eq!(content("    - a\n      b\n"), "a\nb");
    }
}
