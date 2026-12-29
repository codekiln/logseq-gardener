//! Which function answers each request and notification.
//!
//! A feature adds one line to [`request`] or [`notification`]. Each handler takes the server
//! and its typed parameters; [`run`] and [`notify`] decode the parameters and encode the
//! result.

use lsp_server::{ErrorCode, ResponseError};
use lsp_types::notification::{
    DidChangeTextDocument, DidChangeWatchedFiles, DidCloseTextDocument, DidOpenTextDocument,
    Notification,
};
use lsp_types::request::{
    CodeActionRequest, CodeLensRequest, Completion, DocumentHighlightRequest, DocumentLinkRequest,
    DocumentSymbolRequest, ExecuteCommand, FoldingRangeRequest, Formatting, GotoDefinition,
    HoverRequest, InlayHintRequest, PrepareRenameRequest, RangeFormatting, References, Rename,
    Request, SemanticTokensFullRequest, WorkspaceSymbolRequest,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::features::{
    code_actions, code_lens, commands, completion, definition, embeds, folding, formatting,
    highlights, hover, inlay_hints, links, queries, references, rename, status, symbols, sync,
    tokens, watch,
};
use crate::server::Server;

/// What a request handler returns.
pub(crate) type Answer<T> = Result<T, ResponseError>;

/// Answer a request, or `None` when no handler takes the method.
pub(crate) fn request(server: &mut Server, method: &str, params: Value) -> Option<Answer<Value>> {
    Some(match method {
        CodeActionRequest::METHOD => run(server, params, code_actions::code_action),
        CodeLensRequest::METHOD => run(server, params, code_lens::code_lens),
        Completion::METHOD => run(server, params, completion::completion),
        ExecuteCommand::METHOD => run(server, params, commands::execute_command),
        GotoDefinition::METHOD => run(server, params, definition::definition),
        References::METHOD => run(server, params, references::references),
        HoverRequest::METHOD => run(server, params, hover::hover),
        DocumentHighlightRequest::METHOD => run(server, params, highlights::document_highlight),
        InlayHintRequest::METHOD => run(server, params, inlay_hints::inlay_hint),
        DocumentLinkRequest::METHOD => run(server, params, links::document_link),
        SemanticTokensFullRequest::METHOD => run(server, params, tokens::semantic_tokens_full),
        FoldingRangeRequest::METHOD => run(server, params, folding::folding_range),
        Formatting::METHOD => run(server, params, formatting::formatting),
        RangeFormatting::METHOD => run(server, params, formatting::range_formatting),
        DocumentSymbolRequest::METHOD => run(server, params, symbols::document_symbol),
        WorkspaceSymbolRequest::METHOD => run(server, params, symbols::workspace_symbol),
        PrepareRenameRequest::METHOD => run(server, params, rename::prepare_rename),
        Rename::METHOD => run(server, params, rename::rename),
        embeds::EMBEDS => run(server, params, embeds::embeds),
        queries::QUERIES => run(server, params, queries::queries),
        status::STATUS => run(server, params, status::status),
        status::OCCURRENCE => run(server, params, status::occurrence),
        _ => return None,
    })
}

/// Handle a notification. Returns whether a handler took the method.
pub(crate) fn notification(server: &mut Server, method: &str, params: Value) -> bool {
    match method {
        DidOpenTextDocument::METHOD => notify(server, params, sync::did_open),
        DidChangeTextDocument::METHOD => notify(server, params, sync::did_change),
        DidCloseTextDocument::METHOD => notify(server, params, sync::did_close),
        DidChangeWatchedFiles::METHOD => notify(server, params, watch::did_change_watched_files),
        _ => return false,
    }
    true
}

/// An error response for a request the server understood and cannot carry out; the client
/// shows the message to the person.
pub(crate) fn failed(message: impl Into<String>) -> ResponseError {
    ResponseError {
        code: ErrorCode::RequestFailed as i32,
        message: message.into(),
        data: None,
    }
}

/// An error response for parameters or state the server cannot use.
pub(crate) fn invalid(message: impl Into<String>) -> ResponseError {
    ResponseError {
        code: ErrorCode::InvalidParams as i32,
        message: message.into(),
        data: None,
    }
}

fn run<P: DeserializeOwned, R: Serialize>(
    server: &mut Server,
    params: Value,
    handler: fn(&mut Server, P) -> Answer<R>,
) -> Answer<Value> {
    let params = serde_json::from_value(params).map_err(|error| invalid(error.to_string()))?;
    let result = handler(server, params)?;
    serde_json::to_value(result).map_err(|error| ResponseError {
        code: ErrorCode::InternalError as i32,
        message: error.to_string(),
        data: None,
    })
}

fn notify<P: DeserializeOwned>(server: &mut Server, params: Value, handler: fn(&mut Server, P)) {
    match serde_json::from_value(params) {
        Ok(params) => handler(server, params),
        Err(error) => server.log(&format!("ignored a notification: {error}")),
    }
}
