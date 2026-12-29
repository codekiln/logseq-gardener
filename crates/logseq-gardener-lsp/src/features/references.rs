//! `textDocument/references`: every place that names the page or block under the cursor,
//! the blocks or pages a `{{query …}}` or `#+BEGIN_QUERY` block under the cursor matches,
//! the files of the pages a `{{namespace …}}` macro lists, or the current page when the cursor is in plain text.
//! A buffer the garden holds no file for, such as the Journals view, answers from its text,
//! and has no page of its own for plain text.

use std::borrow::Cow;

use logseq_gardener_sdk::index::QueryMatches;
use lsp_types::{Location, MessageType, ReferenceParams};

use crate::clock;
use crate::dispatch::{Answer, failed};
use crate::features::definition::location;
use crate::server::{Server, open_document};

pub(crate) fn references(
    server: &mut Server,
    params: ReferenceParams,
) -> Answer<Option<Vec<Location>>> {
    let at = params.text_document_position;
    let uri = at.text_document.uri.as_str();
    let Some(document) = open_document(&server.index, &server.paths, &server.buffers, uri) else {
        return Ok(None);
    };
    let offset = server.encoding.document_offset(&document, at.position);
    if let Some((_, tree)) = server.index.namespace_in(&document, offset) {
        return Ok(Some(
            tree.places()
                .into_iter()
                .filter_map(|place| location(server, &place.path, place.range))
                .collect(),
        ));
    }
    if let Some(found) =
        server
            .index
            .query_matches_in(&mut server.queries, &document, offset, clock::today())
    {
        let places = match found {
            Ok(QueryMatches::Blocks(places) | QueryMatches::Pages(places)) => places,
            Err(error) => {
                let message = format!("lsg lsp could not run the query: {error}");
                server.show(MessageType::WARNING, &message);
                return Err(failed(message));
            }
        };
        return Ok(Some(
            places
                .into_iter()
                .filter_map(|place| location(server, &place.path, place.range))
                .collect(),
        ));
    }
    // Plain text names the page of the file it is in; a buffer with no file has none.
    let subject = match &document {
        Cow::Borrowed(document) => server.index.subject_at(document.path(), offset),
        Cow::Owned(document) => server.index.named_subject_in(document, offset),
    };
    let Some(subject) = subject else {
        return Ok(None);
    };
    let found = server
        .index
        .references(&subject, params.context.include_declaration);
    Ok(Some(
        found
            .into_iter()
            .filter_map(|reference| location(server, &reference.path, reference.range))
            .collect(),
    ))
}
