//! `lsg/embeds`: the lines to draw under each `{{embed ((uuid))}}` and `{{embed [[Page]]}}` of a
//! document, as Logseq draws an embed in place: the embedded block and its children, or the
//! embedded page's title and blocks.
//!
//! LSP has no request for text drawn between lines, so a client asks with this one and
//! draws the lines itself, as Neovim does with virtual lines. A client says it does so with
//! `experimental.lsgEmbeds: true` in its capabilities; its inlay hints then leave out the
//! first line each embed already shows. The server sends `workspace/inlayHint/refresh` when
//! an embed's lines change, and the client fetches the lines again then.

use logseq_gardener_sdk::index::{EmbedLineKind, EmbedTarget, SourceRange};
use lsp_types::{Position, TextDocumentIdentifier};
use serde::{Deserialize, Serialize};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) const EMBEDS: &str = "lsg/embeds";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmbedsParams {
    text_document: TextDocumentIdentifier,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Embed {
    /// Where the embed's `{{` starts.
    position: Position,
    /// The embedded block's id, in lower case, for a block embed.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    /// The embedded page's name as written, for a page embed.
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<String>,
    lines: Vec<Line>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Line {
    /// The frame before the text: `┃ ` for each embed around the line, the nesting, and `• `
    /// on a block's first line.
    prefix: String,
    text: String,
    /// `text`, `title` for an embedded page's title, `tooDeep` for Logseq's "Embed depth is
    /// too deep", or `more` for the `…` that ends a long embed.
    kind: &'static str,
}

/// Whether the client draws embeds itself.
pub(crate) fn client_draws_embeds(server: &Server) -> bool {
    server
        .session
        .client
        .experimental
        .as_ref()
        .and_then(|experimental| experimental.get("lsgEmbeds"))
        .and_then(serde_json::Value::as_bool)
        == Some(true)
}

pub(crate) fn embeds(server: &mut Server, params: EmbedsParams) -> Answer<Vec<Embed>> {
    let Some(path) = server
        .session
        .paths
        .relative_uri(params.text_document.uri.as_str())
    else {
        return Ok(Vec::new());
    };
    let Some(document) = server.shared.index.document(&path) else {
        return Ok(Vec::new());
    };
    let whole = SourceRange::new(0, document.source().len());
    Ok(server
        .shared
        .index
        .embeds(&path, whole)
        .into_iter()
        .map(|embed| Embed {
            position: server.session.encoding.position(
                document.source(),
                &document.lines,
                embed.offset,
            ),
            id: match &embed.target {
                EmbedTarget::Block(id) => Some(id.clone()),
                EmbedTarget::Page(_) => None,
            },
            page: match embed.target {
                EmbedTarget::Page(name) => Some(name),
                EmbedTarget::Block(_) => None,
            },
            lines: embed
                .lines
                .into_iter()
                .map(|line| Line {
                    prefix: line.prefix,
                    text: line.text,
                    kind: match line.kind {
                        EmbedLineKind::Text => "text",
                        EmbedLineKind::Title => "title",
                        EmbedLineKind::TooDeep => "tooDeep",
                        EmbedLineKind::More => "more",
                    },
                })
                .collect(),
        })
        .collect())
}
