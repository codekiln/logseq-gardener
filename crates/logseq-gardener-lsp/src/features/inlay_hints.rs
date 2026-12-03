//! `textDocument/inlayHint`: the first line of the referenced block after each `((uuid))` and
//! each `{{embed ((uuid))}}`, as Logseq shows a block reference by the block's text.
//!
//! A client asks for a document's hints when that document changes. A hint also changes when
//! the block it shows changes in another document, so after every change to the index
//! [`refresh`] compares the hints of each open document with the ones it had and sends
//! `workspace/inlayHint/refresh` when they differ.

use std::collections::BTreeMap;
use std::path::Path;

use logseq_gardener_sdk::index::SourceRange;
use lsp_types::request::InlayHintRefreshRequest;
use lsp_types::{InlayHint, InlayHintLabel, InlayHintParams};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) fn inlay_hint(server: &mut Server, params: InlayHintParams) -> Answer<Vec<InlayHint>> {
    let Some(path) = server.paths.relative_uri(params.text_document.uri.as_str()) else {
        return Ok(Vec::new());
    };
    let Some(document) = server.index.document(&path) else {
        return Ok(Vec::new());
    };
    let range = SourceRange::new(
        server
            .encoding
            .document_offset(document, params.range.start),
        server.encoding.document_offset(document, params.range.end),
    );
    Ok(server
        .index
        .block_hints(&path, range)
        .into_iter()
        .map(|hint| InlayHint {
            position: server
                .encoding
                .position(document.source(), &document.lines, hint.offset),
            label: InlayHintLabel::String(hint.text),
            kind: None,
            text_edits: None,
            tooltip: None,
            padding_left: Some(true),
            padding_right: None,
            data: None,
        })
        .collect())
}

/// Ask the client to fetch inlay hints again when the last change to the index changed the
/// hints of an open document. `edited` is the open document whose text the client just
/// changed; the client fetches that document's hints without being asked, so its hints
/// start no request.
pub(crate) fn refresh(server: &mut Server, edited: Option<&Path>) {
    let mut hints = BTreeMap::new();
    let mut stale = false;
    for path in server
        .buffers
        .keys()
        .filter_map(|uri| server.paths.relative_uri(uri))
    {
        let Some(document) = server.index.document(&path) else {
            continue;
        };
        let whole = SourceRange::new(0, document.source().len());
        let found = server.index.block_hints(&path, whole);
        let same = match server.hints.get(&path) {
            Some(before) => *before == found,
            None => found.is_empty(),
        };
        stale |= !same && edited != Some(path.as_path());
        hints.insert(path, found);
    }
    server.hints = hints;
    let supported = server
        .client
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.inlay_hint.as_ref())
        .and_then(|inlay_hint| inlay_hint.refresh_support)
        == Some(true);
    if stale && supported {
        server.request::<InlayHintRefreshRequest>(());
    }
}
