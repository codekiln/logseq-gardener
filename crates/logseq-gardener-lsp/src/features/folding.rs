//! `textDocument/foldingRange`: one range per block of the outline that spans more than one
//! line, and one for the page properties.
//!
//! A block that writes `collapsed:: true` gets the kind `region`, so a client can close the
//! blocks Logseq shows collapsed, for example with Neovim's `vim.lsp.foldclose("region")`.
//! Each drawer such as `:LOGBOOK:` … `:END:` is a `region` of its own, as Logseq shows every
//! drawer folded under its `:NAME:` line.

use logseq_gardener_sdk::index::{LineIndex, SourceRange, TreeBlock, block_tree};
use lsp_types::{FoldingRange, FoldingRangeKind, FoldingRangeParams};

use crate::dispatch::Answer;
use crate::server::Server;

/// An open buffer's text, or the indexed file's text when the document is not open.
pub(crate) fn current_text<'a>(server: &'a Server, uri: &str) -> Option<&'a str> {
    match (server.session.buffers.get(uri), server.document(uri)) {
        (Some(text), _) => Some(text.as_str()),
        (None, Some(document)) => Some(document.source()),
        (None, None) => None,
    }
}

pub(crate) fn folding_range(
    server: &mut Server,
    params: FoldingRangeParams,
) -> Answer<Vec<FoldingRange>> {
    let Some(text) = current_text(server, params.text_document.uri.as_str()) else {
        return Ok(Vec::new());
    };
    let tree = block_tree(text);
    let lines = LineIndex::new(text);
    let mut ranges = Vec::new();
    if let Some(properties) = tree.properties {
        push(&mut ranges, &lines, properties, None, None);
    }
    let mut stack: Vec<&TreeBlock> = tree.blocks.iter().rev().collect();
    while let Some(block) = stack.pop() {
        let kind = block.collapsed.then_some(FoldingRangeKind::Region);
        push(
            &mut ranges,
            &lines,
            block.range,
            kind,
            Some(block.first_line.clone()),
        );
        stack.extend(block.children.iter().rev());
    }
    // The index holds the drawers of the text it last read, which is the open buffer's text
    // once the server has applied the client's changes.
    let uri = params.text_document.uri.as_str();
    if let Some(document) = server
        .document(uri)
        .filter(|document| document.source() == text)
    {
        for drawer in &document.drawers {
            let drawer = SourceRange::new(
                drawer.start,
                drawer.start + drawer.text(text).trim_end().len(),
            );
            let first_line = drawer.text(text).lines().next().unwrap_or_default().trim();
            push(
                &mut ranges,
                &lines,
                drawer,
                Some(FoldingRangeKind::Region),
                Some(first_line.to_owned()),
            );
        }
    }
    ranges.sort_by_key(|range| range.start_line);
    Ok(ranges)
}

fn push(
    ranges: &mut Vec<FoldingRange>,
    lines: &LineIndex,
    range: SourceRange,
    kind: Option<FoldingRangeKind>,
    collapsed_text: Option<String>,
) {
    let start = lines.position(range.start).line;
    let end = lines.position(range.end).line;
    if end > start {
        ranges.push(FoldingRange {
            start_line: start as u32,
            end_line: end as u32,
            kind,
            collapsed_text,
            ..FoldingRange::default()
        });
    }
}
