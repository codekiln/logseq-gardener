//! What an editor shows under a block embed: the embedded block and the children Logseq
//! shows with it, as Logseq 0.10.15 draws `{{embed ((id))}}` in place
//! (`frontend/components/block.cljs`, `block-embed` and `macro-embed-cp`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::hover::{hidden_lines, numbered_block_lines, shown_children};
use super::{GardenIndex, IndexedDocument, OccurrenceKind, SourceRange, Target};
use crate::outline::Outline;

/// How many embeds Logseq draws nested inside the page's own embed before it shows
/// [`EMBED_TOO_DEEP`] instead: `max-depth-of-links` in Logseq's `block.cljs`, which
/// `macro-embed-cp` compares with the depth before it adds one.
pub const EMBED_DEPTH: usize = 5;

/// What Logseq shows in place of an embed nested deeper than [`EMBED_DEPTH`].
pub const EMBED_TOO_DEEP: &str = "Embed depth is too deep";

/// How many lines one embed shows before it ends with `…`. Logseq loads a long embed a page
/// at a time as the reader scrolls; an editor shows the start of it.
pub const EMBED_LINES: usize = 200;

/// The lines to show under one block embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockEmbedView {
    /// Where the embed's `{{` starts.
    pub offset: usize,
    /// The id the embed writes, in lower case.
    pub id: String,
    /// The embedded block, its shown children and the embeds inside them, in reading order.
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
    /// [`EMBED_TOO_DEEP`], in place of an embed nested too deep.
    TooDeep,
    /// `…` after [`EMBED_LINES`] lines.
    More,
}

/// What the lines of one embedded block need from the page that holds it.
struct Page<'a> {
    document: &'a IndexedDocument,
    outline: &'a Outline,
    /// The lines that write a property Logseq hides.
    hidden: &'a BTreeSet<usize>,
    /// The ids of the block embeds the page writes, by line.
    embeds: &'a BTreeMap<usize, Vec<&'a str>>,
}

impl GardenIndex {
    /// The lines to show under each block embed of a document that starts inside `range`,
    /// in source order. An embed of an id that no block writes shows nothing, as in Logseq.
    pub fn block_embeds(&self, path: &Path, range: SourceRange) -> Vec<BlockEmbedView> {
        let Some(document) = self.documents.get(path) else {
            return Vec::new();
        };
        document
            .occurrences
            .iter()
            .filter(|occurrence| {
                occurrence.kind == OccurrenceKind::BlockEmbed
                    && range.start <= occurrence.range.start
                    && occurrence.range.start < range.end.max(range.start + 1)
            })
            .filter_map(|occurrence| {
                let Target::Block(id) = &occurrence.target else {
                    return None;
                };
                let mut lines = Vec::new();
                self.embed_lines(id, 0, "", &mut lines);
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
                Some(BlockEmbedView {
                    offset: occurrence.range.start,
                    id: id.clone(),
                    lines,
                })
            })
            .collect()
    }

    /// Add the lines of the embed of `id` at `level`, 0 for an embed the page writes itself,
    /// each after `prefix`.
    fn embed_lines(&self, id: &str, level: usize, prefix: &str, lines: &mut Vec<EmbedLine>) {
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
        // The ids of the embeds the document writes, by the line each starts on.
        let mut embeds: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
        for occurrence in &document.occurrences {
            if let (OccurrenceKind::BlockEmbed, Target::Block(id)) =
                (occurrence.kind, &occurrence.target)
            {
                let line = document.lines.position(occurrence.range.start).line;
                embeds.entry(line).or_default().push(id);
            }
        }
        let page = Page {
            document,
            outline: &outline,
            hidden: &hidden,
            embeds: &embeds,
        };
        for (depth, position, start) in blocks {
            self.block_embed_lines(&page, (position, start), depth, level, prefix, lines);
        }
    }

    /// Add the lines of one block of an embed, each followed by the embeds it writes.
    fn block_embed_lines(
        &self,
        page: &Page<'_>,
        (position, start): (Option<usize>, usize),
        depth: usize,
        level: usize,
        prefix: &str,
        lines: &mut Vec<EmbedLine>,
    ) {
        let indent = "  ".repeat(depth);
        let numbered =
            numbered_block_lines(page.document, page.outline, position, start, page.hidden);
        // Logseq draws an embedded block without text as an empty box.
        let numbered = if numbered.is_empty() && depth == 0 {
            vec![(usize::MAX, String::new())]
        } else {
            numbered
        };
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
            for id in page.embeds.get(&line).into_iter().flatten() {
                self.embed_lines(id, level + 1, &inner, lines);
            }
        }
    }
}
