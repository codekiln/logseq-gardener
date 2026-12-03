//! `textDocument/codeAction`: for each page without a file that the requested range names,
//! an action that creates the file Logseq would create, holding one empty bullet, and for a
//! block with nested blocks, an action that turns the block into a page or adds its nested
//! blocks to the end of a page that has a file.

use std::fs;
use std::path::Path;

use logseq_gardener_sdk::index::{BlockPage, IndexedDocument, NEW_PAGE_TEXT, NewPage, SourceRange};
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
        code_action_kinds: Some(vec![
            CodeActionKind::REFACTOR,
            CodeActionKind::REFACTOR_EXTRACT,
        ]),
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

/// Whether the request's `only` list, when it has one, takes an action of `kind`: the list
/// holds the kind or a kind above it, as `refactor` is above `refactor.extract`.
fn wanted(only: Option<&[CodeActionKind]>, kind: &CodeActionKind) -> bool {
    let kind = kind.as_str();
    only.is_none_or(|kinds| {
        kinds.iter().any(|asked| {
            let asked = asked.as_str();
            asked.is_empty()
                || kind
                    .strip_prefix(asked)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        })
    })
}

/// Whether a file with text is at the path Logseq would create. The index holds no document
/// for a file it cannot read as a page, and an edit would write into that file.
fn taken(server: &Server, path: &Path) -> bool {
    fs::metadata(server.paths.root().join(path)).is_ok_and(|file| file.len() > 0)
}

/// The two changes that create a file and write `text` at its start. They leave a file that
/// already exists as it is.
fn new_file(uri: Uri, text: &str) -> [DocumentChangeOperation; 2] {
    let start = Position::new(0, 0);
    [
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
                new_text: text.to_owned(),
            })],
        }),
    ]
}

/// The action that creates one page's file and writes one empty bullet in it.
fn create_page(server: &Server, page: &NewPage) -> Option<CodeActionOrCommand> {
    let uri: Uri = server.paths.uri(&page.path).parse().ok()?;
    let edit = WorkspaceEdit {
        document_changes: Some(DocumentChanges::Operations(
            new_file(uri, NEW_PAGE_TEXT).into(),
        )),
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

/// The action that turns a block into a page: it creates the page's file with the nested
/// blocks, or adds them to the end of a page that has a file, and then edits the block's
/// document.
fn turn_into_page(
    server: &Server,
    document_uri: &Uri,
    document: &IndexedDocument,
    page: &BlockPage,
) -> Option<CodeActionOrCommand> {
    let uri: Uri = server.paths.uri(&page.path).parse().ok()?;
    let mut changes = match &page.append {
        Some(append) => {
            let page_document = server.index.document(&page.path)?;
            vec![DocumentChangeOperation::Edit(TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier { uri, version: None },
                edits: vec![OneOf::Left(TextEdit {
                    range: server.encoding.range(page_document, append.range),
                    new_text: append.text.clone(),
                })],
            })]
        }
        None => Vec::from(new_file(uri, &page.text)),
    };
    changes.push(DocumentChangeOperation::Edit(TextDocumentEdit {
        text_document: OptionalVersionedTextDocumentIdentifier {
            uri: document_uri.clone(),
            version: None,
        },
        edits: page
            .edits
            .iter()
            .map(|edit| {
                OneOf::Left(TextEdit {
                    range: server.encoding.range(document, edit.range),
                    new_text: edit.text.clone(),
                })
            })
            .collect(),
    }));
    let what = if page.journal { "journal" } else { "page" };
    let does = if page.append.is_some() {
        "Add to"
    } else {
        "Turn into"
    };
    Some(CodeActionOrCommand::CodeAction(CodeAction {
        title: format!("{does} the {what} {}", page.name),
        kind: Some(CodeActionKind::REFACTOR_EXTRACT),
        edit: Some(WorkspaceEdit {
            document_changes: Some(DocumentChanges::Operations(changes)),
            ..WorkspaceEdit::default()
        }),
        ..CodeAction::default()
    }))
}

pub(crate) fn code_action(
    server: &mut Server,
    params: CodeActionParams,
) -> Answer<Vec<CodeActionOrCommand>> {
    let only = params.context.only.as_deref();
    let creates = wanted(only, &CodeActionKind::REFACTOR);
    let extracts = wanted(only, &CodeActionKind::REFACTOR_EXTRACT);
    if !creates_files(server) || !(creates || extracts) {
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
    let mut actions: Vec<CodeActionOrCommand> = Vec::new();
    if creates {
        actions.extend(
            server
                .index
                .new_pages(&path, range)
                .iter()
                .filter(|page| !taken(server, &page.path))
                .filter_map(|page| create_page(server, page)),
        );
    }
    if extracts {
        actions.extend(
            server
                .index
                .block_page(&path, range)
                .filter(|page| page.append.is_some() || !taken(server, &page.path))
                .and_then(|page| {
                    turn_into_page(server, &params.text_document.uri, document, &page)
                }),
        );
    }
    Ok(actions)
}
