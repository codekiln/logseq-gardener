//! `textDocument/semanticTokens/full`: the Logseq syntax of the open document, so the
//! editor colours links, tags, block references, property keys, planning dates, task
//! markers and priorities.
//!
//! The legend uses standard token types, which an editor's colour scheme already colours:
//! Neovim links `@lsp.type.class` to `@type`, `decorator` to `@attribute`, `macro` to
//! `@constant.macro`, `property` to `@property`, `number` to `@number`, `keyword` to
//! `@keyword` and `enumMember` to `@constant`.

use logseq_gardener_sdk::index::TokenKind;
use lsp_types::{
    SemanticToken, SemanticTokenType, SemanticTokens, SemanticTokensFullOptions,
    SemanticTokensLegend, SemanticTokensOptions, SemanticTokensParams, SemanticTokensResult,
    SemanticTokensServerCapabilities, WorkDoneProgressOptions,
};

use crate::dispatch::Answer;
use crate::server::Server;

/// The token types, in the order of the legend.
const TYPES: [(TokenKind, SemanticTokenType); 7] = [
    (TokenKind::Page, SemanticTokenType::CLASS),
    (TokenKind::Tag, SemanticTokenType::DECORATOR),
    (TokenKind::Block, SemanticTokenType::MACRO),
    (TokenKind::PropertyKey, SemanticTokenType::PROPERTY),
    (TokenKind::PlanningDate, SemanticTokenType::NUMBER),
    (TokenKind::TaskMarker, SemanticTokenType::KEYWORD),
    (TokenKind::Priority, SemanticTokenType::ENUM_MEMBER),
];

pub(crate) fn options() -> SemanticTokensServerCapabilities {
    SemanticTokensServerCapabilities::SemanticTokensOptions(SemanticTokensOptions {
        work_done_progress_options: WorkDoneProgressOptions::default(),
        legend: SemanticTokensLegend {
            token_types: TYPES.iter().map(|(_, name)| name.clone()).collect(),
            token_modifiers: Vec::new(),
        },
        range: None,
        full: Some(SemanticTokensFullOptions::Bool(true)),
    })
}

fn type_index(kind: TokenKind) -> u32 {
    TYPES
        .iter()
        .position(|(each, _)| *each == kind)
        .expect("every kind is in the legend") as u32
}

pub(crate) fn semantic_tokens_full(
    server: &mut Server,
    params: SemanticTokensParams,
) -> Answer<Option<SemanticTokensResult>> {
    let Some(path) = server.paths.relative_uri(params.text_document.uri.as_str()) else {
        return Ok(None);
    };
    let Some(document) = server.index.document(&path) else {
        return Ok(None);
    };
    let mut data = Vec::new();
    let (mut line, mut character) = (0, 0);
    for token in document.syntax_tokens() {
        let range = server.encoding.range(document, token.range);
        // A token may not span lines unless the client says it can show one; none of
        // Logseq's links does in practice.
        if range.start.line != range.end.line {
            continue;
        }
        let delta_line = range.start.line - line;
        let delta_start = if delta_line == 0 {
            range.start.character - character
        } else {
            range.start.character
        };
        data.push(SemanticToken {
            delta_line,
            delta_start,
            length: range.end.character - range.start.character,
            token_type: type_index(token.kind),
            token_modifiers_bitset: 0,
        });
        (line, character) = (range.start.line, range.start.character);
    }
    Ok(Some(SemanticTokensResult::Tokens(SemanticTokens {
        result_id: None,
        data,
    })))
}
