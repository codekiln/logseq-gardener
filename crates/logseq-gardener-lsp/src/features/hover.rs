//! `textDocument/hover`: a Markdown summary of the page or block a link names, or the tree
//! of pages a `{{namespace …}}` macro lists. A buffer the garden holds no file for, such as
//! the Journals view, answers from its text.

use lsp_types::{Hover, HoverContents, HoverParams, MarkupContent, MarkupKind};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) fn hover(server: &mut Server, params: HoverParams) -> Answer<Option<Hover>> {
    let at = params.text_document_position_params;
    let Some(document) = server.open_document(at.text_document.uri.as_str()) else {
        return Ok(None);
    };
    let offset = server.encoding.document_offset(&document, at.position);
    if let Some((range, tree)) = server.index.namespace_in(&document, offset) {
        return Ok(Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: tree.markdown(),
            }),
            range: Some(server.encoding.range(&document, range)),
        }));
    }
    Ok(server
        .index
        .summary_in(&document, offset)
        .map(|(range, summary)| Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: summary.markdown(),
            }),
            range: Some(server.encoding.range(&document, range)),
        }))
}
