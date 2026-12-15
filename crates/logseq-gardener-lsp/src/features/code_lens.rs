//! `textDocument/codeLens`: on the first line of a page with pages under it, a lens such as
//! `3 pages under Fruit`, as Logseq lists those pages in the Hierarchy section at the bottom
//! of the page. The lens runs `lsg.namespacePages` with the page's URI, which answers with
//! the pages and where each is.

use lsp_types::{CodeLens, CodeLensParams, Command, Position, Range};
use serde_json::Value;

use crate::dispatch::Answer;
use crate::features::commands::NAMESPACE_PAGES;
use crate::server::Server;

pub(crate) fn code_lens(server: &mut Server, params: CodeLensParams) -> Answer<Vec<CodeLens>> {
    let uri = params.text_document.uri;
    let Some(path) = server.paths.relative_uri(uri.as_str()) else {
        return Ok(Vec::new());
    };
    let Some(lens) = server.index.namespace_lens(&path) else {
        return Ok(Vec::new());
    };
    let count = lens.pages.len();
    let noun = if count == 1 { "page" } else { "pages" };
    Ok(vec![CodeLens {
        range: Range::new(Position::new(0, 0), Position::new(0, 0)),
        command: Some(Command {
            title: format!("{count} {noun} under {}", lens.name),
            command: NAMESPACE_PAGES.to_owned(),
            arguments: Some(vec![Value::String(uri.as_str().to_owned())]),
        }),
        data: None,
    }])
}
