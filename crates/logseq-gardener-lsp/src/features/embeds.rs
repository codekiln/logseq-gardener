//! `lsg/blockEmbeds`: the lines to draw under each `{{embed ((uuid))}}` of a document, the
//! embedded block and its children, as Logseq draws a block embed in place.
//!
//! LSP has no request for text drawn between lines, so a client asks with this one and
//! draws the lines itself, as Neovim does with virtual lines. A client says it does so with
//! `experimental.lsgBlockEmbeds: true` in its capabilities; its inlay hints then leave out the
//! first line each embed already shows. The server sends `workspace/inlayHint/refresh` when
//! an embed's lines change, and the client fetches the lines again then.

use logseq_gardener_sdk::index::{EmbedLineKind, SourceRange};
use lsp_types::{Position, TextDocumentIdentifier};
use serde::{Deserialize, Serialize};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) const BLOCK_EMBEDS: &str = "lsg/blockEmbeds";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BlockEmbedsParams {
    text_document: TextDocumentIdentifier,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BlockEmbed {
    /// Where the embed's `{{` starts.
    position: Position,
    /// The embedded block's id, in lower case.
    id: String,
    lines: Vec<Line>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Line {
    /// The frame before the text: `┃ ` for each embed around the line, the nesting, and `• `
    /// on a block's first line.
    prefix: String,
    text: String,
    /// `text`, `tooDeep` for Logseq's "Embed depth is too deep", or `more` for the `…` that
    /// ends a long embed.
    kind: &'static str,
}

/// Whether the client draws block embeds itself.
pub(crate) fn client_draws_embeds(server: &Server) -> bool {
    server
        .client
        .experimental
        .as_ref()
        .and_then(|experimental| experimental.get("lsgBlockEmbeds"))
        .and_then(serde_json::Value::as_bool)
        == Some(true)
}

pub(crate) fn block_embeds(
    server: &mut Server,
    params: BlockEmbedsParams,
) -> Answer<Vec<BlockEmbed>> {
    let Some(path) = server.paths.relative_uri(params.text_document.uri.as_str()) else {
        return Ok(Vec::new());
    };
    let Some(document) = server.index.document(&path) else {
        return Ok(Vec::new());
    };
    let whole = SourceRange::new(0, document.source().len());
    Ok(server
        .index
        .block_embeds(&path, whole)
        .into_iter()
        .map(|embed| BlockEmbed {
            position: server
                .encoding
                .position(document.source(), &document.lines, embed.offset),
            id: embed.id,
            lines: embed
                .lines
                .into_iter()
                .map(|line| Line {
                    prefix: line.prefix,
                    text: line.text,
                    kind: match line.kind {
                        EmbedLineKind::Text => "text",
                        EmbedLineKind::TooDeep => "tooDeep",
                        EmbedLineKind::More => "more",
                    },
                })
                .collect(),
        })
        .collect())
}
