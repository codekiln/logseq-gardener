//! What an editor shows under each query of a page, as Logseq 0.10.15 draws a `{{query …}}`
//! macro or a `#+BEGIN_QUERY` block (`frontend/components/query.cljs`, `custom-query*` and
//! `custom-query-inner`): a title with the count of results, then the matching blocks under
//! the title of their page, or the matching pages.
//!
//! Each line that shows a block's or a page's text says where that text is, so an editor can
//! open the page at the line.

use std::path::PathBuf;

use super::embeds::{EMBED_LINES, page_properties_lines};
use super::hover::{hidden_lines, numbered_block_lines, shown_children};
use super::queries::{QueryIndex, QueryMatches, QueryRun, Runnable};
use super::{GardenIndex, IndexedDocument, Reference};
use crate::journals::JournalDate;
use crate::outline::Outline;
use crate::query::QueryTitle;

/// A matching block's position in its page's outline, if it has one, and where it starts.
type Placed = (Option<usize>, usize);

/// What Logseq shows under a query that matches nothing (`:search-item/no-result`).
pub const QUERY_NO_RESULT: &str = "No matched result";

/// The lines to show under one query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryView {
    /// Where the query starts: the macro's first `{`, or `#+BEGIN_QUERY`.
    pub offset: usize,
    /// Where the query ends: after the macro's last `}`, or after `#+END_QUERY`. An editor
    /// draws the lines under the line this offset is on.
    pub end: usize,
    /// The title first, then the results, in reading order.
    pub lines: Vec<QueryLine>,
}

/// One line under a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryLine {
    /// The frame before the text: `┃ `, two spaces for each level of nesting, and `• ` on
    /// a block's first line.
    pub prefix: String,
    pub text: String,
    pub kind: QueryLineKind,
    /// The file and the line, counted from 0, that the text comes from.
    pub place: Option<(PathBuf, usize)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryLineKind {
    /// The query's title and the count of its results.
    Title,
    /// The title of a page: above its matching blocks, or a matching page.
    Page,
    /// The blocks above a matching block, from the top of its page.
    Breadcrumb,
    /// A line of a matching block or of a child it shows.
    Text,
    /// [`QUERY_NO_RESULT`].
    Empty,
    /// Why the query could not run.
    Failed,
    /// `…` after [`EMBED_LINES`] lines.
    More,
}

/// Whether the macro at `start` is a `{{query …}}`.
fn is_query_macro(source: &str, start: usize) -> bool {
    let rest = source[start..].strip_prefix("{{").unwrap_or("");
    let name = rest
        .split(|c: char| c.is_whitespace() || c == '}')
        .next()
        .unwrap_or("");
    name.eq_ignore_ascii_case("query")
}

fn line(
    prefix: &str,
    text: String,
    kind: QueryLineKind,
    place: Option<(PathBuf, usize)>,
) -> QueryLine {
    QueryLine {
        prefix: prefix.to_owned(),
        text,
        kind,
        place,
    }
}

impl GardenIndex {
    /// The lines to show under each query of a document, in source order, with `today` as
    /// the date of relative dates such as `-7d`.
    pub fn query_views(
        &self,
        queries: &mut QueryIndex,
        document: &IndexedDocument,
        today: JournalDate,
    ) -> Vec<QueryView> {
        let source = document.source();
        let mut starts: Vec<usize> = document
            .macros
            .iter()
            .map(|range| range.start)
            .filter(|&start| is_query_macro(source, start))
            .chain(
                document
                    .block_delimiters
                    .iter()
                    .map(|range| range.start)
                    .filter(|&start| {
                        source
                            .get(start..start + "#+BEGIN_QUERY".len())
                            .is_some_and(|text| text.eq_ignore_ascii_case("#+BEGIN_QUERY"))
                    }),
            )
            .collect();
        starts.sort_unstable();
        starts.dedup();
        if starts.is_empty() {
            return Vec::new();
        }
        // One graph for every query of the page: building it reads every block.
        self.refresh_queries(queries);
        let index = queries.index.as_ref().expect("refreshed above");
        self.with_query_graph(index, today, |graph| {
            let mut evaluate =
                |place: Option<(&std::path::Path, usize)>, query: Runnable<'_>| match query {
                    Runnable::Simple(query, keep) => {
                        Ok(self.evaluate_in(Some((index, graph)), place, query, keep))
                    }
                    Runnable::Datalog(map) => self.datalog_in(index, graph, map, place, today),
                };
            starts
                .into_iter()
                .filter_map(|start| {
                    let run = self.run_query_at(document, start, today, &mut evaluate)?;
                    (run.range.start == start).then(|| self.query_view(run))
                })
                .collect()
        })
    }

    fn query_view(&self, run: QueryRun) -> QueryView {
        let frame = "┃ ";
        let shown = !(run.blank || run.collapsed);
        let count = match (&run.matches, shown) {
            (Ok(QueryMatches::Blocks(found) | QueryMatches::Pages(found)), true) => found.len(),
            _ => 0,
        };
        let pages = matches!(run.matches, Ok(QueryMatches::Pages(_)));
        // Logseq shows no title above a `#+BEGIN_QUERY` map without `:title`, only its count.
        let title = match (&run.title, run.simple) {
            (Some(QueryTitle::Text(text) | QueryTitle::Element { text, .. }), _) => text.clone(),
            (None, true) if pages => "Live query for pages".to_owned(),
            (None, true) => "Live query".to_owned(),
            (None, false) => String::new(),
        };
        let count = match count {
            0 => String::new(),
            1 => "1 result".to_owned(),
            n => format!("{n} results"),
        };
        let header = [title, count]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        let mut lines = Vec::new();
        if !header.is_empty() {
            lines.push(line(frame, header, QueryLineKind::Title, None));
        }
        if shown {
            match run.matches {
                Err(failure) => lines.push(line(
                    frame,
                    format!("Query failed: {failure}"),
                    QueryLineKind::Failed,
                    None,
                )),
                Ok(QueryMatches::Blocks(found) | QueryMatches::Pages(found))
                    if found.is_empty() =>
                {
                    lines.push(line(
                        frame,
                        QUERY_NO_RESULT.to_owned(),
                        QueryLineKind::Empty,
                        None,
                    ))
                }
                Ok(QueryMatches::Pages(found)) => {
                    for page in found {
                        let title = self.page_title_of(&page.path);
                        lines.push(line(
                            &format!("{frame}• "),
                            title,
                            QueryLineKind::Page,
                            Some((page.path, 0)),
                        ));
                    }
                }
                Ok(QueryMatches::Blocks(found)) => self.block_lines(found, run.grouped, &mut lines),
            }
        }
        if lines.len() > EMBED_LINES {
            lines.truncate(EMBED_LINES);
            lines.push(line(frame, "…".to_owned(), QueryLineKind::More, None));
        }
        QueryView {
            offset: run.range.start,
            end: run.range.end,
            lines,
        }
    }

    /// A page's title, or its file's name for a page with none.
    fn page_title_of(&self, path: &std::path::Path) -> String {
        self.documents
            .get(path)
            .and_then(|document| document.title.clone())
            .unwrap_or_else(|| {
                path.file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
    }

    /// The matching blocks, with the blocks above them and the children Logseq shows. When
    /// `grouped`, they show under the title of their page, journals newest first as in
    /// Logseq; Logseq leaves the other pages in no set order, and `lsg` sorts them by title.
    fn block_lines(&self, found: Vec<Reference>, grouped: bool, lines: &mut Vec<QueryLine>) {
        let mut groups: Vec<(PathBuf, Vec<usize>)> = Vec::new();
        for reference in found {
            match groups.iter_mut().find(|(path, _)| *path == reference.path) {
                Some((_, starts)) if grouped => starts.push(reference.range.start),
                _ => groups.push((reference.path, vec![reference.range.start])),
            }
        }
        if grouped {
            for (_, starts) in &mut groups {
                starts.sort_unstable();
            }
            groups.sort_by_cached_key(|(path, _)| {
                match self
                    .documents
                    .get(path)
                    .and_then(|document| document.journal)
                {
                    Some(date) => (0, Some(std::cmp::Reverse(date)), String::new()),
                    None => (1, None, self.page_title_of(path).to_lowercase()),
                }
            });
        }
        for (path, starts) in groups {
            if lines.len() > EMBED_LINES {
                return;
            }
            let Some(document) = self.documents.get(&path) else {
                continue;
            };
            if grouped {
                lines.push(line(
                    "┃ ",
                    self.page_title_of(&path),
                    QueryLineKind::Page,
                    Some((path.clone(), 0)),
                ));
            }
            let outline = Outline::from_blocks(&document.document.parsed.blocks);
            let hidden = hidden_lines(document);
            let position_of = |start: usize| {
                outline
                    .blocks
                    .iter()
                    .rposition(|block| block.start.is_some_and(|block_start| block_start <= start))
            };
            if !grouped {
                for start in starts {
                    let position = position_of(start);
                    self.breadcrumb(document, &outline, &hidden, position, true, lines);
                    self.result_lines(document, &outline, &hidden, position, start, lines);
                }
                continue;
            }
            // Logseq groups a page's results by their parent block, the results at the top
            // level first, and draws one breadcrumb above each group (`->hiccup`).
            let mut by_parent: Vec<(Option<usize>, Vec<Placed>)> = Vec::new();
            for start in starts {
                let position = position_of(start);
                let parent = position.and_then(|position| outline.blocks[position].parent);
                match by_parent.iter_mut().find(|(key, _)| *key == parent) {
                    Some((_, results)) => results.push((position, start)),
                    None => by_parent.push((parent, vec![(position, start)])),
                }
            }
            by_parent.sort_by_key(|(parent, _)| parent.is_some());
            for (_, results) in by_parent {
                self.breadcrumb(document, &outline, &hidden, results[0].0, false, lines);
                for (position, start) in results {
                    self.result_lines(document, &outline, &hidden, position, start, lines);
                }
            }
        }
    }

    /// The blocks above the block at `position`, from the top of its page, as one line; with
    /// `page`, the page's title first. Nothing for a block at the top level without `page`.
    fn breadcrumb(
        &self,
        document: &IndexedDocument,
        outline: &Outline,
        hidden: &std::collections::BTreeSet<usize>,
        position: Option<usize>,
        page: bool,
        lines: &mut Vec<QueryLine>,
    ) {
        let path = document.path().to_path_buf();
        let first_line = |position: usize| -> Option<String> {
            let block_start = outline.blocks[position].start?;
            numbered_block_lines(document, outline, Some(position), block_start, hidden)
                .into_iter()
                .next()
                .map(|(_, text)| text)
        };
        let mut crumbs = Vec::new();
        let mut parent = position.and_then(|position| outline.blocks[position].parent);
        while let Some(at) = parent {
            crumbs.push(first_line(at).unwrap_or_default());
            parent = outline.blocks[at].parent;
        }
        if page {
            crumbs.push(self.page_title_of(&path));
        }
        crumbs.reverse();
        if crumbs.is_empty() {
            return;
        }
        let line_of_parent = position
            .and_then(|position| outline.blocks[position].parent)
            .and_then(|parent| outline.blocks[parent].start)
            .map_or(0, |offset| document.lines.position(offset).line);
        lines.push(line(
            "┃ ",
            crumbs.join(" › "),
            QueryLineKind::Breadcrumb,
            Some((path, line_of_parent)),
        ));
    }

    /// One matching block at `position`, starting at `start`: its lines and the children
    /// Logseq shows.
    fn result_lines(
        &self,
        document: &IndexedDocument,
        outline: &Outline,
        hidden: &std::collections::BTreeSet<usize>,
        position: Option<usize>,
        start: usize,
        lines: &mut Vec<QueryLine>,
    ) {
        let path = document.path().to_path_buf();
        let mut blocks = vec![(0, position, start)];
        if let Some(position) = position {
            blocks.extend(shown_children(outline, position).into_iter().filter_map(
                |(depth, child)| Some((depth + 1, Some(child), outline.blocks[child].start?)),
            ));
        }
        for (depth, position, block_start) in blocks {
            let indent = "  ".repeat(depth);
            // A page's properties before its first bullet are its first block.
            let numbered = match position {
                None => page_properties_lines(document, outline, hidden),
                Some(_) => numbered_block_lines(document, outline, position, block_start, hidden),
            };
            for (k, (number, text)) in numbered.into_iter().enumerate() {
                if lines.len() > EMBED_LINES {
                    return;
                }
                let bullet = if k == 0 { "• " } else { "  " };
                lines.push(line(
                    &format!("┃ {indent}{bullet}"),
                    text,
                    QueryLineKind::Text,
                    Some((path.clone(), number)),
                ));
            }
        }
    }
}
