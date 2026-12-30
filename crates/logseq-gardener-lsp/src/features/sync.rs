//! Text document synchronization: an open buffer's text takes the place of its file.

use logseq_gardener_sdk::index::LineIndex;
use lsp_types::{
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
};

use crate::features::{code_lens, diagnostics, inlay_hints, live, rename};
use crate::server::Server;

pub(crate) fn did_open(server: &mut Server, params: DidOpenTextDocumentParams) {
    let uri = params.text_document.uri.as_str().to_owned();
    server
        .versions
        .insert(uri.clone(), params.text_document.version);
    server
        .buffers
        .insert(uri.clone(), params.text_document.text);
    diagnostics::opened(server, &uri);
    index_buffer(server, &uri);
    live::snapshot(server, &uri);
    // Completion's page names leave out what open buffers write, so they change now and not
    // as the person types.
    server.index.build_page_names();
}

pub(crate) fn did_change(server: &mut Server, params: DidChangeTextDocumentParams) {
    let uri = params.text_document.uri.as_str().to_owned();
    let encoding = server.encoding;
    live::follow_changes(server, &uri, &params.content_changes);
    let Some(text) = server.buffers.get_mut(&uri) else {
        server.log(&format!("ignored a change to {uri}, which is not open"));
        return;
    };
    for change in params.content_changes {
        match change.range {
            Some(range) => {
                let lines = LineIndex::new(text);
                let start = encoding.offset(text, &lines, range.start);
                let end = encoding.offset(text, &lines, range.end);
                text.replace_range(start.min(end)..end.max(start), &change.text);
            }
            None => *text = change.text,
        }
    }
    server
        .versions
        .insert(uri.clone(), params.text_document.version);
    // The view renders on its own thread while the index catches up here.
    live::snapshot(server, &uri);
    index_buffer(server, &uri);
    live::settle_changes(server, &uri);
}

pub(crate) fn did_close(server: &mut Server, params: DidCloseTextDocumentParams) {
    let uri = params.text_document.uri.as_str();
    server.buffers.remove(uri);
    server.versions.remove(uri);
    server.detach(uri);
    live::closed(server, uri);
    let Some(path) = server.paths.relative_uri(uri) else {
        return;
    };
    server.queries.changed(&path);
    if let Err(error) = server.index.close_buffer(&path) {
        server.log(&format!("cannot read {error}"));
    }
    diagnostics::closed(server, uri, &path);
    inlay_hints::refresh(server, None);
    code_lens::refresh(server, None);
    rename::show_merged(server, &path);
    server.index.build_page_names();
}

/// Give the index the buffer's current text when the document is one the garden holds,
/// publish the diagnostics the text changed, and ask for the inlay hints it changed in other
/// open documents.
fn index_buffer(server: &mut Server, uri: &str) {
    if let (Some(path), Some(text)) = (server.paths.relative_uri(uri), server.buffers.get(uri)) {
        server.index.set_buffer(&path, text.clone());
        server.queries.changed(&path);
        diagnostics::refresh(server, std::slice::from_ref(&path));
        inlay_hints::refresh(server, Some(&path));
        code_lens::refresh(server, Some(&path));
    }
    server.detach(uri);
}
