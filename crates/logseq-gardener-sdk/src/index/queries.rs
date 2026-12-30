//! What a `{{query …}}` macro or a `#+BEGIN_QUERY` block matches: the blocks or pages of
//! the garden, found with the simple query evaluator and the Datalog subset the publisher
//! uses.
//!
//! Reading every document's references takes about a second on a garden of ten thousand
//! pages, so a [`QueryIndex`] keeps them between queries. The caller marks each document
//! that changed, and the next query reads only those again.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{GardenIndex, IndexedDocument, PageId, Reference, SourceRange};
use crate::garden::GardenDocument;
use crate::journals::JournalDate;
use crate::query::{
    AdvancedBody, AdvancedQuery, EvaluateOptions, QueryError, QueryGraph, QueryResults, QueryTitle,
    SimpleQuery, parse_advanced, parse_simple, seed,
};
use crate::query_clock::{LocalClock, UtcClock};
use crate::references::{Contribution, PageEntry, ReferenceIndex};

/// A `{{query …}}` macro in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryMacro {
    /// From the first `{` to the last `}`.
    pub range: SourceRange,
    /// The query between the macro's name and its closing braces, trimmed.
    pub text: String,
}

/// A `#+BEGIN_QUERY` block in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryBlock {
    /// From `#+BEGIN_QUERY` to the end of `#+END_QUERY`.
    pub range: SourceRange,
    /// The text between the two lines: the query's EDN map.
    pub text: String,
}

/// A query that ran, with what Logseq's query box shows besides the matches.
pub(super) struct QueryRun {
    /// The macro's braces, or `#+BEGIN_QUERY` to the end of `#+END_QUERY`.
    pub range: SourceRange,
    /// A `#+BEGIN_QUERY` map's `:title`.
    pub title: Option<QueryTitle>,
    /// A `{{query …}}` macro, which Logseq titles "Live query".
    pub simple: bool,
    /// A query of no clause, which shows nothing.
    pub blank: bool,
    /// `:collapsed? true`, which shows the title alone.
    pub collapsed: bool,
    /// Whether blocks show under the title of their page.
    pub grouped: bool,
    /// Whether the query asks for a table: a simple query that ends with `table`, or a map
    /// with `:table-view? true`. The block's `query-table::` can ask for one too.
    pub table: bool,
    /// A map's `:table-view?`, which takes away the switch between a list and a table.
    pub table_view: Option<bool>,
    /// A map's `:view`, which Logseq draws in place of a list or a table.
    pub custom_view: bool,
    pub matches: Result<QueryMatches, QueryFailure>,
}

/// A query [`Evaluate`] runs: a simple query, keeping the matches whose parent also matches
/// when its flag is `true`, or an advanced map's Datalog query.
pub(super) enum Runnable<'q> {
    Simple(&'q SimpleQuery, bool),
    Datalog(&'q AdvancedQuery),
}

/// Runs a query from where it starts.
pub(super) type Evaluate<'a> =
    dyn FnMut(Option<(&Path, usize)>, Runnable<'_>) -> Result<QueryMatches, QueryFailure> + 'a;

/// Why a query under the cursor has no matches to list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryFailure {
    /// The query or its map does not read, or uses a form the evaluator lacks.
    Read(QueryError),
    /// A Datalog `:query` that failed: a form outside the subset, a limit or a thrown error.
    Datalog(String),
}

impl fmt::Display for QueryFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryFailure::Read(error) => error.fmt(f),
            QueryFailure::Datalog(message) => f.write_str(message),
        }
    }
}

impl From<QueryError> for QueryFailure {
    fn from(error: QueryError) -> Self {
        QueryFailure::Read(error)
    }
}

/// What a query matches, in Logseq's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryMatches {
    /// Each matching block's first line.
    Blocks(Vec<Reference>),
    /// The start of each matching page's file. A page without a file has no place.
    Pages(Vec<Reference>),
    /// The text of each value a Datalog query finds, such as a count or a page's name, which
    /// has no place.
    Values(Vec<String>),
}

/// The end of the macro that opens at `start`, after its closing braces, counting the
/// macros nested in it.
fn macro_end(line: &str, start: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut at = start;
    while at < line.len() {
        if line[at..].starts_with("{{") {
            depth += 1;
            at += 2;
        } else if line[at..].starts_with("}}") {
            depth -= 1;
            at += 2;
            if depth == 0 {
                return Some(at);
            }
        } else {
            at += line[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    None
}

/// The macro named `name`, in any letter case, on the line of `offset` whose braces hold
/// `offset`, with a cursor just after the closing braces counting: its range from the first
/// `{` to the last `}` and the text between its name and its closing braces, trimmed.
pub(super) fn named_macro_at(
    source: &str,
    offset: usize,
    name: &str,
) -> Option<(SourceRange, String)> {
    let offset = offset.min(source.len());
    let line_start = source[..offset].rfind('\n').map_or(0, |at| at + 1);
    let line_end = source[offset..]
        .find('\n')
        .map_or(source.len(), |at| offset + at);
    let line = &source[line_start..line_end];
    let mut from = 0;
    while let Some(found) = line[from..].find("{{") {
        let start = from + found;
        let rest = &line[start + 2..];
        let name_end = rest
            .find(|c: char| c.is_whitespace() || c == '}')
            .unwrap_or(rest.len());
        if rest[..name_end].eq_ignore_ascii_case(name)
            && let Some(end) = macro_end(line, start)
        {
            if line_start + start <= offset && offset <= line_start + end {
                return Some((
                    SourceRange::new(line_start + start, line_start + end),
                    line[start + 2 + name_end..end - 2].trim().to_owned(),
                ));
            }
            from = end;
            continue;
        }
        from = start + 2;
    }
    None
}

/// The `{{query …}}` macro on the line of `offset` whose braces hold `offset`, with a
/// cursor just after the closing braces counting.
pub fn query_macro_at(source: &str, offset: usize) -> Option<QueryMacro> {
    named_macro_at(source, offset, "query").map(|(range, text)| QueryMacro { range, text })
}

const BEGIN_QUERY: &str = "#+BEGIN_QUERY";
const END_QUERY: &str = "#+END_QUERY";

/// The `#+BEGIN_QUERY` block that holds `offset`, from the start of its first line to the
/// end of `#+END_QUERY`. The first line holds only the bullet before `#+BEGIN_QUERY`, as
/// Logseq reads it. A block without `#+END_QUERY` is no query.
pub fn query_block_at(source: &str, offset: usize) -> Option<QueryBlock> {
    let offset = offset.min(source.len());
    let upper = source.to_ascii_uppercase();
    let mut from = 0;
    while let Some(start) = upper[from..].find(BEGIN_QUERY).map(|at| from + at) {
        let line_start = source[..start].rfind('\n').map_or(0, |at| at + 1);
        if line_start > offset {
            return None;
        }
        let before = source[line_start..start].trim();
        if !(before.is_empty() || before == "-") {
            from = start + BEGIN_QUERY.len();
            continue;
        }
        let body = start + BEGIN_QUERY.len();
        let end_at = upper[body..].find(END_QUERY).map(|at| body + at)?;
        let end = end_at + END_QUERY.len();
        if offset <= end {
            return Some(QueryBlock {
                range: SourceRange::new(start, end),
                text: source[body..end_at].to_owned(),
            });
        }
        from = end;
    }
    None
}

/// Every document's references as a query reads them, kept between queries.
#[derive(Default)]
pub struct QueryIndex {
    pub(super) index: Option<ReferenceIndex<PageId>>,
    /// The page graph's own copy, kept apart so a page graph builds no query index.
    pub(super) page_graph: super::page_graph::PageGraphIndex,
    /// Each document's title and aliases when the index was built. A change to them can
    /// change what any link names, so it builds the index again.
    names: BTreeMap<PathBuf, (Option<String>, Vec<String>)>,
    /// The documents that changed since the last query.
    changed: BTreeSet<PathBuf>,
    /// The clock for a Datalog query's inputs in milliseconds; [`UtcClock`] when unset.
    clock: Option<Arc<dyn LocalClock>>,
    /// One copy of each page the two indexes name, shared by every reference to it.
    pub(super) pages: PageIds,
}

/// Hands out one shared copy of each [`PageId`], so the many references to a page in the
/// query and page-graph references hold its path or name once.
#[derive(Default)]
pub(super) struct PageIds(RefCell<BTreeSet<PageId>>);

impl PageIds {
    /// The shared copy of `page`.
    pub(super) fn get(&self, page: PageId) -> PageId {
        let mut pages = self.0.borrow_mut();
        if let Some(shared) = pages.get(&page) {
            return shared.clone();
        }
        pages.insert(page.clone());
        page
    }

    /// The shared copy of the page of the document at `path`.
    pub(super) fn of(&self, path: &Path) -> PageId {
        self.get(page_of(path))
    }
}

impl QueryIndex {
    /// A query index whose Datalog queries read the time from `clock`.
    pub fn with_clock(clock: Arc<dyn LocalClock>) -> Self {
        Self {
            clock: Some(clock),
            ..Self::default()
        }
    }

    /// The clock for a Datalog query's inputs in milliseconds.
    pub(super) fn clock(&self) -> Arc<dyn LocalClock> {
        self.clock.clone().unwrap_or_else(|| Arc::new(UtcClock))
    }

    /// Read one document again before the next query.
    pub fn changed(&mut self, path: &Path) {
        self.changed.insert(path.to_path_buf());
        self.page_graph.changed.insert(path.to_path_buf());
    }

    /// Read every document again before the next query.
    pub fn changed_all(&mut self) {
        self.index = None;
        self.page_graph = Default::default();
        self.pages = Default::default();
    }
}

pub(super) fn page_of(path: &Path) -> PageId {
    PageId::Document(path.into())
}

impl GardenIndex {
    /// The page a written name or alias names, or `None` for an ambiguous name.
    pub(super) fn query_page(&self, name: &str) -> Option<PageId> {
        match self.page_id(name) {
            PageId::Ambiguous(_) => None,
            page => Some(page),
        }
    }

    fn contribution(
        &self,
        document: &super::IndexedDocument,
        pages: &PageIds,
    ) -> Contribution<PageId> {
        let resolve = |name: &str| self.query_page(name).map(|page| pages.get(page));
        Contribution::without_mentions(
            pages.of(document.path()),
            &document.with_whole_parse(),
            &resolve,
            &self.settings.comma_separated_properties,
        )
    }

    /// A document's references for the page graph: a name resolves only to a page with a
    /// file, as the publisher's graph reads them.
    pub(super) fn graph_contribution(
        &self,
        document: &super::IndexedDocument,
        pages: &PageIds,
    ) -> Contribution<PageId> {
        let resolve = |name: &str| match self.page_id(name) {
            page @ PageId::Document(_) => Some(pages.get(page)),
            _ => None,
        };
        Contribution::without_mentions(
            pages.of(document.path()),
            &document.with_whole_parse(),
            &resolve,
            &self.settings.comma_separated_properties,
        )
    }

    pub(super) fn query_names(&self) -> BTreeMap<PathBuf, (Option<String>, Vec<String>)> {
        self.documents
            .iter()
            .map(|(path, document)| {
                (
                    path.clone(),
                    (document.title.clone(), document.aliases.clone()),
                )
            })
            .collect()
    }

    /// Whether a changed document now has another title or aliases than `names` recorded,
    /// or is new or gone, which can change what any link names.
    pub(super) fn renamed(
        &self,
        changed: &BTreeSet<PathBuf>,
        names: &BTreeMap<PathBuf, (Option<String>, Vec<String>)>,
    ) -> bool {
        changed.iter().any(|path| {
            let now = self
                .documents
                .get(path)
                .map(|document| (document.title.clone(), document.aliases.clone()));
            now != names.get(path).cloned()
        })
    }

    /// Bring `queries` up to date with the documents marked as changed.
    pub(super) fn refresh_queries(&self, queries: &mut QueryIndex) {
        let changed = std::mem::take(&mut queries.changed);
        let renamed = self.renamed(&changed, &queries.names);
        if let (Some(index), false) = (&mut queries.index, renamed) {
            for path in &changed {
                if let Some(document) = self.documents.get(path) {
                    index.replace(self.contribution(document, &queries.pages));
                }
            }
            return;
        }
        let pages = &queries.pages;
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
            .map(|document| self.contribution(document, pages))
            .collect();
        queries.index = Some(ReferenceIndex::build_without_mentions(
            entries,
            contributions,
        ));
        queries.names = self.query_names();
    }

    /// What the `{{query …}}` macro or `#+BEGIN_QUERY` block at `offset` matches, with
    /// `today` as the date of relative dates such as `-7d`. `None` when no query holds the
    /// offset. The query's own block is left out, and so is any match whose parent block
    /// also matches, unless a `#+BEGIN_QUERY` map sets `:remove-block-children? false`.
    pub fn query_matches(
        &self,
        queries: &mut QueryIndex,
        path: &Path,
        offset: usize,
        today: JournalDate,
    ) -> Option<Result<QueryMatches, QueryFailure>> {
        self.query_matches_in(queries, self.documents.get(path)?, offset, today)
    }

    /// [`Self::query_matches`] in a document, which may be one [`Self::detached`] made.
    pub fn query_matches_in(
        &self,
        queries: &mut QueryIndex,
        document: &IndexedDocument,
        offset: usize,
        today: JournalDate,
    ) -> Option<Result<QueryMatches, QueryFailure>> {
        let mut evaluate = |place: Option<(&Path, usize)>, query: Runnable<'_>| match query {
            Runnable::Simple(query, keep) => {
                Ok(self.evaluate_query(queries, place, query, keep, today))
            }
            Runnable::Datalog(map) => self.datalog_matches(queries, map, place, today),
        };
        self.run_query_at(document, offset, today, &mut evaluate)
            .map(|run| run.matches)
    }

    /// Run the query at `offset` and keep what Logseq's query box shows besides the matches.
    /// `evaluate` runs the simple or Datalog query from where it starts.
    pub(super) fn run_query_at(
        &self,
        document: &IndexedDocument,
        offset: usize,
        today: JournalDate,
        evaluate: &mut Evaluate<'_>,
    ) -> Option<QueryRun> {
        let path = document.path();
        let formats = self.journal_formats();
        // The text lookups also find a query written in inline code or a code fence, which
        // Logseq shows as code, so each must start where the parser read a macro or a block.
        if let Some(found) = query_macro_at(document.source(), offset)
            .filter(|found| document.parsed_macro_at(found.range.start))
        {
            let parsed = parse_simple(&found.text, today, formats);
            // Logseq groups no table, as `get-group-by-page` says.
            let grouped = parsed.as_ref().map_or(true, |query| {
                query.group_by_page != Some(false) && !query.table
            });
            return Some(QueryRun {
                range: found.range,
                title: None,
                simple: true,
                // Logseq shows nothing under a query of no clause, such as `{{query }}`.
                blank: found.text.trim().is_empty() || found.text.trim() == "(and)",
                collapsed: false,
                grouped,
                // Logseq checks the text, as `custom-query*` does.
                table: found.text.trim().ends_with("table"),
                table_view: None,
                custom_view: false,
                matches: parsed.map_err(QueryFailure::from).and_then(|query| {
                    evaluate(
                        Some((path, found.range.start)),
                        Runnable::Simple(&query, false),
                    )
                }),
            });
        }
        let found = query_block_at(document.source(), offset)
            .filter(|found| document.parsed_block_at(found.range.start))?;
        let parsed = parse_advanced(&found.text, today, formats);
        let map = parsed.as_ref().ok();
        Some(QueryRun {
            range: found.range,
            title: map.and_then(|map| map.title.clone()),
            simple: false,
            blank: map.is_some_and(|map| matches!(map.query, AdvancedBody::Missing)),
            collapsed: map.is_some_and(|map| map.collapsed),
            // Logseq's `get-group-by-page`: `:group-by-page?` when the map sets it, otherwise
            // grouped unless the map has a `:result-transform`, or the query turns grouping off
            // with `(by-page false)`. A table is never grouped.
            grouped: map.is_none_or(|map| {
                map.table_view != Some(true)
                    && map.group_by_page.unwrap_or_else(|| {
                        map.result_transform.is_none()
                            && !matches!(&map.query, AdvancedBody::Simple(query) if query.group_by_page == Some(false))
                    })
            }),
            table: map.is_some_and(|map| {
                map.table_view == Some(true)
                    || matches!(&map.query, AdvancedBody::Simple(query) if query.table)
            }),
            table_view: map.and_then(|map| map.table_view),
            custom_view: map.is_some_and(|map| map.view.is_some()),
            matches: parsed
                .map_err(QueryFailure::from)
                .and_then(|map| match &map.query {
                    AdvancedBody::Simple(query) => evaluate(
                        Some((path, found.range.start)),
                        Runnable::Simple(query, !map.remove_block_children),
                    ),
                    AdvancedBody::Datalog(_) => {
                        evaluate(Some((path, found.range.start)), Runnable::Datalog(&map))
                    }
                    AdvancedBody::Missing => Ok(QueryMatches::Blocks(Vec::new())),
                }),
        })
    }

    /// What `query` matches. `place` is the document and offset where the query starts, to
    /// find the query's own block; a query of no block, such as a default query, has none.
    pub(super) fn evaluate_query(
        &self,
        queries: &mut QueryIndex,
        place: Option<(&Path, usize)>,
        query: &SimpleQuery,
        keep_children: bool,
        today: JournalDate,
    ) -> QueryMatches {
        if query.clause.is_none() {
            return self.evaluate_in(None, place, query, keep_children);
        }
        self.refresh_queries(queries);
        let index = queries.index.as_ref().expect("refreshed above");
        self.with_query_graph(index, today, |graph| {
            self.evaluate_in(Some((index, graph)), place, query, keep_children)
        })
    }

    /// Call `f` with the garden as a query sees it. Building it reads every block, so a
    /// caller that runs several queries builds it once.
    pub(super) fn with_query_graph<R>(
        &self,
        index: &ReferenceIndex<PageId>,
        today: JournalDate,
        f: impl FnOnce(&QueryGraph<'_, PageId>) -> R,
    ) -> R {
        let formats = self.journal_formats();
        let resolve = |name: &str| self.query_page(name);
        let sources: BTreeMap<PageId, &GardenDocument> = self
            .documents
            .values()
            .map(|document| (page_of(document.path()), &document.document))
            .collect();
        let journals: BTreeMap<PageId, JournalDate> = self
            .documents
            .values()
            .filter_map(|document| Some((page_of(document.path()), document.journal?)))
            .collect();
        let graph = QueryGraph::new(index, &sources, &journals, &resolve, formats, today);
        f(&graph)
    }

    /// What `query` matches in `garden`, the reference index and the graph built from it.
    /// A query of no clause matches nothing and needs no garden.
    pub(super) fn evaluate_in(
        &self,
        garden: Option<(&ReferenceIndex<PageId>, &QueryGraph<'_, PageId>)>,
        place: Option<(&Path, usize)>,
        query: &SimpleQuery,
        keep_children: bool,
    ) -> QueryMatches {
        let (Some((index, graph)), Some(_)) = (garden, &query.clause) else {
            return if query.returns_pages() {
                QueryMatches::Pages(Vec::new())
            } else {
                QueryMatches::Blocks(Vec::new())
            };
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
        });
        let results = graph.evaluate(
            query,
            &EvaluateOptions {
                own_block,
                keep_children,
                seed: seed(&place.map_or_else(String::new, |(path, start)| {
                    format!("{}#{}", path.display(), start)
                })),
            },
        );
        match results {
            QueryResults::Blocks(blocks) => QueryMatches::Blocks(
                blocks
                    .into_iter()
                    .filter_map(|id| {
                        let PageId::Document(page) = index.page(id) else {
                            return None;
                        };
                        let source = self.documents.get(&**page)?.source();
                        let start = index.block(id).anchor.unwrap_or(0);
                        let end = source[start..]
                            .find('\n')
                            .map_or(source.len(), |at| start + at);
                        Some(Reference {
                            path: page.to_path_buf(),
                            range: SourceRange::new(start, end),
                        })
                    })
                    .collect(),
            ),
            QueryResults::Pages(pages) => QueryMatches::Pages(
                pages
                    .into_iter()
                    .filter_map(|page| match page {
                        PageId::Document(path) => Some(Reference {
                            path: path.to_path_buf(),
                            range: SourceRange::new(0, 0),
                        }),
                        _ => None,
                    })
                    .collect(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_macro_holds_the_cursor_from_its_first_brace_to_after_its_last() {
        let source = "- a\n- see {{query (and [[x]] {{y}})}} and {{embed [[z]]}}\n";
        let start = source.find("{{query").unwrap();
        let end = source.find(" and {{embed").unwrap();
        let found = query_macro_at(source, start).unwrap();
        assert_eq!(found.range, SourceRange::new(start, end));
        assert_eq!(found.text, "(and [[x]] {{y}})");
        assert_eq!(query_macro_at(source, end).unwrap().range.start, start);
        assert_eq!(query_macro_at(source, start - 1), None);
        assert_eq!(query_macro_at(source, end + 1), None);
        assert_eq!(query_macro_at(source, source.find("embed").unwrap()), None);
        assert_eq!(query_macro_at(source, 1), None);
    }

    #[test]
    fn a_macro_without_closing_braces_is_no_query() {
        assert_eq!(query_macro_at("- {{query [[x]]", 5), None);
        assert_eq!(
            query_macro_at("- {{QUERY [[x]]}}", 5).unwrap().text,
            "[[x]]"
        );
        assert_eq!(query_macro_at("- {{queryx [[x]]}}", 5), None);
    }

    #[test]
    fn a_query_block_holds_the_cursor_from_its_bullet_to_the_end_of_its_last_line() {
        let source = "- a\n\t- #+BEGIN_QUERY\n\t  {:query [[x]]}\n\t  #+END_QUERY\n- b\n";
        let start = source.find("#+BEGIN").unwrap();
        let end = source.find("\n- b").unwrap();
        let found = query_block_at(source, start).unwrap();
        assert_eq!(found.range, SourceRange::new(start, end));
        assert_eq!(found.text.trim(), "{:query [[x]]}");
        assert_eq!(
            query_block_at(source, source.find("\t- #").unwrap()),
            Some(found)
        );
        assert!(query_block_at(source, end).is_some());
        assert_eq!(query_block_at(source, end + 1), None);
        assert_eq!(query_block_at(source, 1), None);
    }

    #[test]
    fn a_query_block_needs_its_end_line_and_its_own_line() {
        assert_eq!(
            query_block_at("- #+BEGIN_QUERY\n  {:query [[x]]}\n", 5),
            None
        );
        assert_eq!(
            query_block_at("- see #+BEGIN_QUERY {:query [[x]]} #+END_QUERY", 8),
            None
        );
        let lower = "- #+begin_query\n  {:query [[x]]}\n  #+end_query\n";
        assert_eq!(
            query_block_at(lower, 5).unwrap().text.trim(),
            "{:query [[x]]}"
        );
    }
}
