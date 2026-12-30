//! `textDocument/documentHighlight`: the places in the open document that name the page,
//! block or property key under the cursor, as find references lists them. A buffer the garden
//! holds no file for, such as the Journals view, answers from its text.

use lsp_types::{DocumentHighlight, DocumentHighlightKind, DocumentHighlightParams};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) fn document_highlight(
    server: &mut Server,
    params: DocumentHighlightParams,
) -> Answer<Option<Vec<DocumentHighlight>>> {
    let at = params.text_document_position_params;
    let Some(document) = server.open_document(at.text_document.uri.as_str()) else {
        return Ok(None);
    };
    let offset = server
        .session
        .encoding
        .document_offset(document, at.position);
    let found = server.shared.index.highlights_in(document, offset);
    if found.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        found
            .into_iter()
            .map(|highlight| DocumentHighlight {
                range: server.session.encoding.range(document, highlight.range),
                kind: Some(if highlight.declaration {
                    DocumentHighlightKind::WRITE
                } else {
                    DocumentHighlightKind::READ
                }),
            })
            .collect(),
    ))
}
