//! `textDocument/prepareRename` and `textDocument/rename`: rename the page or the property
//! key under the cursor across the garden.
//!
//! The index plans the rename; [`workspace_edit`] turns any [`RenamePlan`] into the edit the
//! client applies, so a rename of another kind of name reuses it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use logseq_gardener_sdk::index::{
    CONFIG_PATH, LineIndex, PageId, RenamePlan, RenameRefusal, RenameTarget, Subject,
};
use lsp_types::{
    DeleteFile, DeleteFileOptions, DocumentChangeOperation, DocumentChanges, OneOf,
    OptionalVersionedTextDocumentIdentifier, PrepareRenameResponse, Range, RenameFile,
    RenameParams, ResourceOp, ResourceOperationKind, TextDocumentEdit, TextDocumentPositionParams,
    TextEdit, Uri, WorkspaceEdit,
};

use crate::dispatch::{Answer, failed};
use crate::features::commands;
use crate::server::Server;

/// How long after the answer to a rename the server still shows the page that received the
/// blocks of a merge.
const SHOW_MERGED_WITHIN: Duration = Duration::from_secs(60);

/// A merge that a rename asked for from the renamed page's own document. The editor shows
/// another document once it has deleted that page's file, so the server then shows the page
/// that received the blocks, as Logseq does after `merge-pages!`.
#[derive(Debug)]
pub(crate) struct Merge {
    /// The file the edit deletes, relative to the garden root.
    from: PathBuf,
    /// The file that receives the blocks, relative to the garden root.
    into: PathBuf,
    answered: Instant,
}

/// Show the page that received the blocks of the last merge when `path` is the renamed
/// page's file and that file is gone. The editor says so by closing the document or by
/// reporting the deleted file.
pub(crate) fn show_merged(server: &mut Server, path: &Path) {
    if server
        .session
        .merge
        .as_ref()
        .is_none_or(|merge| merge.from != path)
        || server.session.paths.root().join(path).exists()
    {
        return;
    }
    let Some(merge) = server.session.merge.take() else {
        return;
    };
    if merge.answered.elapsed() > SHOW_MERGED_WITHIN {
        return;
    }
    if let Err(error) = commands::show_document(server, &merge.into) {
        server.log(&error.message);
    }
}

pub(crate) fn refused(refusal: RenameRefusal) -> lsp_server::ResponseError {
    failed(format!("cannot rename: {refusal}"))
}

/// What a rename at a position is about, or `None` for a document the garden does not hold.
fn target(
    server: &Server,
    at: &TextDocumentPositionParams,
) -> Answer<Option<(PathBuf, RenameTarget)>> {
    let Some(path) = server
        .session
        .paths
        .relative_uri(at.text_document.uri.as_str())
    else {
        return Ok(None);
    };
    let Some(document) = server.shared.index.document(&path) else {
        return Ok(None);
    };
    let offset = server
        .session
        .encoding
        .document_offset(document, at.position);
    let target = server
        .shared
        .index
        .rename_target_at(&path, offset)
        .map_err(refused)?;
    Ok(Some((path, target)))
}

pub(crate) fn prepare_rename(
    server: &mut Server,
    params: TextDocumentPositionParams,
) -> Answer<Option<PrepareRenameResponse>> {
    let Some((path, target)) = target(server, &params)? else {
        return Ok(None);
    };
    let range = match server.shared.index.document(&path) {
        Some(document) => server.session.encoding.range(document, target.range),
        None => Range::new(params.position, params.position),
    };
    Ok(Some(PrepareRenameResponse::RangeWithPlaceholder {
        range,
        placeholder: target.name,
    }))
}

pub(crate) fn rename(server: &mut Server, params: RenameParams) -> Answer<Option<WorkspaceEdit>> {
    let Some((path, target)) = target(server, &params.text_document_position)? else {
        return Ok(None);
    };
    // A merge that an earlier rename answered with is over.
    server.session.merge = None;
    let plan = match &target.subject {
        Subject::Page(page) => plan_page(server, page, &params.new_name).map_err(refused)?,
        Subject::Block(_) => return Err(refused(RenameRefusal::Block)),
        Subject::Property(key) => server
            .shared
            .index
            .rename_property(key, &params.new_name)
            .map_err(refused)?,
    };
    let edit = workspace_edit(server, &plan)?;
    crate::features::sync::check_edit(server, &edit)?;
    server.session.merge = merge_from(&plan, &path);
    Ok(Some(edit))
}

/// Plan the rename of a page to `new_name`. When `logseq/config.edn` is open in the
/// editor, the plan reads the buffer's unsaved text instead of the file.
pub(crate) fn plan_page<'a>(
    server: &'a Server,
    page: &PageId,
    new_name: &str,
) -> Result<RenamePlan<'a>, RenameRefusal> {
    let config = server
        .session
        .buffers
        .iter()
        .find(|(uri, _)| {
            server.session.paths.relative_uri(uri).as_deref() == Some(CONFIG_PATH.as_ref())
        })
        .map(|(_, text)| text.clone());
    match config {
        Some(text) => server
            .shared
            .index
            .rename_page_with_config(page, new_name, Some(text)),
        None => server.shared.index.rename_page(page, new_name),
    }
}

/// The merge to show once the edit of `plan` has deleted the file at `path`, the document
/// the person is looking at; `None` when the plan does not merge that page.
pub(crate) fn merge_from(plan: &RenamePlan, path: &Path) -> Option<Merge> {
    plan.merges
        .iter()
        .find(|merge| merge.path == path)
        .map(|merge| Merge {
            from: merge.path.clone(),
            into: merge.into_path.clone(),
            answered: Instant::now(),
        })
}

/// The workspace edit that carries out a plan: for each file its text edits, then its file
/// renames, so a client that applies the changes in order edits a file under the name the
/// server knows it by and then renames it. A file the plan deletes gets one delete
/// operation. An edit to an open buffer carries the version the plan was computed for.
///
/// A plan that renames a file needs a client that advertises the `rename` resource
/// operation, and a plan that deletes a file needs the `delete` resource operation; the
/// answer is an error that says so otherwise. A client that advertises
/// neither `documentChanges` nor a resource operation gets the text edits as `changes`.
// `WorkspaceEdit::changes` is keyed by `Uri`, whose cache of parsed parts takes no part in
// its hash or equality.
#[allow(clippy::mutable_key_type)]
pub(crate) fn workspace_edit(server: &Server, plan: &RenamePlan) -> Answer<WorkspaceEdit> {
    let supported = server
        .session
        .client
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.workspace_edit.as_ref());
    let operations = supported.and_then(|edit| edit.resource_operations.as_deref());
    // Resource operations exist only in `documentChanges`, so a client that lists any reads
    // them. Neovim lists the operations and leaves `documentChanges` out.
    let document_changes =
        supported.and_then(|edit| edit.document_changes) == Some(true) || operations.is_some();
    let renames = operations.is_some_and(|kinds| kinds.contains(&ResourceOperationKind::Rename));
    if plan.renamed_file_count() > 0 && !renames {
        return Err(failed(
            "cannot rename: the rename gives a file a new name, and the editor does not advertise workspace.workspaceEdit.resourceOperations with \"rename\"",
        ));
    }
    let deletes = operations.is_some_and(|kinds| kinds.contains(&ResourceOperationKind::Delete));
    if plan.deleted_file_count() > 0 && !deletes {
        return Err(failed(
            "cannot rename: the rename merges two pages and deletes a file, and the editor does not advertise workspace.workspaceEdit.resourceOperations with \"delete\"",
        ));
    }
    // Each open document by its path, with the URI the client opened it under.
    let open: HashMap<PathBuf, (&str, i32)> = server
        .session
        .versions
        .iter()
        .filter_map(|(uri, version)| {
            Some((
                server.session.paths.relative_uri(uri)?,
                (uri.as_str(), *version),
            ))
        })
        .collect();
    let parse = |uri: &str| -> Answer<Uri> {
        uri.parse()
            .map_err(|_| failed(format!("cannot rename: {uri} is not a URI")))
    };
    let mut changed = Vec::new();
    let mut changes = HashMap::new();
    for document in &plan.documents {
        let (uri, version) = match open.get(&document.path) {
            Some((uri, version)) => (parse(uri)?, Some(*version)),
            None => (parse(&server.session.paths.uri(&document.path))?, None),
        };
        if document.delete {
            changed.push(DocumentChangeOperation::Op(ResourceOp::Delete(
                DeleteFile {
                    uri,
                    options: Some(DeleteFileOptions {
                        recursive: None,
                        ignore_if_not_exists: Some(true),
                        annotation_id: None,
                    }),
                },
            )));
            continue;
        }
        let lines = LineIndex::new(&document.source);
        let at = |offset| {
            server
                .session
                .encoding
                .position(&document.source, &lines, offset)
        };
        let edits: Vec<TextEdit> = document
            .replacements
            .iter()
            .map(|replacement| TextEdit {
                range: Range::new(at(replacement.range.start), at(replacement.range.end)),
                new_text: replacement.text.clone(),
            })
            .collect();
        if edits.is_empty() {
            // Nothing to edit in this file.
        } else if document_changes {
            changed.push(DocumentChangeOperation::Edit(TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier { uri, version },
                edits: edits.into_iter().map(OneOf::Left).collect(),
            }));
        } else {
            changes.insert(uri, edits);
        }
        for file in &document.moves {
            changed.push(DocumentChangeOperation::Op(ResourceOp::Rename(
                RenameFile {
                    old_uri: parse(&server.session.paths.uri(&file.from))?,
                    new_uri: parse(&server.session.paths.uri(&file.to))?,
                    options: None,
                    annotation_id: None,
                },
            )));
        }
    }
    Ok(if document_changes {
        WorkspaceEdit {
            document_changes: Some(DocumentChanges::Operations(changed)),
            ..WorkspaceEdit::default()
        }
    } else {
        WorkspaceEdit {
            changes: Some(changes),
            ..WorkspaceEdit::default()
        }
    })
}
