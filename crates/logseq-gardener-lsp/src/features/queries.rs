//! `lsg/queries`: the lines to draw under each `{{query …}}` macro and `#+BEGIN_QUERY` block
//! of a document, as Logseq draws a query's results in place: a title with the count of
//! results, then the matching blocks under the title of their page, or the matching pages.
//!
//! LSP has no request for text drawn between lines, so a client asks with this one and draws
//! the lines itself, as Neovim does with virtual lines. A line that shows a block's or a
//! page's text carries the file's URI and the line, so the client can open the page there.

use logseq_gardener_sdk::index::QueryLineKind;
use lsp_types::{Position, TextDocumentIdentifier};
use serde::{Deserialize, Serialize};

use crate::clock;
use crate::dispatch::Answer;
use crate::server::{Server, open_document};

pub(crate) const QUERIES: &str = "lsg/queries";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QueriesParams {
    text_document: TextDocumentIdentifier,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Query {
    /// Where the query starts: the macro's first `{`, or `#+BEGIN_QUERY`.
    position: Position,
    /// Where the query ends. The client draws the lines under this line.
    end: Position,
    lines: Vec<Line>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Line {
    /// The frame before the text: `┃ `, the nesting, and `• ` on a block's first line.
    prefix: String,
    text: String,
    /// `title`, `page`, `breadcrumb`, `text`, `empty` for "No matched result", `failed`,
    /// or `more` for the `…` that ends a long list.
    kind: &'static str,
    /// The file the text comes from.
    #[serde(skip_serializing_if = "Option::is_none")]
    uri: Option<String>,
    /// The line of `uri`, counted from 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<usize>,
}

pub(crate) fn queries(server: &mut Server, params: QueriesParams) -> Answer<Vec<Query>> {
    let uri = params.text_document.uri.as_str();
    let Some(document) = open_document(&server.index, &server.paths, &server.detached, uri) else {
        return Ok(Vec::new());
    };
    let views = server
        .index
        .query_views(&mut server.queries, document, clock::today());
    Ok(views
        .into_iter()
        .map(|view| Query {
            position: server
                .encoding
                .position(document.source(), &document.lines, view.offset),
            end: server
                .encoding
                .position(document.source(), &document.lines, view.end),
            lines: view
                .lines
                .into_iter()
                .map(|line| {
                    let (uri, number) = match line.place {
                        Some((path, number)) => (Some(server.paths.uri(&path)), Some(number)),
                        None => (None, None),
                    };
                    Line {
                        prefix: line.prefix,
                        text: line.text,
                        kind: match line.kind {
                            QueryLineKind::Title => "title",
                            QueryLineKind::Page => "page",
                            QueryLineKind::Breadcrumb => "breadcrumb",
                            QueryLineKind::Text => "text",
                            QueryLineKind::Empty => "empty",
                            QueryLineKind::Failed => "failed",
                            QueryLineKind::More => "more",
                        },
                        uri,
                        line: number,
                    }
                })
                .collect(),
        })
        .collect())
}
