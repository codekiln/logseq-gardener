//! `textDocument/codeLens`: on the first line of a page with pages under it, a lens such as
//! `3 pages under Fruit`, as Logseq lists those pages in the Hierarchy section at the bottom
//! of the page. The lens runs `lsg.namespacePages` with the page's URI, which answers with
//! the pages and where each is.
//!
//! On the first line of each block that other blocks reference, a lens such as
//! `2 references`, as Logseq 0.10.15 shows the number of blocks that reference a block at
//! its right. The lens runs `lsg.blockReferences` with the block's id, which answers with
//! every reference and embed of the block.
//!
//! A block's count also changes when another document gains or loses a reference, so after
//! every change to the index [`refresh`] compares the block lenses of each open document
//! with the ones it had and sends `workspace/codeLens/refresh` when they differ.

use std::collections::BTreeMap;
use std::path::Path;

use lsp_types::request::CodeLensRefresh;
use lsp_types::{CodeLens, CodeLensParams, Command, Position, Range};
use serde_json::Value;

use crate::dispatch::Answer;
use crate::features::commands::{BLOCK_REFERENCES, NAMESPACE_PAGES};
use crate::server::Server;

pub(crate) fn code_lens(server: &mut Server, params: CodeLensParams) -> Answer<Vec<CodeLens>> {
    let uri = params.text_document.uri;
    let Some(path) = server.session.paths.relative_uri(uri.as_str()) else {
        return Ok(Vec::new());
    };
    let mut lenses = Vec::new();
    if let Some(lens) = server.shared.index.namespace_lens(&path) {
        let count = lens.pages.len();
        let noun = if count == 1 { "page" } else { "pages" };
        lenses.push(CodeLens {
            range: Range::new(Position::new(0, 0), Position::new(0, 0)),
            command: Some(Command {
                title: format!("{count} {noun} under {}", lens.name),
                command: NAMESPACE_PAGES.to_owned(),
                arguments: Some(vec![Value::String(uri.as_str().to_owned())]),
            }),
            data: None,
        });
    }
    let Some(document) = server.shared.index.document(&path) else {
        return Ok(lenses);
    };
    // `refresh` keeps the lenses of each open document current after every change.
    let blocks = match server.session.lenses.get(&path) {
        Some(known) => known.clone(),
        None => server.shared.index.block_lenses(&path),
    };
    let source = document.source();
    for lens in blocks {
        // Start at the bullet's dash, so Neovim draws the count over the bullet of a nested
        // block.
        let indent = source[lens.block_start..]
            .find(|character: char| character != ' ' && character != '\t')
            .unwrap_or(0);
        let start =
            server
                .session
                .encoding
                .position(source, &document.lines, lens.block_start + indent);
        let noun = if lens.blocks == 1 {
            "reference"
        } else {
            "references"
        };
        lenses.push(CodeLens {
            range: Range::new(start, start),
            command: Some(Command {
                title: format!("{} {noun}", lens.blocks),
                command: BLOCK_REFERENCES.to_owned(),
                arguments: Some(vec![Value::String(lens.id)]),
            }),
            data: None,
        });
    }
    Ok(lenses)
}

/// Ask the client to fetch code lenses again when the last change to the index changed the
/// block lenses of an open document. `edited` is the open document whose text the client
/// just changed; the client fetches that document's lenses without being asked, so its
/// lenses start no request.
pub(crate) fn refresh(server: &mut Server, edited: Option<&Path>) {
    let mut lenses = BTreeMap::new();
    let mut stale = false;
    for path in server
        .session
        .buffers
        .keys()
        .filter_map(|uri| server.session.paths.relative_uri(uri))
    {
        let found = server.shared.index.block_lenses(&path);
        let same = match server.session.lenses.get(&path) {
            Some(before) => *before == found,
            None => found.is_empty(),
        };
        stale |= !same && edited != Some(path.as_path());
        lenses.insert(path, found);
    }
    server.session.lenses = lenses;
    let supported = server
        .session
        .client
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.code_lens.as_ref())
        .and_then(|code_lens| code_lens.refresh_support)
        == Some(true);
    if stale && supported {
        server.request::<CodeLensRefresh>(());
    }
}
