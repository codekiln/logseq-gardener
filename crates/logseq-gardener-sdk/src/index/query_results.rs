//! The blocks a query matches, each with the lines it holds in its page, so an editor can
//! show them for editing and write each one back to its page. Logseq 0.10.15 draws a
//! query's results with the block component of a page, so a click on a result edits the
//! block there and the change goes to the block's own page
//! (`frontend/components/query.cljs`, `custom-query-inner`).

use std::path::PathBuf;

use super::queries::{QueryIndex, QueryMatches};
use super::query_tables;
use super::query_views::query_block;
use super::{GardenIndex, IndexedDocument, SourceRange, TreeBlock, block_tree};
use crate::journals::JournalDate;
use crate::query::QueryTitle;

/// A query's matching blocks, in the order Logseq shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryResults {
    /// The query's title, such as `Live query` for a `{{query}}` or a map's `:title`.
    pub title: String,
    pub blocks: Vec<QueryResultBlock>,
}

/// One matching block with its children, as the lines of its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryResultBlock {
    pub path: PathBuf,
    /// The title of the block's page.
    pub page: String,
    /// The first line of each block above it, from the top of its page.
    pub breadcrumb: Vec<String>,
    /// The block's first line in its page, counted from 0.
    pub start: usize,
    /// The block's lines and its children's, as the page holds them, indentation included.
    pub lines: Vec<String>,
}

/// Why a query has no blocks to edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryResultsRefusal {
    /// No query's block holds the position.
    NoQuery,
    /// The query matches pages, which Logseq lists by name and edits nowhere in the list.
    Pages,
    /// The query finds values, such as a count, which belong to no block.
    Values,
    /// The query could not run, and why.
    Failed(String),
}

impl std::fmt::Display for QueryResultsRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoQuery => write!(f, "no query's block holds the cursor"),
            Self::Pages => write!(
                f,
                "the query matches pages, and Logseq edits only blocks in a query's results"
            ),
            Self::Values => write!(
                f,
                "the query finds values, and Logseq edits only blocks in a query's results"
            ),
            Self::Failed(why) => write!(f, "the query failed: {why}"),
        }
    }
}

/// The block of `blocks`, or of their children, whose first line starts at `start`.
fn block_starting(blocks: &[TreeBlock], start: usize) -> Option<&TreeBlock> {
    for block in blocks {
        if block.range.start == start {
            return Some(block);
        }
        if block.range.start < start && start <= block.range.end {
            return block_starting(&block.children, start);
        }
    }
    None
}

impl GardenIndex {
    /// The blocks the query whose block holds `offset` in `document` matches, with `today`
    /// as the date of relative dates such as `-7d`. A block that another result holds, such
    /// as a child of a matching block, shows inside that result and not again.
    pub fn query_results(
        &self,
        queries: &mut QueryIndex,
        document: &IndexedDocument,
        offset: usize,
        today: JournalDate,
    ) -> Result<QueryResults, QueryResultsRefusal> {
        let found = self
            .query_runs(queries, document, today, |run, _, _| {
                let block = query_block(document, run.range.start);
                query_tables::holds(&block, offset, run.range).then_some(run)
            })
            .into_iter()
            .next()
            .ok_or(QueryResultsRefusal::NoQuery)?;
        let pages = matches!(found.matches, Ok(QueryMatches::Pages(_)));
        let title = match (&found.title, found.simple) {
            (Some(QueryTitle::Text(text) | QueryTitle::Element { text, .. }), _) => text.clone(),
            (None, true) if pages => "Live query for pages".to_owned(),
            _ => "Live query".to_owned(),
        };
        let matched = match found.matches {
            Ok(QueryMatches::Blocks(matched)) => matched,
            Ok(QueryMatches::Pages(_)) => return Err(QueryResultsRefusal::Pages),
            Ok(QueryMatches::Values(_)) => return Err(QueryResultsRefusal::Values),
            Err(failure) => return Err(QueryResultsRefusal::Failed(failure.to_string())),
        };
        let groups = self.result_groups(matched, found.grouped);
        // Every result's lines by page, so a result inside another of its page is left out,
        // in whatever order the query lists them.
        let mut ranges: std::collections::HashMap<PathBuf, Vec<SourceRange>> =
            std::collections::HashMap::new();
        for (path, starts) in &groups {
            let Some(page_document) = self.documents.get(path) else {
                continue;
            };
            let source = page_document.source();
            let tree = block_tree(source);
            let found = ranges.entry(path.clone()).or_default();
            found.extend(
                starts
                    .iter()
                    .map(|&start| result_range(source, &tree, start)),
            );
        }
        let mut emitted: Vec<(PathBuf, SourceRange)> = Vec::new();
        let mut blocks = Vec::new();
        for (path, starts) in groups {
            let Some(page_document) = self.documents.get(&path) else {
                continue;
            };
            let source = page_document.source();
            let tree = block_tree(source);
            let line_end = |at: usize| {
                source[at.min(source.len())..]
                    .find('\n')
                    .map_or(source.len(), |n| at + n)
            };
            // Logseq shows a page's results by their parent block, the results at the top
            // level first (`->hiccup`).
            let mut by_parent: Vec<(Option<usize>, Vec<QueryResultBlock>)> = Vec::new();
            for start in starts {
                let range = result_range(source, &tree, start);
                let inside = ranges.get(&path).is_some_and(|others| {
                    others.iter().any(|other| {
                        *other != range && other.start <= range.start && range.end <= other.end
                    })
                });
                if inside || emitted.contains(&(path.clone(), range)) {
                    continue;
                }
                emitted.push((path.clone(), range));
                let text = &source[range.start..line_end(range.end)];
                let lines = text
                    .split('\n')
                    .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
                    .collect();
                let (crumbs, parent) = breadcrumb(&tree.blocks, range.start);
                let block = QueryResultBlock {
                    page: self.page_title_of(&path),
                    breadcrumb: crumbs,
                    start: page_document.lines.position(range.start).line,
                    lines,
                    path: path.clone(),
                };
                let parent = parent.filter(|_| found.grouped);
                match by_parent.iter_mut().find(|(key, _)| *key == parent) {
                    Some((_, group)) => group.push(block),
                    None => by_parent.push((parent, vec![block])),
                }
            }
            by_parent.sort_by_key(|(parent, _)| parent.is_some());
            blocks.extend(by_parent.into_iter().flat_map(|(_, group)| group));
        }
        Ok(QueryResults { title, blocks })
    }
}

/// The lines of the result that starts at `start`: its block with its children, the page's
/// properties for a result before the first bullet, or else its one line.
fn result_range(source: &str, tree: &super::BlockTree, start: usize) -> SourceRange {
    let first = source[..start.min(source.len())]
        .rfind('\n')
        .map_or(0, |n| n + 1);
    if let Some(block) = block_starting(&tree.blocks, first) {
        return block.range;
    }
    if let Some(properties) = tree.properties
        && properties.start <= start
        && start <= properties.end
    {
        let from = source[..properties.start].rfind('\n').map_or(0, |n| n + 1);
        return SourceRange::new(from, properties.end);
    }
    let end = source[start.min(source.len())..]
        .find('\n')
        .map_or(source.len(), |n| start + n);
    SourceRange::new(first, end)
}

/// The first line of each block above the block that starts at `start`, from the top, and
/// where its parent starts.
fn breadcrumb(blocks: &[TreeBlock], start: usize) -> (Vec<String>, Option<usize>) {
    let mut crumbs = Vec::new();
    let mut parent_start = None;
    let mut level = blocks;
    while let Some(parent) = level
        .iter()
        .find(|block| block.range.start < start && start <= block.range.end)
    {
        crumbs.push(parent.first_line.clone());
        parent_start = Some(parent.range.start);
        level = &parent.children;
    }
    (crumbs, parent_start)
}
