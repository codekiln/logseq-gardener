//! Text document synchronization: an open buffer's text takes the place of its file.
//!
//! When several editors share the server, the index holds, for each file, the text of the
//! latest `didOpen` or `didChange` from any of them. An editor whose own text for the file
//! differs keeps its own parse of it ([`Server::detach`]), so answers about its buffer come
//! from its own text.

use std::path::Path;

use logseq_gardener_sdk::index::LineIndex;
use lsp_types::{
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    DocumentChangeOperation, DocumentChanges, ResourceOp, TextDocumentContentChangeEvent,
    WorkspaceEdit,
};

use crate::dispatch::{Answer, failed};
use crate::features::{code_lens, diagnostics, inlay_hints, live, rename};
use crate::positions::Encoding;
use crate::server::Server;

pub(crate) fn did_open(server: &mut Server, params: DidOpenTextDocumentParams) {
    let uri = params.text_document.uri.as_str().to_owned();
    server
        .session
        .versions
        .insert(uri.clone(), params.text_document.version);
    server
        .session
        .buffers
        .insert(uri.clone(), params.text_document.text);
    diagnostics::opened(server, &uri);
    index_buffer(server, &uri);
    live::snapshot(server, &uri);
    // Completion's page names leave out what open buffers write, so they change now and not
    // as the person types.
    server.build_page_names();
}

pub(crate) fn did_change(server: &mut Server, params: DidChangeTextDocumentParams) {
    let uri = params.text_document.uri.as_str().to_owned();
    let encoding = server.session.encoding;
    live::follow_changes(server, &uri, &params.content_changes);
    let Some(text) = server.session.buffers.get_mut(&uri) else {
        server.log(&format!("ignored a change to {uri}, which is not open"));
        return;
    };
    for change in &params.content_changes {
        apply_change(text, encoding, change);
    }
    server
        .session
        .versions
        .insert(uri.clone(), params.text_document.version);
    index_buffer(server, &uri);
    // The live view renders the new page version on its own thread, so this editor never waits
    // for it.
    live::snapshot(server, &uri);
    live::settle_changes(server, &uri);
}

/// Change `text` as an editor's `change` to it says.
pub(crate) fn apply_change(
    text: &mut String,
    encoding: Encoding,
    change: &TextDocumentContentChangeEvent,
) {
    match change.range {
        Some(range) => {
            let lines = LineIndex::new(text);
            let start = encoding.offset(text, &lines, range.start);
            let end = encoding.offset(text, &lines, range.end);
            text.replace_range(start.min(end)..end.max(start), &change.text);
        }
        None => text.clone_from(&change.text),
    }
}

pub(crate) fn did_close(server: &mut Server, params: DidCloseTextDocumentParams) {
    close(server, params.text_document.uri.as_str());
}

/// Forget the buffer at `uri`. The index takes the text of the editor that changed the file
/// last among those that still have it open, or else reads the file again.
pub(crate) fn close(server: &mut Server, uri: &str) {
    let path = server.session.paths.relative_uri(uri);
    server.session.buffers.remove(uri);
    server.session.versions.remove(uri);
    server.detach(uri);
    let Some(path) = path else {
        return;
    };
    server.session.changed.remove(&path);
    server.shared.queries.changed(&path);
    let me = server.session.id;
    let next = server
        .others()
        .filter_map(|other| {
            let text = other.text_of(&path)?;
            let when = other.changed.get(&path).copied().unwrap_or_default();
            Some((when, other.id, text.clone()))
        })
        .max_by_key(|(when, _, _)| *when);
    match next {
        Some((_, id, text)) => {
            if server.shared.holders.get(&path) != Some(&id) {
                server.shared.index.set_buffer(&path, text);
                server.shared.holders.insert(path.clone(), id);
            }
        }
        None => {
            server.shared.holders.remove(&path);
            if let Err(error) = server.shared.index.close_buffer(&path) {
                server.log(&format!("cannot read {error}"));
            }
        }
    }
    live::closed(server, &path);
    server.each(|server| {
        if server.session.id == me {
            diagnostics::closed(server, uri, &path);
        } else {
            server.detach_path(&path);
            diagnostics::refresh(server, std::slice::from_ref(&path));
        }
        inlay_hints::refresh(server, None);
        code_lens::refresh(server, None);
        rename::show_merged(server, &path);
    });
    server.build_page_names();
}

/// Give the index the buffer's current text when the document is one the garden holds,
/// and in every session publish the diagnostics the text changed and ask for the inlay
/// hints and code lenses it changed in other open documents.
fn index_buffer(server: &mut Server, uri: &str) {
    let path = server.session.paths.relative_uri(uri);
    if let (Some(path), Some(text)) = (path, server.session.buffers.get(uri)) {
        if server.shared.index.set_buffer(&path, text.clone()) {
            server.shared.changes += 1;
            let when = server.shared.changes;
            server.session.changed.insert(path.clone(), when);
            server
                .shared
                .holders
                .insert(path.clone(), server.session.id);
        }
        server.shared.queries.changed(&path);
        let me = server.session.id;
        server.each(|server| {
            server.detach_path(&path);
            let edited = (server.session.id == me).then_some(path.as_path());
            diagnostics::refresh(server, std::slice::from_ref(&path));
            inlay_hints::refresh(server, edited);
            code_lens::refresh(server, edited);
        });
    }
    server.detach(uri);
}

/// Whether another session's unsaved text for the file at `path` is what the index holds:
/// the other editor changed it last, and its text differs from the file on disk. An edit
/// computed from the index's text would then be computed from that editor's text.
pub(crate) fn held_elsewhere(server: &Server, path: &Path) -> bool {
    let Some(&holder) = server.shared.holders.get(path) else {
        return false;
    };
    if holder == server.session.id {
        return false;
    }
    let disk = std::fs::read_to_string(server.shared.paths.root().join(path)).ok();
    let indexed = server
        .shared
        .index
        .document(path)
        .map(|document| document.source());
    indexed != disk.as_deref()
}

/// Refuse an edit that would change a page whose text in the index is another editor's
/// unsaved text, naming the page.
pub(crate) fn check_edit(server: &Server, edit: &WorkspaceEdit) -> Answer<()> {
    let mut uris: Vec<String> = edit
        .changes
        .iter()
        .flat_map(|changes| changes.keys())
        .map(|uri| uri.as_str().to_owned())
        .collect();
    match &edit.document_changes {
        Some(DocumentChanges::Edits(edits)) => uris.extend(
            edits
                .iter()
                .map(|edit| edit.text_document.uri.as_str().to_owned()),
        ),
        Some(DocumentChanges::Operations(operations)) => {
            for operation in operations {
                match operation {
                    DocumentChangeOperation::Edit(edit) => {
                        uris.push(edit.text_document.uri.as_str().to_owned());
                    }
                    DocumentChangeOperation::Op(ResourceOp::Rename(rename)) => {
                        uris.push(rename.old_uri.as_str().to_owned());
                    }
                    DocumentChangeOperation::Op(ResourceOp::Delete(delete)) => {
                        uris.push(delete.uri.as_str().to_owned());
                    }
                    DocumentChangeOperation::Op(ResourceOp::Create(_)) => {}
                }
            }
        }
        None => {}
    }
    for uri in uris {
        if let Some(path) = server.session.paths.relative_uri(&uri)
            && held_elsewhere(server, &path)
        {
            return Err(failed(format!(
                "another editor has unsaved changes in {}; save them there first, then try again",
                path.to_string_lossy().replace('\\', "/")
            )));
        }
    }
    Ok(())
}
