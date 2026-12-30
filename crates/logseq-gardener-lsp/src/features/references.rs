//! `textDocument/references`: every place that names the page or block under the cursor,
//! the blocks or pages a `{{query …}}` or `#+BEGIN_QUERY` block under the cursor matches,
//! or, in a message, the values a Datalog query there finds,
//! the files of the pages a `{{namespace …}}` macro lists, or the current page when the cursor is in plain text.
//! A buffer the index holds no document for, such as the Journals view, answers from its
//! text, and is no page, so plain text in it answers nothing.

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
    let Some(document) = open_document(&server.shared.index, server.session, uri) else {
        return Ok(None);
    };
    let offset = server
        .session
        .encoding
        .document_offset(document, at.position);
    if let Some((_, tree)) = server.shared.index.namespace_in(document, offset) {
        return Ok(Some(
            tree.places()
                .into_iter()
                .filter_map(|place| location(server, &place.path, place.range))
                .collect(),
        ));
    }
    if let Some(found) = server.shared.index.query_matches_in(
        &mut server.shared.queries,
        document,
        offset,
        clock::today(),
    ) {
        let places = match found {
            Ok(QueryMatches::Blocks(places) | QueryMatches::Pages(places)) => places,
            // A value has no place, so the values go in a message.
            Ok(QueryMatches::Values(values)) => {
                let message = match values.is_empty() {
                    true => "The query found no values.".to_owned(),
                    false => format!("The query found:\n{}", values.join("\n")),
                };
                server.show(MessageType::INFO, &message);
                return Ok(Some(Vec::new()));
            }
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
    // Plain text names the page of the document it is in; a buffer the index holds no
    // document for is no page.
    let indexed = server
        .session
        .paths
        .relative_uri(uri)
        .is_some_and(|path| server.shared.index.document(&path).is_some());
    let subject = match indexed {
        true => server.shared.index.subject_at(document.path(), offset),
        false => server.shared.index.named_subject_in(document, offset),
    };
    let Some(subject) = subject else {
        return Ok(None);
    };
    let found = server
        .shared
        .index
        .references(&subject, params.context.include_declaration);
    Ok(Some(
        found
            .into_iter()
            .filter_map(|reference| location(server, &reference.path, reference.range))
            .collect(),
    ))
}
