//! `textDocument/inlayHint`: the first line of the referenced block after each `((uuid))` and
//! each `{{embed ((uuid))}}`, as Logseq shows a block reference by the block's text.

use logseq_gardener_sdk::index::SourceRange;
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
