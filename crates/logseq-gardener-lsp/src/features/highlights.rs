//! `textDocument/documentHighlight`: the places in the open document that name the page,
//! block or property key under the cursor, as find references lists them.

use lsp_types::{DocumentHighlight, DocumentHighlightKind, DocumentHighlightParams};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) fn document_highlight(
    server: &mut Server,
    params: DocumentHighlightParams,
) -> Answer<Option<Vec<DocumentHighlight>>> {
    let at = params.text_document_position_params;
    let Some(path) = server.paths.relative_uri(at.text_document.uri.as_str()) else {
        return Ok(None);
    };
    let Some(document) = server.index.document(&path) else {
        return Ok(None);
    };
    let offset = server.encoding.document_offset(document, at.position);
    let found = server.index.highlights(&path, offset);
    if found.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        found
            .into_iter()
            .map(|highlight| DocumentHighlight {
                range: server.encoding.range(document, highlight.range),
                kind: Some(if highlight.declaration {
                    DocumentHighlightKind::WRITE
                } else {
                    DocumentHighlightKind::READ
                }),
            })
            .collect(),
    ))
}
