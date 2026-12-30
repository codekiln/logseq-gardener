//! `textDocument/codeAction`: for each page without a file that the requested range names,
//! an action that creates the file Logseq would create, holding one empty bullet or, for a
//! journal of today or a later day, the default journal template's blocks, and for a
//! block with nested blocks, an action that turns the block into a page or adds its nested
//! blocks to the end of a page that has a file, for a planning date whose weekday names
//! another day, a quick fix that writes the date's weekday, and for a page name that is not
//! URL-safe, a quick fix that renames the page to a suggested name. On a block reference,
//! `Replace with text` puts the block's text in place of `((id))` and `Replace with embed`
//! writes `{{embed ((id))}}`, as Logseq's menu on a reference offers.

use std::fs;
use std::path::Path;

use logseq_gardener_sdk::index::{
    BlockPage, IndexedDocument, NEW_PAGE_TEXT, NewPage, PageId, Problem, ProblemKind, Replacement,
    SourceRange,
};
use logseq_gardener_sdk::url_safe_names::url_safe_name;
use lsp_types::{
    CodeAction, CodeActionDisabled, CodeActionKind, CodeActionOptions, CodeActionOrCommand,
    CodeActionParams, CodeActionProviderCapability, CreateFile, CreateFileOptions,
    DocumentChangeOperation, DocumentChanges, OneOf, OptionalVersionedTextDocumentIdentifier,
    Position, Range, ResourceOp, ResourceOperationKind, TextDocumentEdit, TextEdit, Uri,
    WorkspaceEdit,
};

use crate::clock;
use crate::dispatch::Answer;
use crate::features::rename::{self, Merge};
use crate::server::Server;

pub(crate) fn options() -> CodeActionProviderCapability {
    CodeActionProviderCapability::Options(CodeActionOptions {
        code_action_kinds: Some(vec![
            CodeActionKind::QUICKFIX,
            CodeActionKind::REFACTOR,
            CodeActionKind::REFACTOR_EXTRACT,
            CodeActionKind::REFACTOR_INLINE,
            CodeActionKind::REFACTOR_REWRITE,
        ]),
        ..CodeActionOptions::default()
    })
}

/// Whether the editor creates files from a workspace edit.
fn creates_files(server: &Server) -> bool {
    server
        .session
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
    fs::metadata(server.session.paths.root().join(path)).is_ok_and(|file| file.len() > 0)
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

/// The action that creates one page's file and writes one empty bullet in it, or, for a
/// journal of today or a later day, the blocks of the default journal template, as Logseq
/// writes them when it shows that journal empty.
fn create_page(server: &Server, page: &NewPage) -> Option<CodeActionOrCommand> {
    let uri: Uri = server.session.paths.uri(&page.path).parse().ok()?;
    let template = page
        .journal
        .filter(|date| *date >= clock::today())
        .and_then(|date| {
            server
                .shared
                .index
                .journal_template(date, Some(clock::now()))
        });
    let text = template
        .as_ref()
        .map_or(NEW_PAGE_TEXT, |template| template.text.as_str());
    let edit = WorkspaceEdit {
        document_changes: Some(DocumentChanges::Operations(new_file(uri, text).into())),
        ..WorkspaceEdit::default()
    };
    let what = if page.journal.is_some() {
        "journal"
    } else {
        "page"
    };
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
    let uri: Uri = server.session.paths.uri(&page.path).parse().ok()?;
    let mut changes = match &page.append {
        Some(append) => {
            let page_document = server.shared.index.document(&page.path)?;
            vec![DocumentChangeOperation::Edit(TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier { uri, version: None },
                edits: vec![OneOf::Left(TextEdit {
                    range: server.session.encoding.range(page_document, append.range),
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
                    range: server.session.encoding.range(document, edit.range),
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

/// The quick fix that replaces a planning date's weekday with the date's own.
fn write_weekday(
    server: &Server,
    uri: &Uri,
    document: &IndexedDocument,
    problem: &Problem,
) -> Option<CodeActionOrCommand> {
    let ProblemKind::WrongWeekday { right, .. } = &problem.kind else {
        return None;
    };
    let edit = TextDocumentEdit {
        text_document: OptionalVersionedTextDocumentIdentifier {
            uri: uri.clone(),
            version: None,
        },
        edits: vec![OneOf::Left(TextEdit {
            range: server.session.encoding.range(document, problem.range),
            new_text: right.clone(),
        })],
    };
    Some(CodeActionOrCommand::CodeAction(CodeAction {
        title: format!("Write the weekday {right}"),
        kind: Some(CodeActionKind::QUICKFIX),
        edit: Some(WorkspaceEdit {
            document_changes: Some(DocumentChanges::Edits(vec![edit])),
            ..WorkspaceEdit::default()
        }),
        is_preferred: Some(true),
        ..CodeAction::default()
    }))
}

/// The title of the action that puts a referenced block's text in place of the reference,
/// as Logseq's menu names it.
pub(crate) const REPLACE_WITH_TEXT: &str = "Replace with text";
/// The title of the action that turns a block reference into an embed of the block.
pub(crate) const REPLACE_WITH_EMBED: &str = "Replace with embed";

/// An action that makes one edit to the request's document.
fn replace(
    server: &Server,
    uri: &Uri,
    document: &IndexedDocument,
    title: &str,
    kind: CodeActionKind,
    replacement: &Replacement,
) -> CodeActionOrCommand {
    let edit = TextDocumentEdit {
        text_document: OptionalVersionedTextDocumentIdentifier {
            uri: uri.clone(),
            version: None,
        },
        edits: vec![OneOf::Left(TextEdit {
            range: server.session.encoding.range(document, replacement.range),
            new_text: replacement.text.clone(),
        })],
    };
    CodeActionOrCommand::CodeAction(CodeAction {
        title: title.to_owned(),
        kind: Some(kind),
        edit: Some(WorkspaceEdit {
            document_changes: Some(DocumentChanges::Edits(vec![edit])),
            ..WorkspaceEdit::default()
        }),
        ..CodeAction::default()
    })
}

/// Whether the editor shows an action that cannot run, with the reason.
fn client_shows_disabled_actions(server: &Server) -> bool {
    server
        .session
        .client
        .text_document
        .as_ref()
        .and_then(|text_document| text_document.code_action.as_ref())
        .and_then(|code_action| code_action.disabled_support)
        == Some(true)
}

/// The quick fix that renames a page whose name is not URL-safe to the suggested name, with
/// the merge to show when the rename merges the page into another. A refused rename gives
/// the action with the refusal as the reason it is disabled, for an editor that shows one.
fn rename_to_safe_name(
    server: &Server,
    path: &Path,
    problem: &Problem,
) -> Option<(CodeActionOrCommand, Option<Merge>)> {
    let ProblemKind::UrlUnsafePageName { name, .. } = &problem.kind else {
        return None;
    };
    let suggestion = url_safe_name(name)?;
    let page = PageId::Document(path.to_path_buf());
    let planned = rename::plan_page(server, &page, &suggestion)
        .map_err(rename::refused)
        .and_then(|plan| {
            let edit = rename::workspace_edit(server, &plan)?;
            let merges = plan.merges.iter().any(|merge| merge.path == path);
            Ok((edit, merges, rename::merge_from(&plan, path)))
        });
    let (title, edit, disabled, merge) = match planned {
        Ok((edit, true, merge)) => (
            format!("Merge page into {suggestion}"),
            Some(edit),
            None,
            merge,
        ),
        Ok((edit, false, _)) => (
            format!("Rename page to {suggestion}"),
            Some(edit),
            None,
            None,
        ),
        Err(error) if client_shows_disabled_actions(server) => (
            format!("Rename page to {suggestion}"),
            None,
            Some(CodeActionDisabled {
                reason: error.message,
            }),
            None,
        ),
        Err(_) => return None,
    };
    let action = CodeAction {
        title,
        kind: Some(CodeActionKind::QUICKFIX),
        edit,
        is_preferred: disabled.is_none().then_some(true),
        disabled,
        ..CodeAction::default()
    };
    Some((CodeActionOrCommand::CodeAction(action), merge))
}

pub(crate) fn code_action(
    server: &mut Server,
    params: CodeActionParams,
) -> Answer<Vec<CodeActionOrCommand>> {
    let only = params.context.only.as_deref();
    let fixes = wanted(only, &CodeActionKind::QUICKFIX);
    let files = creates_files(server);
    let creates = files && wanted(only, &CodeActionKind::REFACTOR);
    let extracts = files && wanted(only, &CodeActionKind::REFACTOR_EXTRACT);
    let inlines = wanted(only, &CodeActionKind::REFACTOR_INLINE);
    let rewrites = wanted(only, &CodeActionKind::REFACTOR_REWRITE);
    if !(fixes || creates || extracts || inlines || rewrites) {
        return Ok(Vec::new());
    }
    let uri = params.text_document.uri.as_str();
    let (Some(path), Some(document)) =
        (server.session.paths.relative_uri(uri), server.document(uri))
    else {
        return Ok(Vec::new());
    };
    let range = SourceRange::new(
        server
            .session
            .encoding
            .document_offset(document, params.range.start),
        server
            .session
            .encoding
            .document_offset(document, params.range.end),
    );
    let mut actions: Vec<CodeActionOrCommand> = Vec::new();
    let mut merge = None;
    if fixes {
        let source = document.source();
        for problem in server
            .shared
            .index
            .problems_in(document)
            .iter()
            .filter(|problem| {
                // The server offers the page name quick fix from anywhere on the warning's line, such
                // as with the cursor on `title::`.
                let start = match problem.kind {
                    ProblemKind::UrlUnsafePageName { .. } => source[..problem.range.start]
                        .rfind('\n')
                        .map_or(0, |at| at + 1),
                    _ => problem.range.start,
                };
                start <= range.end && range.start <= problem.range.end
            })
        {
            if let Some(action) =
                write_weekday(server, &params.text_document.uri, document, problem)
            {
                actions.push(action);
            } else if let Some((action, offered)) = rename_to_safe_name(server, &path, problem) {
                actions.push(action);
                merge = merge.or(offered);
            }
        }
    }
    if creates {
        actions.extend(
            server
                .shared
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
                .shared
                .index
                .block_page(&path, range)
                .filter(|page| page.append.is_some() || !taken(server, &page.path))
                .and_then(|page| {
                    turn_into_page(server, &params.text_document.uri, document, &page)
                }),
        );
    }
    if (inlines || rewrites)
        && let Some(found) = server.shared.index.reference_replacements(&path, range)
    {
        let uri = &params.text_document.uri;
        if inlines {
            actions.push(replace(
                server,
                uri,
                document,
                REPLACE_WITH_TEXT,
                CodeActionKind::REFACTOR_INLINE,
                &found.text,
            ));
        }
        if rewrites {
            actions.push(replace(
                server,
                uri,
                document,
                REPLACE_WITH_EMBED,
                CodeActionKind::REFACTOR_REWRITE,
                &found.embed,
            ));
        }
    }
    // The page that receives the blocks shows once the editor has applied the merge and the
    // page's file is gone; a merge the person does not choose leaves the file, and nothing shows.
    if merge.is_some() {
        server.session.merge = merge;
    }
    // An action that would edit another editor's unsaved page is left out.
    actions.retain(|action| match action {
        CodeActionOrCommand::CodeAction(CodeAction {
            edit: Some(edit), ..
        }) => crate::features::sync::check_edit(server, edit).is_ok(),
        _ => true,
    });
    Ok(actions)
}
