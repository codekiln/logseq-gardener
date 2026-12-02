//! `textDocument/codeAction`: for each page without a file that the requested range names,
//! an action that creates the file Logseq would create, holding one empty bullet.

use std::fs;

use logseq_gardener_sdk::index::{NEW_PAGE_TEXT, NewPage, SourceRange};
use lsp_types::{
    CodeAction, CodeActionKind, CodeActionOptions, CodeActionOrCommand, CodeActionParams,
    CodeActionProviderCapability, CreateFile, CreateFileOptions, DocumentChangeOperation,
    DocumentChanges, OneOf, OptionalVersionedTextDocumentIdentifier, Position, Range, ResourceOp,
    ResourceOperationKind, TextDocumentEdit, TextEdit, Uri, WorkspaceEdit,
};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) fn options() -> CodeActionProviderCapability {
    CodeActionProviderCapability::Options(CodeActionOptions {
        code_action_kinds: Some(vec![CodeActionKind::REFACTOR]),
        ..CodeActionOptions::default()
    })
}

/// Whether the editor creates files from a workspace edit.
fn creates_files(server: &Server) -> bool {
    server
        .client
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.workspace_edit.as_ref())
        .and_then(|edit| edit.resource_operations.as_deref())
        .is_some_and(|kinds| kinds.contains(&ResourceOperationKind::Create))
}

/// Whether the request's `only` list, when it has one, takes a `refactor` action.
fn wanted(only: Option<&[CodeActionKind]>) -> bool {
    let kind = CodeActionKind::REFACTOR;
    only.is_none_or(|kinds| {
        kinds.iter().any(|asked| {
            let asked = asked.as_str();
            asked.is_empty() || asked == kind.as_str()
        })
    })
}

/// Whether a file with text is at the path Logseq would create. The index holds no document
/// for a file it cannot read as a page, and an edit would write into that file.
fn taken(server: &Server, page: &NewPage) -> bool {
    fs::metadata(server.paths.root().join(&page.path)).is_ok_and(|file| file.len() > 0)
}

/// The action that creates one page's file. The edit leaves a file that already exists as
/// it is and writes the bullet at its start.
fn create_page(server: &Server, page: &NewPage) -> Option<CodeActionOrCommand> {
    let uri: Uri = server.paths.uri(&page.path).parse().ok()?;
    let start = Position::new(0, 0);
    let edit = WorkspaceEdit {
        document_changes: Some(DocumentChanges::Operations(vec![
            DocumentChangeOperation::Op(ResourceOp::Create(CreateFile {
                uri: uri.clone(),
                options: Some(CreateFileOptions {
                    overwrite: Some(false),
                    ignore_if_exists: Some(true),
                }),
                annotation_id: None,
            })),
            DocumentChangeOperation::Edit(TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier { uri, version: None },
                edits: vec![OneOf::Left(TextEdit {
                    range: Range::new(start, start),
                    new_text: NEW_PAGE_TEXT.to_owned(),
                })],
            }),
        ])),
        ..WorkspaceEdit::default()
    };
    let what = if page.journal { "journal" } else { "page" };
    Some(CodeActionOrCommand::CodeAction(CodeAction {
        title: format!("Create the {what} {}", page.name),
        kind: Some(CodeActionKind::REFACTOR),
        edit: Some(edit),
        ..CodeAction::default()
    }))
}

pub(crate) fn code_action(
    server: &mut Server,
    params: CodeActionParams,
) -> Answer<Vec<CodeActionOrCommand>> {
    if !creates_files(server) || !wanted(params.context.only.as_deref()) {
        return Ok(Vec::new());
    }
    let uri = params.text_document.uri.as_str();
    let (Some(path), Some(document)) = (server.paths.relative_uri(uri), server.document(uri))
    else {
        return Ok(Vec::new());
    };
    let range = SourceRange::new(
        server
            .encoding
            .document_offset(document, params.range.start),
        server.encoding.document_offset(document, params.range.end),
    );
    Ok(server
        .index
        .new_pages(&path, range)
        .iter()
        .filter(|page| !taken(server, page))
        .filter_map(|page| create_page(server, page))
        .collect())
}
