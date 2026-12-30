//! What an editor shows under an embed, as Logseq 0.10.15 draws `{{embed ((id))}}` and
//! `{{embed [[Page]]}}` in place (`frontend/components/block.cljs`, `block-embed`,
//! `page-embed` and `macro-embed-cp`): the embedded block and the children Logseq shows with
//! it, or the embedded page's title followed by its blocks.
//!
//! A query in an embedded block shows its results under its line, as Logseq's `macro-cp`
//! draws a query with no check for an embed. The query runs as its own block on the embedded
//! page: `block-embed` and `page-embed` render each embedded block with its own `:block`,
//! which `custom-query` takes as the query's block.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::hover::{hidden_lines, numbered_block_lines, shown_children};
use super::queries::QueryIndex;
use super::query_views::{QueryLineKind, QueryView};
use super::{GardenIndex, IndexedDocument, OccurrenceKind, PageId, SourceRange, Target};
use crate::ast::Block;
use crate::journals::JournalDate;
use crate::outline::Outline;
use crate::page_names::{page_alias_spellings, reference_key, remove_boundary_slashes};
use crate::page_properties::is_hidden_page_property;

/// How many embeds Logseq draws nested inside the page's own embed before it shows
/// [`EMBED_TOO_DEEP`] instead: `max-depth-of-links` in Logseq's `block.cljs`, which
/// `macro-embed-cp` compares with the depth before it adds one.
pub const EMBED_DEPTH: usize = 5;

/// What Logseq shows in place of an embed nested deeper than [`EMBED_DEPTH`].
pub const EMBED_TOO_DEEP: &str = "Embed depth is too deep";

/// How many lines one embed shows before it ends with `…`. Logseq loads a long embed a page
/// at a time as the reader scrolls; an editor shows the start of it.
pub const EMBED_LINES: usize = 200;

/// What an embed names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmbedTarget {
    /// A block, by its id in lower case.
    Block(String),
    /// A page, by the name written.
    Page(String),
}

/// The lines to show under one embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedView {
    /// Where the embed's `{{` starts.
    pub offset: usize,
    pub target: EmbedTarget,
    /// For a block embed, the embedded block, its shown children and the embeds inside them;
    /// for a page embed, the page's title and then its blocks; in reading order.
    pub lines: Vec<EmbedLine>,
}

/// One line of an embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedLine {
    /// The frame before the text: a `┃ ` for each embed the line sits in, two spaces for
    /// each level of nesting, and `• ` on a block's first line.
    pub prefix: String,
    /// The line as the page writes it, without the block's indentation and dash.
    pub text: String,
    pub kind: EmbedLineKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbedLineKind {
    /// A line of a block.
    Text,
    /// The title of an embedded page, which Logseq shows above the page's blocks.
    Title,
    /// [`EMBED_TOO_DEEP`], in place of an embed nested too deep.
    TooDeep,
    /// `…` after [`EMBED_LINES`] lines.
    More,
    /// A line of the results of a query in an embedded block, under the query's last line.
    Query(QueryLineKind),
}

/// What runs the queries of the embedded pages: the query index, the date of relative dates
/// such as `-7d`, and the offset from UTC that times show in.
pub struct EmbedQueries<'a> {
    pub queries: &'a mut QueryIndex,
    pub today: JournalDate,
    pub utc_offset: i64,
}

/// What the embeds a page writes name, by the line each starts on.
type EmbedsByLine = BTreeMap<usize, Vec<EmbedTarget>>;

/// The views of a page's queries, by the line each query ends on.
type QueriesByLine = BTreeMap<usize, Vec<QueryView>>;

/// Where an embed sits: the document the editor shows, and the page of the embed directly
/// around it, when that embed is a page embed. Logseq shows only the title of a page embedded
/// in either one (`page-embed` compares the name with the current page and with the `:id` the
/// nearest embed sets); a longer cycle runs until the depth limit, as in Logseq.
struct Context<'a, 'q> {
    current: &'a Path,
    enclosing: Option<PathBuf>,
    /// What runs the embedded pages' queries, or `None` to show each query's lines as the
    /// page writes them.
    queries: Option<&'a mut EmbedQueries<'q>>,
    /// The views of each embedded page's queries, run once for each page.
    views: BTreeMap<PathBuf, QueriesByLine>,
}

/// What an embed occurrence names, or `None` for an occurrence that isn't an embed.
fn embed_target(kind: OccurrenceKind, target: &Target) -> Option<EmbedTarget> {
    match (kind, target) {
        (OccurrenceKind::BlockEmbed, Target::Block(id)) => Some(EmbedTarget::Block(id.clone())),
        (OccurrenceKind::PageEmbed, Target::Page(name)) => Some(EmbedTarget::Page(name.clone())),
        _ => None,
    }
}

/// The lines before a page's first bullet that Logseq shows as the page's first block: its
/// page properties, without the ones Logseq hides, such as `title::`.
pub(super) fn page_properties_lines(
    document: &IndexedDocument,
    outline: &Outline,
    hidden: &BTreeSet<usize>,
) -> Vec<(usize, String)> {
    if !matches!(
        document.document.parsed.blocks.first(),
        Some(Block::Properties { .. })
    ) {
        return Vec::new();
    }
    let end = outline
        .blocks
        .first()
        .and_then(|block| block.start)
        .map_or_else(
            || document.lines.line_count(),
            |start| document.lines.position(start).line,
        );
    (0..end)
        .filter(|line| !hidden.contains(line))
        .filter_map(|line| {
            let (start, end) = document.lines.line_range(line, document.source());
            let text = document.source()[start..end].trim();
            let key = text.split_once("::").map(|(key, _)| key);
            (!text.is_empty() && !key.is_some_and(is_hidden_page_property))
                .then(|| (line, text.to_owned()))
        })
        .collect()
}

fn embeds_by_line(document: &IndexedDocument) -> EmbedsByLine {
    let mut embeds = EmbedsByLine::new();
    for occurrence in &document.occurrences {
        if let Some(target) = embed_target(occurrence.kind, &occurrence.target) {
            let line = document.lines.position(occurrence.range.start).line;
            embeds.entry(line).or_default().push(target);
        }
    }
    embeds
}

impl GardenIndex {
    /// The lines to show under each embed of a document that starts inside `range`, in
    /// source order. A block embed of an id that no block writes shows nothing, as in
    /// Logseq; a page embed always shows at least the page's title.
    pub fn embeds(&self, path: &Path, range: SourceRange) -> Vec<EmbedView> {
        self.embeds_with(path, range, None)
    }

    /// [`Self::embeds`], with the results of each query in an embedded block under the
    /// query's last line, the query run as its own block on the embedded page.
    pub fn embeds_with_queries(
        &self,
        path: &Path,
        range: SourceRange,
        queries: &mut EmbedQueries<'_>,
    ) -> Vec<EmbedView> {
        self.embeds_with(path, range, Some(queries))
    }

    fn embeds_with(
        &self,
        path: &Path,
        range: SourceRange,
        mut queries: Option<&mut EmbedQueries<'_>>,
    ) -> Vec<EmbedView> {
        let mut views = BTreeMap::new();
        let Some(document) = self.documents.get(path) else {
            return Vec::new();
        };
        document
            .occurrences
            .iter()
            .filter(|occurrence| {
                range.start <= occurrence.range.start
                    && occurrence.range.start < range.end.max(range.start + 1)
            })
            .filter_map(|occurrence| {
                let target = embed_target(occurrence.kind, &occurrence.target)?;
                let mut lines = Vec::new();
                let mut context = Context {
                    current: path,
                    enclosing: None,
                    queries: queries.as_deref_mut(),
                    views: std::mem::take(&mut views),
                };
                self.embed_lines(&target, 0, "", &mut context, &mut lines);
                views = context.views;
                if lines.is_empty() {
                    return None;
                }
                if lines.len() > EMBED_LINES {
                    lines.truncate(EMBED_LINES);
                    lines.push(EmbedLine {
                        prefix: "┃ ".to_owned(),
                        text: "…".to_owned(),
                        kind: EmbedLineKind::More,
                    });
                }
                Some(EmbedView {
                    offset: occurrence.range.start,
                    target,
                    lines,
                })
            })
            .collect()
    }

    /// Add the lines of the embed of `target` at `level`, 0 for an embed the page writes
    /// itself, each after `prefix`.
    fn embed_lines(
        &self,
        target: &EmbedTarget,
        level: usize,
        prefix: &str,
        context: &mut Context<'_, '_>,
        lines: &mut Vec<EmbedLine>,
    ) {
        if lines.len() > EMBED_LINES {
            return;
        }
        if level > EMBED_DEPTH {
            lines.push(EmbedLine {
                prefix: prefix.to_owned(),
                text: EMBED_TOO_DEEP.to_owned(),
                kind: EmbedLineKind::TooDeep,
            });
            return;
        }
        match target {
            EmbedTarget::Block(id) => self.block_lines_of_embed(id, level, prefix, context, lines),
            EmbedTarget::Page(name) => {
                self.page_lines_of_embed(name, level, prefix, context, lines)
            }
        }
    }

    /// The block Logseq gives `id` and the children it shows, as `block-embed` draws them.
    fn block_lines_of_embed(
        &self,
        id: &str,
        level: usize,
        prefix: &str,
        context: &mut Context<'_, '_>,
        lines: &mut Vec<EmbedLine>,
    ) {
        let Some(location) = self.block(id) else {
            return;
        };
        let document = location.document;
        let outline = Outline::from_blocks(&document.document.parsed.blocks);
        let position = outline
            .blocks
            .iter()
            .position(|block| block.start == Some(location.site.block_start));
        let mut blocks = vec![(0, position, location.site.block_start)];
        if let Some(position) = position {
            blocks.extend(shown_children(&outline, position).into_iter().filter_map(
                |(depth, child)| Some((depth + 1, Some(child), outline.blocks[child].start?)),
            ));
        }
        let hidden = hidden_lines(document);
        let embeds = embeds_by_line(document);
        let enclosing = context.enclosing.take();
        for (depth, position, start) in blocks {
            let numbered = numbered_block_lines(document, &outline, position, start, &hidden);
            // Logseq draws an embedded block without text as an empty box.
            let numbered = if numbered.is_empty() && depth == 0 {
                vec![(usize::MAX, String::new())]
            } else {
                numbered
            };
            self.block_embed_lines(
                document, &embeds, numbered, depth, level, prefix, context, lines,
            );
        }
        context.enclosing = enclosing;
    }

    /// The page a name leads to, as `page-embed` draws it: the page's title, then, unless the
    /// page is the one the editor shows or the page of the embed directly around this one, its
    /// blocks.
    fn page_lines_of_embed(
        &self,
        name: &str,
        level: usize,
        prefix: &str,
        context: &mut Context<'_, '_>,
        lines: &mut Vec<EmbedLine>,
    ) {
        let page = self.page_id(name);
        // Logseq's `page-embed` finds the page by the name written, with no step from an
        // alias to its page (`model/get-page`), and an alias's own page has no blocks. So an
        // embed through an alias shows the alias as its title and nothing more.
        let document = match &page {
            PageId::Document(path) => self.documents.get(&**path).filter(|document| {
                page_alias_spellings(&document.document, document.title.as_deref().unwrap_or(""))
                    .iter()
                    .all(|alias| reference_key(alias) != reference_key(name))
            }),
            _ => None,
        };
        let title = match (&page, document) {
            (_, Some(document)) => document
                .title
                .clone()
                .unwrap_or_else(|| remove_boundary_slashes(name).to_owned()),
            (PageId::Journal(date), None) => self.journal_formats.title.format(*date),
            _ => remove_boundary_slashes(name).to_owned(),
        };
        lines.push(EmbedLine {
            prefix: format!("{prefix}┃ "),
            text: title,
            kind: EmbedLineKind::Title,
        });
        let Some(document) = document else {
            return;
        };
        let path = document.path().to_path_buf();
        if path == context.current || context.enclosing.as_ref() == Some(&path) {
            return;
        }
        let outline = Outline::from_blocks(&document.document.parsed.blocks);
        let hidden = hidden_lines(document);
        let embeds = embeds_by_line(document);
        let enclosing = context.enclosing.replace(path);
        let properties = page_properties_lines(document, &outline, &hidden);
        if !properties.is_empty() {
            self.block_embed_lines(
                document, &embeds, properties, 0, level, prefix, context, lines,
            );
        }
        for (position, block) in outline.blocks.iter().enumerate() {
            if block.depth != 1 {
                continue;
            }
            let rows = std::iter::once((0, position)).chain(
                shown_children(&outline, position)
                    .into_iter()
                    .map(|(depth, child)| (depth + 1, child)),
            );
            for (depth, position) in rows {
                let Some(start) = outline.blocks[position].start else {
                    continue;
                };
                let numbered =
                    numbered_block_lines(document, &outline, Some(position), start, &hidden);
                self.block_embed_lines(
                    document, &embeds, numbered, depth, level, prefix, context, lines,
                );
            }
        }
        context.enclosing = enclosing;
    }

    /// The views of the queries of `document` by the line each ends on, run once for each
    /// document, or nothing when no [`EmbedQueries`] runs them.
    fn queries_by_line<'c>(
        &self,
        document: &IndexedDocument,
        context: &'c mut Context<'_, '_>,
    ) -> Option<&'c QueriesByLine> {
        let path = document.path();
        if !context.views.contains_key(path) {
            let runner = context.queries.as_deref_mut()?;
            let mut by_line = QueriesByLine::new();
            for view in self.query_views(runner.queries, document, runner.today, runner.utc_offset)
            {
                let line = document.lines.position(view.end).line;
                by_line.entry(line).or_default().push(view);
            }
            context.views.insert(path.to_path_buf(), by_line);
        }
        context.views.get(path)
    }

    /// Add the lines of one block of an embed, each followed by the embeds `embeds` says the
    /// line writes and the results of each query that ends on the line.
    #[allow(clippy::too_many_arguments)]
    fn block_embed_lines(
        &self,
        document: &IndexedDocument,
        embeds: &EmbedsByLine,
        numbered: Vec<(usize, String)>,
        depth: usize,
        level: usize,
        prefix: &str,
        context: &mut Context<'_, '_>,
        lines: &mut Vec<EmbedLine>,
    ) {
        let indent = "  ".repeat(depth);
        for (k, (line, text)) in numbered.into_iter().enumerate() {
            if lines.len() > EMBED_LINES {
                return;
            }
            let bullet = if k == 0 { "• " } else { "  " };
            lines.push(EmbedLine {
                prefix: format!("{prefix}┃ {indent}{bullet}"),
                text,
                kind: EmbedLineKind::Text,
            });
            let inner = format!("{prefix}┃ {indent}  ");
            for target in embeds.get(&line).into_iter().flatten() {
                self.embed_lines(target, level + 1, &inner, context, lines);
            }
            let results = self
                .queries_by_line(document, context)
                .and_then(|by_line| by_line.get(&line))
                .into_iter()
                .flatten()
                .flat_map(|view| &view.lines)
                .map(|query| EmbedLine {
                    prefix: format!("{inner}{}", query.prefix),
                    text: query.text.clone(),
                    kind: EmbedLineKind::Query(query.kind),
                })
                .collect::<Vec<_>>();
            lines.extend(results);
        }
    }
}
