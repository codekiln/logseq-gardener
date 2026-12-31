//! `lsg.indentBlocks`: move the block at a position, or the blocks of a range, with their
//! children one level in or out, as Tab and Shift+Tab do in Logseq. The command answers with
//! the edit and sends none, so the editor applies it while its key runs: Neovim keeps one undo
//! step for a count, `.` repeat and its visual selection. The live view's Tab runs the same
//! [`indent_outdent`].

use lsp_types::{Position, Range, TextDocumentIdentifier};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::dispatch::{Answer, failed, invalid};
use crate::features::live::blocks::indent_outdent;
use crate::server::Server;

pub(crate) const INDENT_BLOCKS: &str = "lsg.indentBlocks";

/// How the editor indents: LSP's `FormattingOptions`, of which the command reads two.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Options {
    tab_size: Option<u32>,
    insert_spaces: Option<bool>,
}

/// The argument of `lsg.indentBlocks`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct IndentBlocks {
    text_document: TextDocumentIdentifier,
    position: Option<Position>,
    range: Option<Range>,
    indent: bool,
    #[serde(default)]
    options: Options,
}

pub(crate) fn indent_blocks(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{INDENT_BLOCKS} takes one argument with textDocument, position or range, and indent"
        ))
    };
    let argument: IndentBlocks = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let (top, bottom) = match (argument.range, argument.position) {
        (Some(range), _) => (
            range.start.line.min(range.end.line),
            range.start.line.max(range.end.line),
        ),
        (None, Some(position)) => (position.line, position.line),
        (None, None) => return Err(takes()),
    };
    let uri = argument.text_document.uri.as_str();
    let Some(text) = server.session.buffers.get(uri) else {
        return Err(failed(format!("{uri} is not open")));
    };
    let unit = match argument.options {
        Options {
            insert_spaces: Some(true),
            tab_size,
        } => " ".repeat(usize::try_from(tab_size.unwrap_or(2).max(1)).unwrap_or(2)),
        _ => "\t".to_owned(),
    };
    let logical = server.shared.index.settings().logical_outdenting;
    let old: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut lines = old.clone();
    let (Ok(top), Ok(bottom)) = (usize::try_from(top), usize::try_from(bottom)) else {
        return Ok(Some(Value::Null));
    };
    let Some(shifted) = indent_outdent(&mut lines, top, bottom, argument.indent, &unit, logical)
    else {
        return Ok(Some(Value::Null));
    };
    // The smallest run of lines that changed.
    let same_start = old
        .iter()
        .zip(&lines)
        .take_while(|(old, new)| old == new)
        .count();
    let same_end = old[same_start..]
        .iter()
        .rev()
        .zip(lines[same_start..].iter().rev())
        .take_while(|(old, new)| old == new)
        .count();
    Ok(Some(json!({
        "start": same_start,
        "end": old.len() - same_end,
        "lines": &lines[same_start..lines.len() - same_end],
        "line": shifted.line,
        "moved": shifted.moved,
    })))
}
