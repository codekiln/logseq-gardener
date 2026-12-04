//! `textDocument/references`: every place that names the page or block under the cursor,
//! the blocks or pages a `{{query …}}` or `#+BEGIN_QUERY` block under the cursor matches,
//! the files of the pages a `{{namespace …}}` macro lists, or the current page when the cursor is in plain text.

use logseq_gardener_sdk::index::QueryMatches;
use lsp_types::{Location, MessageType, ReferenceParams};

use crate::clock;
use crate::dispatch::{Answer, failed};
use crate::features::definition::location;
use crate::server::Server;

pub(crate) fn references(
    server: &mut Server,
    params: ReferenceParams,
) -> Answer<Option<Vec<Location>>> {
    let at = params.text_document_position;
    let Some(path) = server.paths.relative_uri(at.text_document.uri.as_str()) else {
        return Ok(None);
    };
    let Some(document) = server.index.document(&path) else {
        return Ok(None);
    };
    let offset = server.encoding.document_offset(document, at.position);
    if let Some((_, tree)) = server.index.namespace_at(&path, offset) {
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
            .query_matches(&mut server.queries, &path, offset, clock::today())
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
    let Some(subject) = server.index.subject_at(&path, offset) else {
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
