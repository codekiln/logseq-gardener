//! What a `{{query …}}` macro matches: the blocks or pages of the garden, found with the
//! simple query evaluator the publisher uses.
//!
//! Reading every document's references takes about a second on a garden of ten thousand
//! pages, so a [`QueryIndex`] keeps them between queries. The caller marks each document
//! that changed, and the next query reads only those again.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{GardenIndex, PageId, Reference, SourceRange};
use crate::garden::GardenDocument;
use crate::journals::JournalDate;
use crate::query::{EvaluateOptions, QueryError, QueryGraph, QueryResults, parse_simple, seed};
use crate::references::{Contribution, PageEntry, ReferenceIndex};

/// A `{{query …}}` macro in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryMacro {
    /// From the first `{` to the last `}`.
    pub range: SourceRange,
    /// The query between the macro's name and its closing braces, trimmed.
    pub text: String,
}

/// What a query matches, in Logseq's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryMatches {
    /// Each matching block's first line.
    Blocks(Vec<Reference>),
    /// The start of each matching page's file. A page without a file has no place.
    Pages(Vec<Reference>),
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

/// The `{{query …}}` macro on the line of `offset` whose braces hold `offset`, with a
/// cursor just after the closing braces counting.
pub fn query_macro_at(source: &str, offset: usize) -> Option<QueryMacro> {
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
        if rest[..name_end].eq_ignore_ascii_case("query")
            && let Some(end) = macro_end(line, start)
        {
            if line_start + start <= offset && offset <= line_start + end {
                return Some(QueryMacro {
                    range: SourceRange::new(line_start + start, line_start + end),
                    text: line[start + 2 + name_end..end - 2].trim().to_owned(),
                });
            }
            from = end;
            continue;
        }
        from = start + 2;
    }
    None
}

/// Every document's references as a query reads them, kept between queries.
#[derive(Default)]
pub struct QueryIndex {
    index: Option<ReferenceIndex<PageId>>,
    /// Each document's title and aliases when the index was built. A change to them can
    /// change what any link names, so it builds the index again.
    names: BTreeMap<PathBuf, (Option<String>, Vec<String>)>,
    /// The documents that changed since the last query.
    changed: BTreeSet<PathBuf>,
}

impl QueryIndex {
    /// Read one document again before the next query.
    pub fn changed(&mut self, path: &Path) {
        self.changed.insert(path.to_path_buf());
    }

    /// Read every document again before the next query.
    pub fn changed_all(&mut self) {
        self.index = None;
    }
}

fn page_of(path: &Path) -> PageId {
    PageId::Document(path.to_path_buf())
}

impl GardenIndex {
    /// The page a written name or alias names, or `None` for an ambiguous name.
    fn query_page(&self, name: &str) -> Option<PageId> {
        match self.page_id(name) {
            PageId::Ambiguous(_) => None,
            page => Some(page),
        }
    }

    fn contribution(&self, document: &super::IndexedDocument) -> Contribution<PageId> {
        let resolve = |name: &str| self.query_page(name);
        Contribution::from_document(page_of(document.path()), &document.document, &resolve, None)
    }

    fn query_names(&self) -> BTreeMap<PathBuf, (Option<String>, Vec<String>)> {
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

    /// Bring `queries` up to date with the documents marked as changed.
    fn refresh_queries(&self, queries: &mut QueryIndex) {
        let changed = std::mem::take(&mut queries.changed);
        let renamed = changed.iter().any(|path| {
            let now = self
                .documents
                .get(path)
                .map(|document| (document.title.clone(), document.aliases.clone()));
            now != queries.names.get(path).cloned()
        });
        if let (Some(index), false) = (&mut queries.index, renamed) {
            for path in &changed {
                if let Some(document) = self.documents.get(path) {
                    index.replace(self.contribution(document));
                }
            }
            return;
        }
        let entries = self.documents.values().filter_map(|document| {
            Some(PageEntry {
                id: page_of(document.path()),
                title: document.title.clone()?,
                aliases: document.aliases.clone(),
            })
        });
        let contributions = self
            .documents
            .values()
            .map(|document| self.contribution(document))
            .collect();
        queries.index = Some(ReferenceIndex::build(entries, contributions));
        queries.names = self.query_names();
    }

    /// What the `{{query …}}` macro at `offset` matches, with `today` as the date of
    /// relative dates such as `-7d`. `None` when no query macro holds the offset. The
    /// query's own block and any match whose parent block also matches are left out, as
    /// Logseq lists them.
    pub fn query_matches(
        &self,
        queries: &mut QueryIndex,
        path: &Path,
        offset: usize,
        today: JournalDate,
    ) -> Option<Result<QueryMatches, QueryError>> {
        let document = self.documents.get(path)?;
        let found = query_macro_at(document.source(), offset)?;
        Some(self.evaluate_query(queries, path, &found, today))
    }

    fn evaluate_query(
        &self,
        queries: &mut QueryIndex,
        path: &Path,
        found: &QueryMacro,
        today: JournalDate,
    ) -> Result<QueryMatches, QueryError> {
        let formats = self.journal_formats();
        let query = parse_simple(&found.text, today, formats)?;
        if query.clause.is_none() {
            return Ok(if query.returns_pages() {
                QueryMatches::Pages(Vec::new())
            } else {
                QueryMatches::Blocks(Vec::new())
            });
        }
        self.refresh_queries(queries);
        let index = queries.index.as_ref().expect("refreshed above");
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
        let own_block = index
            .blocks_of(&page_of(path))
            .into_iter()
            .filter(|id| {
                index
                    .block(*id)
                    .anchor
                    .is_some_and(|anchor| anchor <= found.range.start)
            })
            .max_by_key(|id| index.block(*id).anchor);
        let results = graph.evaluate(
            &query,
            &EvaluateOptions {
                own_block,
                keep_children: false,
                seed: seed(&format!("{}#{}", path.display(), found.range.start)),
            },
        );
        Ok(match results {
            QueryResults::Blocks(blocks) => QueryMatches::Blocks(
                blocks
                    .into_iter()
                    .filter_map(|id| {
                        let PageId::Document(page) = index.page(id) else {
                            return None;
                        };
                        let source = self.documents.get(page)?.source();
                        let start = index.block(id).anchor.unwrap_or(0);
                        let end = source[start..]
                            .find('\n')
                            .map_or(source.len(), |at| start + at);
                        Some(Reference {
                            path: page.clone(),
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
                            path,
                            range: SourceRange::new(0, 0),
                        }),
                        _ => None,
                    })
                    .collect(),
            ),
        })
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
}
