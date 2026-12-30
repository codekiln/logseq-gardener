//! `textDocument/formatting` and `textDocument/rangeFormatting`: the SDK's page formatter,
//! which today aligns the columns of each Markdown table and leaves every other line as
//! written.
//!
//! The request's options, such as `tabSize` and `insertSpaces`, are ignored: a Logseq page
//! keeps the indentation it was written with.

use logseq_gardener_sdk::format::{Change, changes};
use logseq_gardener_sdk::index::LineIndex;
use lsp_types::{DocumentFormattingParams, DocumentRangeFormattingParams, Range, TextEdit};

use crate::dispatch::Answer;
use crate::features::folding::current_text;
use crate::server::Server;

pub(crate) fn formatting(
    server: &mut Server,
    params: DocumentFormattingParams,
) -> Answer<Vec<TextEdit>> {
    Ok(edits(server, params.text_document.uri.as_str(), |_| true))
}

pub(crate) fn range_formatting(
    server: &mut Server,
    params: DocumentRangeFormattingParams,
) -> Answer<Vec<TextEdit>> {
    let first = params.range.start.line as usize;
    let last = params.range.end.line as usize;
    Ok(edits(server, params.text_document.uri.as_str(), |change| {
        change.lines.start <= last && first < change.lines.end
    }))
}

/// The protocol edits of the changes `keep` selects, for the document's current text.
fn edits(server: &Server, uri: &str, keep: impl Fn(&Change) -> bool) -> Vec<TextEdit> {
    let Some(text) = current_text(server, uri) else {
        return Vec::new();
    };
    let lines = LineIndex::new(text);
    let at = |offset| server.session.encoding.position(text, &lines, offset);
    changes(text)
        .into_iter()
        .filter(|change| keep(change))
        .flat_map(|change| change.edits)
        .map(|edit| TextEdit {
            range: Range::new(at(edit.range.start), at(edit.range.end)),
            new_text: edit.text,
        })
        .collect()
}
