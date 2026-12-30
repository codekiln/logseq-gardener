//! `lsg/embeds`: the lines to draw under each `{{embed ((uuid))}}` and `{{embed [[Page]]}}` of a
//! document, as Logseq draws an embed in place: the embedded block and its children, or the
//! embedded page's title and blocks.
//!
//! LSP has no request for text drawn between lines, so a client asks with this one and
//! draws the lines itself, as Neovim does with virtual lines. A client says it does so with
//! `experimental.lsgEmbeds: true` in its capabilities; its inlay hints then leave out the
//! first line each embed already shows. The server sends `workspace/inlayHint/refresh` when
//! an embed's lines change, and the client fetches the lines again then.
//!
//! A query in an embedded block gets its results under its last line, run as its own block
//! on the embedded page, with the kinds `lsg/queries` gives its lines, unless the request
//! has `queries: false`. A change to any page
//! can change what such a query matches, so a client fetches the embeds again after a change
//! to another page when they show a query's results.

use logseq_gardener_sdk::index::{EmbedLineKind, EmbedQueries, EmbedTarget, SourceRange};
use lsp_types::{Position, TextDocumentIdentifier};
use serde::{Deserialize, Serialize};

use crate::clock;
use crate::dispatch::Answer;
use crate::features::queries::query_line_kind;
use crate::server::Server;

pub(crate) const EMBEDS: &str = "lsg/embeds";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmbedsParams {
    text_document: TextDocumentIdentifier,
    /// Whether to run the queries in embedded blocks and show their results; `true` when
    /// left out. A client whose switch hides query results sends `false`.
    queries: Option<bool>,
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
    /// too deep", `more` for the `…` that ends a long embed, or `query` for a line of a
    /// query's results.
    kind: &'static str,
    /// For a line of a query's results, the kind `lsg/queries` gives the line.
    #[serde(skip_serializing_if = "Option::is_none")]
    query: Option<&'static str>,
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
    let mut queries = EmbedQueries {
        queries: &mut server.shared.queries,
        today: clock::today(),
        utc_offset: clock::utc_offset(),
    };
    let views = if params.queries.unwrap_or(true) {
        server
            .shared
            .index
            .embeds_with_queries(&path, whole, &mut queries)
    } else {
        server.shared.index.embeds(&path, whole)
    };
    Ok(views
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
                        EmbedLineKind::Query(_) => "query",
                    },
                    query: match line.kind {
                        EmbedLineKind::Query(kind) => Some(query_line_kind(kind)),
                        _ => None,
                    },
                })
                .collect(),
        })
        .collect())
}
