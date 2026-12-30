//! `textDocument/hover`: a Markdown summary of the page or block a link names, or the tree
//! of pages a `{{namespace …}}` macro lists. A buffer the index holds no document for, such as
//! the Journals view, answers from its text.

use lsp_types::{Hover, HoverContents, HoverParams, MarkupContent, MarkupKind};

use logseq_gardener_sdk::index::IndexedDocument;

use crate::dispatch::Answer;
use crate::features::plugins;
use crate::server::Server;

pub(crate) fn hover(server: &mut Server, params: HoverParams) -> Answer<Option<Hover>> {
    let at = params.text_document_position_params;
    let Some(document) = server.open_document(at.text_document.uri.as_str()) else {
        return Ok(None);
    };
    let offset = server
        .session
        .encoding
        .document_offset(document, at.position);
    let own = own_hover(server, document, offset);
    // Each turned-on plugin's section comes after the server's own text.
    let sections = plugins::hover(server, document, offset);
    if sections.is_empty() {
        return Ok(own);
    }
    let range = own
        .as_ref()
        .and_then(|hover| hover.range)
        .or_else(|| sections.first().map(|(_, range)| *range));
    let mut parts: Vec<String> = own
        .and_then(|hover| match hover.contents {
            HoverContents::Markup(markup) => Some(markup.value),
            _ => None,
        })
        .into_iter()
        .collect();
    parts.extend(sections.into_iter().map(|(text, _)| text));
    Ok(Some(Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value: parts.join("\n\n---\n\n"),
        }),
        range,
    }))
}

/// The server's own hover, without any plugin's section.
fn own_hover(server: &Server, document: &IndexedDocument, offset: usize) -> Option<Hover> {
    if let Some((range, tree)) = server.shared.index.namespace_in(document, offset) {
        return Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: tree.markdown(),
            }),
            range: Some(server.session.encoding.range(document, range)),
        });
    }
    server
        .shared
        .index
        .summary_in(document, offset)
        .map(|(range, summary)| Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: summary.markdown(),
            }),
            range: Some(server.session.encoding.range(document, range)),
        })
}
