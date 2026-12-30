//! `textDocument/definition`: the file and range a link, tag, block reference, embed or
//! page name in a property value leads to, and the journal of a planning date's day. A buffer
//! the garden holds no file for, such as the Journals view, answers from its text.

use std::path::Path;

use logseq_gardener_sdk::index::SourceRange;
use lsp_types::{GotoDefinitionParams, Location, Position, Range};

use crate::dispatch::Answer;
use crate::server::Server;

/// The protocol location of a range of a file. A file the index holds no document for, such
/// as the file of a page that has none yet, gets the start of the file.
pub(crate) fn location(server: &Server, path: &Path, range: SourceRange) -> Option<Location> {
    let range = match server.shared.index.document(path) {
        Some(document) => server.session.encoding.range(document, range),
        None => Range::new(Position::new(0, 0), Position::new(0, 0)),
    };
    let uri = server.session.paths.uri(path).parse().ok()?;
    Some(Location::new(uri, range))
}

pub(crate) fn definition(
    server: &mut Server,
    params: GotoDefinitionParams,
) -> Answer<Option<Vec<Location>>> {
    let at = params.text_document_position_params;
    let Some(document) = server.open_document(at.text_document.uri.as_str()) else {
        return Ok(None);
    };
    let offset = server
        .session
        .encoding
        .document_offset(document, at.position);
    if let Some((_, destinations)) = server.shared.index.definition_in(document, offset) {
        return Ok(Some(
            destinations
                .iter()
                .filter_map(|destination| location(server, &destination.path, destination.range))
                .collect(),
        ));
    }
    Ok(server
        .shared
        .index
        .planning_date_definition_in(document, offset)
        .map(|(_, destination)| {
            location(server, &destination.path, destination.range)
                .into_iter()
                .collect()
        }))
}
