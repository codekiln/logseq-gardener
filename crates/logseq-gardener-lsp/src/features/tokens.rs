//! `textDocument/semanticTokens/full`: the Logseq syntax of the open document, so the
//! editor colours links, tags, block references, property keys, planning dates, task
//! markers, priorities, highlights and macros. The first line of a `DONE`, `CANCELED` or
//! `CANCELLED` block carries the `deprecated` modifier, which Neovim links to
//! `DiagnosticDeprecated` and draws struck through, as Logseq draws a finished task.
//!
//! The legend uses standard token types, which an editor's colour scheme already colours:
//! Neovim links `@lsp.type.class` to `@type`, `decorator` to `@attribute`, `macro` to
//! `@constant.macro`, `property` to `@property`, `number` to `@number`, `keyword` to
//! `@keyword`, `enumMember` to `@constant`, `comment` to `@comment`, `string` to `@string`
//! and `function` to `@function`.
//! The plain text of a finished task's first line is a `comment`, which colour schemes dim,
//! as Logseq shows that line at 0.6 opacity. A highlight, `^^text^^` or `==text==`, is a
//! `string`: no standard type means highlighted text, and in a Markdown buffer only this
//! server sends `string`, so a configuration can link `@lsp.type.string.markdown` to a
//! group with a background to draw it as Logseq does. A macro's `{{name` and `}}` are a
//! `function`, since a macro calls what Logseq renders in its place and the `macro` type
//! already marks block references. A property line Logseq hides from the reader, such as
//! `id:: …` or `collapsed:: true`, is one `comment` too, so it recedes as it vanishes in
//! Logseq. The `#+BEGIN_QUERY` and `#+END_QUERY` lines of a block, and those of every other
//! `#+BEGIN_…` block, are a `keyword` like a task marker, so the colour scheme shows where
//! each block opens and closes. Logseq draws the block in place of those lines.
//! Each line of a drawer such as `:LOGBOOK:` … `:END:` is a `comment`, as Logseq shows a
//! drawer folded and at half opacity.

use logseq_gardener_sdk::index::TokenKind;
use lsp_types::request::SemanticTokensRefresh;
use lsp_types::{
    SemanticToken, SemanticTokenModifier, SemanticTokenType, SemanticTokens,
    SemanticTokensFullOptions, SemanticTokensLegend, SemanticTokensOptions, SemanticTokensParams,
    SemanticTokensResult, SemanticTokensServerCapabilities, WorkDoneProgressOptions,
};

use crate::dispatch::Answer;
use crate::server::Server;

/// The token types, in the order of the legend.
const TYPES: [(TokenKind, SemanticTokenType); 10] = [
    (TokenKind::Page, SemanticTokenType::CLASS),
    (TokenKind::Tag, SemanticTokenType::DECORATOR),
    (TokenKind::Block, SemanticTokenType::MACRO),
    (TokenKind::PropertyKey, SemanticTokenType::PROPERTY),
    (TokenKind::PlanningDate, SemanticTokenType::NUMBER),
    (TokenKind::TaskMarker, SemanticTokenType::KEYWORD),
    (TokenKind::Priority, SemanticTokenType::ENUM_MEMBER),
    (TokenKind::Text, SemanticTokenType::COMMENT),
    (TokenKind::Highlight, SemanticTokenType::STRING),
    (TokenKind::Macro, SemanticTokenType::FUNCTION),
];

/// The bit of the one token modifier, `deprecated`, in a token's modifier set.
const FINISHED: u32 = 1;

pub(crate) fn options() -> SemanticTokensServerCapabilities {
    SemanticTokensServerCapabilities::SemanticTokensOptions(SemanticTokensOptions {
        work_done_progress_options: WorkDoneProgressOptions::default(),
        legend: SemanticTokensLegend {
            token_types: TYPES.iter().map(|(_, name)| name.clone()).collect(),
            token_modifiers: vec![SemanticTokenModifier::DEPRECATED],
        },
        range: None,
        full: Some(SemanticTokensFullOptions::Bool(true)),
    })
}

fn type_index(kind: TokenKind) -> u32 {
    // A hidden property line and a drawer's line share the `comment` type with a finished
    // task's text, and a block's `#+BEGIN_NAME` and `#+END_NAME` share `keyword` with a
    // task marker.
    let kind = match kind {
        TokenKind::HiddenProperty | TokenKind::Drawer => TokenKind::Text,
        TokenKind::BlockDelimiter => TokenKind::TaskMarker,
        other => other,
    };
    TYPES
        .iter()
        .position(|(each, _)| *each == kind)
        .expect("every kind is in the legend") as u32
}

pub(crate) fn semantic_tokens_full(
    server: &mut Server,
    params: SemanticTokensParams,
) -> Answer<Option<SemanticTokensResult>> {
    let Some(path) = server
        .session
        .paths
        .relative_uri(params.text_document.uri.as_str())
    else {
        return Ok(None);
    };
    let Some(document) = server.shared.index.document(&path) else {
        return Ok(None);
    };
    let mut data = Vec::new();
    let (mut line, mut character) = (0, 0);
    for token in document.syntax_tokens_hiding(&server.shared.index.settings().hidden_properties) {
        let range = server.session.encoding.range(document, token.range);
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
            token_modifiers_bitset: if token.finished { FINISHED } else { 0 },
        });
        (line, character) = (range.start.line, range.start.character);
    }
    Ok(Some(SemanticTokensResult::Tokens(SemanticTokens {
        result_id: None,
        data,
    })))
}

/// The settings that change the semantic tokens: the garden's hidden properties, which
/// [`semantic_tokens_full`] reads, and its comma-separated keys, which change the page names
/// the index finds in property values.
pub(crate) fn token_settings(server: &Server) -> (Vec<String>, Vec<String>) {
    let settings = server.shared.index.settings();
    (
        settings.hidden_properties.clone(),
        settings.comma_separated_properties.clone(),
    )
}

/// Ask the client to fetch semantic tokens again after the settings were read again, when
/// the [`token_settings`] differ from `before` and a document is open.
pub(crate) fn refresh(server: &mut Server, before: &(Vec<String>, Vec<String>)) {
    if token_settings(server) == *before || server.session.buffers.is_empty() {
        return;
    }
    let supported = server
        .session
        .client
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.semantic_tokens.as_ref())
        .and_then(|tokens| tokens.refresh_support)
        == Some(true);
    if supported {
        server.request::<SemanticTokensRefresh>(());
    }
}
