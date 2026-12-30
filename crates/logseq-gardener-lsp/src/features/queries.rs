//! `lsg/queries`: the lines to draw under each `{{query …}}` macro and `#+BEGIN_QUERY` block
//! of a document, as Logseq draws a query's results in place: a title with the count of
//! results, then the matching blocks under the title of their page, or the matching pages.
//!
//! LSP has no request for text drawn between lines, so a client asks with this one and draws
//! the lines itself, as Neovim does with virtual lines. A line that shows a block's or a
//! page's text carries the file's URI and the line, so the client can open the page there.
//!
//! A query Logseq shows as a table gets the table's lines, its columns lined up. Each query
//! also says whether it shows as a table, its columns, the columns its results offer and
//! its sort, so a client can offer them. `lsg.queryTable` switches a query between a list
//! and a table, sorts its table by a column, or shows or hides a column, writing the
//! properties Logseq writes: `query-table::`, `query-sort-by::` and `query-sort-desc::`, and
//! `query-properties::`.
//!
//! `lsg.queryResults` answers with the blocks the query at a position matches, each with
//! its page, the blocks above it and its lines as its page holds them, so a client can show
//! them for editing and write each one back to its page, as Logseq edits a result in place.

use logseq_gardener_sdk::index::{QueryLineKind, Replacement, TableChange};
use lsp_types::{MessageType, Position, TextDocumentIdentifier};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::clock;
use crate::dispatch::{Answer, failed, invalid};
use crate::server::{Server, open_document};

pub(crate) const QUERIES: &str = "lsg/queries";
pub(crate) const QUERY_TABLE: &str = "lsg.queryTable";
pub(crate) const QUERY_RESULTS: &str = "lsg.queryResults";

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
    /// The lines of the query's block, from its first line to the last before its first
    /// child, so a client can tell which query a cursor on the block means.
    #[serde(skip_serializing_if = "Option::is_none")]
    block: Option<BlockLines>,
    /// Whether the results show as a table.
    table: bool,
    /// Whether `lsg.queryTable` can switch the query between a list and a table.
    switch: bool,
    /// The columns the table shows, in order.
    columns: Vec<String>,
    /// Every column the results offer.
    keys: Vec<String>,
    /// The column the rows sort by, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    sort_by: Option<String>,
    descending: bool,
}

#[derive(Serialize)]
pub(crate) struct BlockLines {
    start: u32,
    end: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Line {
    /// The frame before the text: `┃ `, the nesting, and `• ` on a block's first line.
    prefix: String,
    text: String,
    /// `title`, `page`, `breadcrumb`, `text`, `empty` for "No matched result", `failed`,
    /// `more` for the `…` that ends a long list, or, in a table, `header` for the
    /// columns' titles, `rule` for the line under them and `row` for a result.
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
    let Some(document) = open_document(&server.shared.index, server.session, uri) else {
        return Ok(Vec::new());
    };
    let views = server.shared.index.query_views(
        &mut server.shared.queries,
        document,
        clock::today(),
        clock::utc_offset(),
    );
    Ok(views
        .into_iter()
        .map(|view| Query {
            block: view.block.lines.map(|(start, end)| BlockLines {
                start: document.lines.position(start).line as u32,
                end: document
                    .lines
                    .position(end.saturating_sub(1).max(start))
                    .line as u32,
            }),
            table: view.table.table,
            switch: view.table.switch,
            columns: view.table.columns,
            keys: view.table.keys,
            sort_by: view.table.sort_by,
            descending: view.table.descending,
            position: server.session.encoding.position(
                document.source(),
                &document.lines,
                view.offset,
            ),
            end: server
                .session
                .encoding
                .position(document.source(), &document.lines, view.end),
            lines: view
                .lines
                .into_iter()
                .map(|line| {
                    let (uri, number) = match line.place {
                        Some((path, number)) => {
                            (Some(server.session.paths.uri(&path)), Some(number))
                        }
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
                            QueryLineKind::Header => "header",
                            QueryLineKind::Rule => "rule",
                            QueryLineKind::Row => "row",
                        },
                        uri,
                        line: number,
                    }
                })
                .collect(),
        })
        .collect())
}

/// The argument of `lsg.queryTable`: a text document, a position on a query's block, and
/// the change: `switch`, `sort` with a `column`, or `column` with a `column` and `shown`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueryTableArgument {
    text_document: TextDocumentIdentifier,
    position: Position,
    change: String,
    column: Option<String>,
    shown: Option<bool>,
}

/// Change the table of the query whose block holds a position, as Logseq's switch beside
/// the count, a click on a column's title, and the settings dialog do.
pub(crate) fn query_table(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{QUERY_TABLE} takes one argument with textDocument, position and change: \
             switch, sort with column, or column with column and shown"
        ))
    };
    let argument: QueryTableArgument = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let change = match (argument.change.as_str(), argument.column, argument.shown) {
        ("switch", _, _) => TableChange::Switch,
        ("sort", Some(column), _) => TableChange::Sort(column),
        ("column", Some(name), Some(shown)) => TableChange::Column { name, shown },
        _ => return Err(takes()),
    };
    let uri = argument.text_document.uri.as_str();
    let Some(path) = server.session.paths.relative_uri(uri) else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let Some(document) = server.shared.index.document(&path) else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let offset = server
        .session
        .encoding
        .document_offset(document, argument.position);
    let found = server.shared.index.query_table_edits(
        &mut server.shared.queries,
        document,
        offset,
        clock::today(),
        &change,
    );
    let (edits, title) = match found {
        Ok(found) => found,
        Err(refusal) => {
            let message = format!("lsg lsp changed no query table: {refusal}.");
            server.show(MessageType::WARNING, &message);
            return Err(failed(message));
        }
    };
    let replacements: Vec<&Replacement> = edits.iter().collect();
    super::commands::send_replacements(server, &path, &replacements, &title)?;
    Ok(Some(json!({ "title": title })))
}

/// The argument of `lsg.queryResults`: a text document and a position on a query's block.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueryResultsArgument {
    text_document: TextDocumentIdentifier,
    position: Position,
}

/// The blocks the query whose block holds a position matches: its title, then for each
/// block its file's URI, its page's title, the first lines of the blocks above it, its
/// first line counted from 0 and its lines with its children's. A query that matches pages
/// or fails answers with `refusal`, which says why.
pub(crate) fn query_results(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: QueryResultsArgument = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{QUERY_RESULTS} takes one argument with textDocument and position"
            ))
        })?;
    let uri = argument.text_document.uri.as_str();
    let Some(document) = open_document(&server.shared.index, server.session, uri) else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let offset = server
        .session
        .encoding
        .document_offset(document, argument.position);
    match server.shared.index.query_results(
        &mut server.shared.queries,
        document,
        offset,
        clock::today(),
    ) {
        Ok(results) => Ok(Some(json!({
            "title": results.title,
            "blocks": results
                .blocks
                .into_iter()
                .map(|block| json!({
                    "uri": server.session.paths.uri(&block.path),
                    "page": block.page,
                    "breadcrumb": block.breadcrumb,
                    "start": block.start,
                    "lines": block.lines,
                }))
                .collect::<Vec<_>>(),
        }))),
        Err(refusal) => Ok(Some(json!({ "refusal": refusal.to_string() }))),
    }
}
