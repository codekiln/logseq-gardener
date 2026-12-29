//! The blocks that a page's linked references show, as Logseq 0.10.15 draws them: each block
//! that names the page, under a breadcrumb of its nearest ancestors, with the children it
//! shows, grouped by page, journals newest first
//! ([`references*`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L185-L240),
//! [`->hiccup`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L3489-L3560),
//! [`breadcrumb`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2564-L2581)).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use super::embeds::page_properties_lines;
use super::hover::{hidden_lines, numbered_block_lines};
use super::{EMBED_LINES, GardenIndex, IndexedDocument, Reference};
use crate::outline::Outline;

/// How many of a block's nearest ancestors its breadcrumb shows, as Logseq's `breadcrumb`
/// shows by default.
pub const BREADCRUMB_ANCESTORS: usize = 3;

/// A block that names a page, with what Logseq's linked references show of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceBlock {
    /// The referencing page's path relative to the garden root.
    pub path: PathBuf,
    /// The first reference in the block, for an editor to open the block at the name.
    pub reference: Reference,
    /// The nearest ancestors, outermost first, each its line and its first line of text.
    pub breadcrumb: Vec<(usize, String)>,
    /// Whether older ancestors come before the breadcrumb, which Logseq shows as `…`.
    pub more_ancestors: bool,
    /// The block's lines and those of its shown children, in reading order.
    pub lines: Vec<ReferenceLine>,
}

/// One line of a referencing block or of one of its children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceLine {
    /// The line of the page's file, counted from 0.
    pub line: usize,
    /// 0 for the referencing block, 1 for its children, and so on.
    pub depth: usize,
    /// Whether the line is the first line of a block, where Logseq draws the bullet.
    pub bullet: bool,
    /// The line as the page writes it, without the block's indentation and dash.
    pub text: String,
    /// Whether the line stands for lines left out after [`EMBED_LINES`] lines.
    pub more: bool,
}

/// A page's outline and the lines Logseq hides, read once for every reference in it.
struct Page<'a> {
    rank: usize,
    document: &'a IndexedDocument,
    outline: Outline,
    hidden: BTreeSet<usize>,
}

impl GardenIndex {
    /// The blocks that hold `references`, each once, grouped by page: journals newest first,
    /// then the other pages in the order `references` names them. Within a page, blocks at the
    /// top level come first, then nested ones, each in source order, as Logseq lists them.
    pub fn reference_blocks(&self, references: &[Reference]) -> Vec<ReferenceBlock> {
        let mut pages: HashMap<&PathBuf, Page<'_>> = HashMap::new();
        let mut order: Vec<&PathBuf> = Vec::new();
        // Each block as (page, top level, block start), with its first reference.
        let mut seen = HashSet::new();
        let mut found: Vec<(usize, bool, usize, Option<usize>, &Reference)> = Vec::new();
        for reference in references {
            let Some(document) = self.documents.get(&reference.path) else {
                continue;
            };
            let page = pages.entry(&reference.path).or_insert_with(|| {
                order.push(&reference.path);
                Page {
                    rank: order.len() - 1,
                    document,
                    outline: Outline::from_blocks(&document.document.parsed.blocks),
                    hidden: hidden_lines(document),
                }
            });
            let rank = page.rank;
            // The innermost block holds the reference: the last bullet that starts before it.
            // A name before the first bullet sits in the page's properties.
            let position = page.outline.blocks.iter().rposition(|block| {
                block
                    .start
                    .is_some_and(|start| start <= reference.range.start)
            });
            let start = position.and_then(|position| page.outline.blocks[position].start);
            if !seen.insert((rank, start)) {
                continue;
            }
            let top = position.is_none_or(|position| page.outline.blocks[position].depth == 1);
            found.push((rank, top, start.unwrap_or(0), position, reference));
        }
        let journal = |rank: usize| pages[order[rank]].document.journal;
        found.sort_by(|a, b| {
            journal(b.0)
                .cmp(&journal(a.0))
                .then(a.0.cmp(&b.0))
                .then(b.1.cmp(&a.1))
                .then(a.2.cmp(&b.2))
        });
        found
            .into_iter()
            .map(|(rank, _, start, position, reference)| {
                let page = &pages[order[rank]];
                reference_block(
                    page,
                    position,
                    start,
                    reference,
                    self.settings.reference_open_depth,
                )
            })
            .collect()
    }
}

/// What Logseq shows of the block at `position`, or of the page's properties for `None`.
fn reference_block(
    page: &Page<'_>,
    position: Option<usize>,
    start: usize,
    reference: &Reference,
    open_depth: i64,
) -> ReferenceBlock {
    let Page {
        document,
        outline,
        hidden,
        ..
    } = page;
    let mut lines = Vec::new();
    let mut breadcrumb = Vec::new();
    let mut more_ancestors = false;
    match position {
        None => {
            push_block(
                &mut lines,
                0,
                first_block_lines(document, outline, hidden, reference),
            );
        }
        Some(position) => {
            let ancestors: Vec<usize> = outline.ancestors(position).collect();
            more_ancestors = ancestors.len() > BREADCRUMB_ANCESTORS;
            for &ancestor in ancestors.iter().take(BREADCRUMB_ANCESTORS).rev() {
                let Some(ancestor_start) = outline.blocks[ancestor].start else {
                    continue;
                };
                let first =
                    numbered_block_lines(document, outline, Some(ancestor), ancestor_start, hidden)
                        .into_iter()
                        .next()
                        .unwrap_or_else(|| {
                            (document.lines.position(ancestor_start).line, String::new())
                        });
                breadcrumb.push(first);
            }
            let numbered = numbered_block_lines(document, outline, Some(position), start, hidden);
            let numbered = if numbered.is_empty() {
                vec![(document.lines.position(start).line, String::new())]
            } else {
                numbered
            };
            push_block(&mut lines, 0, numbered);
            for (depth, child) in open_children(outline, position, open_depth) {
                if lines.len() > EMBED_LINES {
                    break;
                }
                let Some(child_start) = outline.blocks[child].start else {
                    continue;
                };
                let numbered =
                    numbered_block_lines(document, outline, Some(child), child_start, hidden);
                push_block(&mut lines, depth + 1, numbered);
            }
        }
    }
    if lines.len() > EMBED_LINES {
        lines.truncate(EMBED_LINES);
        let line = lines.last().map_or(0, |last: &ReferenceLine| last.line);
        lines.push(ReferenceLine {
            line,
            depth: 0,
            bullet: false,
            text: "…".to_owned(),
            more: true,
        });
    }
    ReferenceBlock {
        path: reference.path.clone(),
        reference: reference.clone(),
        breadcrumb,
        more_ancestors,
        lines,
    }
}

fn push_block(lines: &mut Vec<ReferenceLine>, depth: usize, numbered: Vec<(usize, String)>) {
    for (k, (line, text)) in numbered.into_iter().enumerate() {
        lines.push(ReferenceLine {
            line,
            depth,
            bullet: k == 0,
            text,
            more: false,
        });
    }
}

/// The lines before a page's first bullet, which Logseq shows as the page's first block: its
/// page properties without the hidden ones, or else its text. Never empty, so the reference
/// always shows a line.
fn first_block_lines(
    document: &IndexedDocument,
    outline: &Outline,
    hidden: &BTreeSet<usize>,
    reference: &Reference,
) -> Vec<(usize, String)> {
    let mut lines = page_properties_lines(document, outline, hidden);
    if lines.is_empty() {
        let end = outline
            .blocks
            .first()
            .and_then(|block| block.start)
            .map_or_else(
                || document.lines.line_count(),
                |start| document.lines.position(start).line,
            );
        lines = (0..end)
            .filter(|line| !hidden.contains(line))
            .filter_map(|line| {
                let (start, end) = document.lines.line_range(line, document.source());
                let text = document.source()[start..end].trim();
                (!text.is_empty()).then(|| (line, text.to_owned()))
            })
            .collect();
    }
    if lines.is_empty() {
        lines.push((
            document.lines.position(reference.range.start).line,
            String::new(),
        ));
    }
    lines
}

/// The children Logseq shows under a referencing block, each with its depth below the block.
/// Logseq starts a block collapsed in a linked reference when it says `collapsed:: true`, or
/// when it has children and sits at `open_depth` or deeper in its page
/// ([`block-default-collapsed?`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3808-L3820)).
fn open_children(outline: &Outline, position: usize, open_depth: i64) -> Vec<(usize, usize)> {
    let starts_collapsed = |index: usize| {
        let block = &outline.blocks[index];
        block.collapsed
            || (block.has_children && i64::try_from(block.depth).unwrap_or(i64::MAX) >= open_depth)
    };
    let base = outline.blocks[position].depth;
    let mut shown = Vec::new();
    if starts_collapsed(position) {
        return shown;
    }
    // The depth below which a collapsed block hides what follows.
    let mut hidden_below: Option<usize> = None;
    for (index, block) in outline.blocks.iter().enumerate().skip(position + 1) {
        if block.depth <= base {
            break;
        }
        if hidden_below.is_some_and(|depth| block.depth > depth) {
            continue;
        }
        shown.push((block.depth - base - 1, index));
        hidden_below = starts_collapsed(index).then_some(block.depth);
    }
    shown
}
