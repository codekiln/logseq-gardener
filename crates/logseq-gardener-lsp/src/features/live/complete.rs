//! Completion in the browser's block editor: the items `textDocument/completion` gives at the
//! editor's caret, over the page's text with the block's lines holding the editor's unsaved
//! text.
//!
//! A `/` or `<` command is applied here, to the page text with the editor's text in place of
//! the block. When only the block's lines change, the browser writes the block's new text into
//! the editor; otherwise the command goes to the buffer as one edit when the person picks it.
//!
//! The browser counts in UTF-16 code units, as a `textarea` does; this module converts its
//! caret to a byte offset and each item's range back.

use std::path::PathBuf;

use logseq_gardener_sdk::index::{
    BlockIdWrite, Candidate, CompletionContext, CompletionKind, LineIndex, Replacement,
    SourceRange, completion_context_with, rank_commands,
};
use lsp_types::CompletionTextEdit;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::blocks;
use crate::clock;
use crate::features::completion;
use crate::server::Server;

/// The page's text with the block on one line holding new text, and the map between offsets
/// of that text and of the block's new text.
#[derive(Debug)]
pub(crate) struct Edited {
    pub(crate) text: String,
    /// For each line of the block's new text: where it starts in that text, where its written
    /// line starts in `text`, and the length of the indent and bullet before it there.
    lines: Vec<(usize, usize, usize)>,
}

/// `text` with the block whose bullet is on `line`, counted from 1, holding `content`, written
/// with the block's indent and bullet as an edit from the browser writes it. `None` when that
/// line starts no block.
pub(crate) fn edited(text: &str, line: usize, content: &str) -> Option<Edited> {
    let own = blocks::own_lines(text, line)?;
    let indent = own.indent.len();
    let mut lines = Vec::new();
    let (mut from, mut written) = (0, own.start);
    for (number, part) in content.split('\n').enumerate() {
        // As `write_block` writes it: `- ` or a lone `-` on the first line, two spaces past
        // the indent on a later line, and nothing on an empty later line.
        let prefix = match (number, part.is_empty()) {
            (0, true) => indent + 1,
            (0, false) => indent + 2,
            (_, true) => 0,
            (_, false) => indent + 2,
        };
        lines.push((from, written, prefix));
        from += part.len() + 1;
        written += prefix + part.len() + 1;
    }
    let mut new = String::with_capacity(text.len() + content.len());
    new.push_str(&text[..own.start]);
    new.push_str(&blocks::write_block(&own.indent, content));
    if text[..own.end].ends_with('\n') {
        new.push('\n');
    }
    new.push_str(&text[own.end..]);
    Some(Edited { text: new, lines })
}

impl Edited {
    /// The offset in `text` of byte `at` of the block's new text.
    pub(crate) fn to_text(&self, at: usize) -> usize {
        let &(from, written, prefix) = self
            .lines
            .iter()
            .rev()
            .find(|(from, ..)| *from <= at)
            .unwrap_or(&self.lines[0]);
        written + prefix + (at - from)
    }

    /// The offset in the block's new text of byte `at` of `text`, or `None` when `at` is
    /// outside the block's lines. An offset inside a line's indent or bullet is the line's
    /// start.
    pub(crate) fn to_content(&self, at: usize, content: &str) -> Option<usize> {
        let index = self
            .lines
            .iter()
            .rposition(|(_, written, _)| *written <= at)?;
        let (from, written, prefix) = self.lines[index];
        let length = content[from..].find('\n').unwrap_or(content.len() - from);
        if at > written + prefix + length {
            return None;
        }
        Some(from + at.saturating_sub(written + prefix))
    }
}

/// The byte offset of UTF-16 code unit `units` of `text`, or its end.
fn byte_of(text: &str, units: usize) -> usize {
    let mut counted = 0;
    for (at, c) in text.char_indices() {
        if counted >= units {
            return at;
        }
        counted += c.len_utf16();
    }
    text.len()
}

/// The number of UTF-16 code units before byte `at` of `text`.
fn units_of(text: &str, at: usize) -> usize {
    text[..at].encode_utf16().count()
}

/// The browser's items for the block editor whose text is `content`, with the caret at UTF-16
/// unit `caret`, of the block on `line` of the buffer at `uri` whose text is `text`. Page links,
/// tags, properties, `/` and `<` commands, and block references answer. After `/`, the
/// matching labels of `plugins`, the page's plugins' commands, follow `lsg`'s own.
pub(crate) fn items(
    server: &Server,
    uri: &str,
    text: &str,
    line: usize,
    content: &str,
    caret: usize,
    plugins: &[String],
) -> Option<Value> {
    let edited = edited(text, line, content)?;
    let offset = edited.to_text(byte_of(content, caret));
    let comma_separated = &server.shared.index.settings().comma_separated_properties;
    if let Some(context) = completion_context_with(&edited.text, offset, comma_separated)
        && context.kind == CompletionKind::BlockReference
    {
        let items = block_items(server, uri, &edited, line, content, &context);
        return Some(json!({ "items": items }));
    }
    let Some((context, found)) = completion::found_at(server, uri, &edited.text, offset) else {
        return Some(json!({ "items": [] }));
    };
    if is_command(&context) {
        let items = found
            .candidates
            .iter()
            .map(|candidate| command_item(&edited, line, &context, candidate))
            .chain(plugin_items(&edited, content, &context, plugins))
            .collect::<Vec<_>>();
        return Some(json!({ "items": items }));
    }
    let answers = matches!(
        context.kind,
        CompletionKind::PageLink
            | CompletionKind::Tag
            | CompletionKind::PropertyKey
            | CompletionKind::PropertyValue { .. }
            | CompletionKind::PropertyListValue { .. }
    );
    if !answers {
        return Some(json!({ "items": [] }));
    }
    let found = completion::items_of(server, uri, &edited.text, offset, &context, found);
    let lines = LineIndex::new(&edited.text);
    let offset_of = |position| {
        server
            .session
            .encoding
            .offset(&edited.text, &lines, position)
    };
    let items: Vec<Value> = found
        .into_iter()
        .filter(|item| item.command.is_none() && item.additional_text_edits.is_none())
        .filter_map(|item| {
            let Some(CompletionTextEdit::Edit(edit)) = &item.text_edit else {
                return None;
            };
            let from = edited.to_content(offset_of(edit.range.start), content)?;
            let to = edited.to_content(offset_of(edit.range.end), content)?;
            let mut answer = json!({
                "label": item.label,
                "from": units_of(content, from),
                "to": units_of(content, to),
                "text": edit.new_text,
            });
            if let Some(detail) = &item.detail {
                answer["detail"] = json!(detail);
            }
            Some(answer)
        })
        .collect();
    Some(json!({ "items": items }))
}

/// The browser's items after `((`: each block the language server offers there, with the
/// block's whole text as its documentation, and for a block without an id, the `write` that
/// gives it one when the editor's text is saved, as `lsg.writeBlockId` carries it in Neovim.
///
/// The language server leaves out the block under the cursor and its parents by their
/// offsets in the indexed text, the buffer's, so the cursor it is given is the start of the
/// block's bullet, which the editor's longer or shorter text doesn't move.
fn block_items(
    server: &Server,
    uri: &str,
    edited: &Edited,
    line: usize,
    content: &str,
    context: &CompletionContext,
) -> Vec<Value> {
    let Some(own) = blocks::own_lines(&edited.text, line) else {
        return Vec::new();
    };
    let mut at_block = context.clone();
    at_block.replace.start = own.start;
    let here = server.session.paths.relative_uri(uri);
    let found = server.shared.index.completions_for(
        &server.open_paths(),
        here.as_deref(),
        Some(clock::now()),
        Some(&edited.text),
        &at_block,
        completion::LIMIT,
    );
    let (Some(from), Some(to)) = (
        edited.to_content(context.replace.start, content),
        edited.to_content(context.replace.end, content),
    ) else {
        return Vec::new();
    };
    found
        .candidates
        .into_iter()
        .take(completion::LIMIT)
        .map(|candidate| {
            let mut answer = json!({
                "label": candidate.label,
                "from": units_of(content, from),
                "to": units_of(content, to),
                "text": candidate.insert,
            });
            if let Some(page) = &candidate.page {
                answer["detail"] = json!(page);
            }
            if let Some(whole) = &candidate.block_text {
                answer["documentation"] = json!(whole);
            }
            if let Some(write) = &candidate.write_id {
                answer["write"] = json!(IdWrite::from(write));
            }
            answer
        })
        .collect()
}

/// A new block id the browser carries from a chosen item to the save of the editor's text.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IdWrite {
    /// The block's file, relative to the garden root.
    pub(crate) path: PathBuf,
    /// The start of the block's bullet line in the buffer's text.
    pub(crate) block_start: usize,
    /// The block's first line, which must not have changed.
    pub(crate) first_line: String,
    pub(crate) id: String,
}

impl From<&BlockIdWrite> for IdWrite {
    fn from(write: &BlockIdWrite) -> Self {
        Self {
            path: write.path.clone(),
            block_start: write.block_start,
            first_line: write.first_line.clone(),
            id: write.id.clone(),
        }
    }
}

/// The browser's items for the plugins' `/` commands whose labels match the text typed after
/// `/`: each carries its label's index in `plugins` and the typed text's span, which picking
/// it removes before the plugin runs. None after `<`.
fn plugin_items(
    edited: &Edited,
    content: &str,
    context: &CompletionContext,
    plugins: &[String],
) -> Vec<Value> {
    if context.kind != CompletionKind::SlashCommand || plugins.is_empty() {
        return Vec::new();
    }
    let (Some(from), Some(to)) = (
        edited.to_content(context.replace.start, content),
        edited.to_content(context.replace.end, content),
    ) else {
        return Vec::new();
    };
    rank_commands(plugins, &context.typed)
        .into_iter()
        .map(|at| {
            json!({
                "label": plugins[at],
                "plugin": at,
                "from": units_of(content, from),
                "to": units_of(content, to),
            })
        })
        .collect()
}

/// Whether `context` is a `/` or `<` command's.
fn is_command(context: &CompletionContext) -> bool {
    matches!(
        context.kind,
        CompletionKind::SlashCommand | CompletionKind::BlockCommand { .. }
    )
}

/// A command applied to the edited text: the new page text and the caret stops in it, as
/// byte offsets.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Applied {
    pub(crate) text: String,
    pub(crate) stops: Vec<usize>,
}

/// `candidate`'s text in place of the typed command, `replace`, and its edits, applied to
/// `text`. The stops are the candidate's cursor, then, when it has a second stop, that stop and
/// the end of its text, as the snippet Neovim gets.
pub(crate) fn apply(text: &str, replace: SourceRange, candidate: &Candidate) -> Applied {
    let mut edits: Vec<Replacement> = candidate.block_edits.clone();
    edits.push(Replacement {
        range: replace,
        text: candidate.insert.clone(),
    });
    edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
    let mut new = String::with_capacity(text.len() + candidate.insert.len());
    let mut from = 0;
    let mut start = replace.start;
    for edit in &edits {
        new.push_str(&text[from..edit.range.start]);
        if edit.range == replace {
            start = new.len();
        }
        new.push_str(&edit.text);
        from = edit.range.end;
    }
    new.push_str(&text[from..]);
    let end = candidate.insert.len();
    let mut stops = vec![candidate.cursor.unwrap_or(end)];
    if let Some(second) = candidate.second_stop {
        stops.extend([second, end]);
    }
    Applied {
        text: new,
        stops: stops.into_iter().map(|stop| start + stop).collect(),
    }
}

/// The block's new text and the stops in it, as byte offsets of that text, when `applied`
/// changed only the lines of the block on `line` of `before` and writes them as the block
/// editor's text maps to them.
pub(crate) fn in_block(
    before: &str,
    line: usize,
    applied: &Applied,
) -> Option<(String, Vec<usize>)> {
    let old = blocks::own_lines(before, line)?;
    let own = blocks::own_lines(&applied.text, line)?;
    if applied.text[..own.start] != before[..old.start]
        || applied.text[own.end..] != before[old.end..]
    {
        return None;
    }
    let applied = &blank_lines_emptied(applied, own.start, own.end);
    let written = edited(&applied.text, line, &own.text)?;
    if written.text != applied.text {
        return None;
    }
    let stops = applied
        .stops
        .iter()
        .map(|&stop| written.to_content(stop, &own.text))
        .collect::<Option<Vec<_>>>()?;
    Some((own.text, stops))
}

/// `applied` with each line between `start` and `end` that holds only white space emptied, as
/// the block editor's text writes such a line, such as the line inside the quote `<quote`
/// writes. A stop on such a line moves to its start.
fn blank_lines_emptied(applied: &Applied, start: usize, end: usize) -> Applied {
    // The emptied lines, as their start and length in `applied.text`.
    let mut blanks = Vec::new();
    let mut at = start;
    for part in applied.text[start..end].split_inclusive('\n') {
        let body = part.strip_suffix('\n').unwrap_or(part);
        if at > start && !body.is_empty() && body.trim().is_empty() {
            blanks.push((at, body.len()));
        }
        at += part.len();
    }
    let mut text = String::with_capacity(applied.text.len());
    let mut from = 0;
    for &(at, length) in &blanks {
        text.push_str(&applied.text[from..at]);
        from = at + length;
    }
    text.push_str(&applied.text[from..]);
    let stops = applied
        .stops
        .iter()
        .map(|&stop| {
            let before: usize = blanks
                .iter()
                .map(|&(at, length)| stop.saturating_sub(at).min(length))
                .sum();
            stop - before
        })
        .collect();
    Applied { text, stops }
}

/// The browser's item for a command: the block's new text and its stops, in UTF-16 units,
/// when the command changes only the block, or `buffer` when it goes to the buffer.
fn command_item(
    edited: &Edited,
    line: usize,
    context: &CompletionContext,
    candidate: &Candidate,
) -> Value {
    let applied = apply(&edited.text, context.replace, candidate);
    let mut answer = json!({ "label": candidate.label });
    if let Some(detail) = completion::command_detail(candidate) {
        answer["detail"] = json!(detail);
    }
    match in_block(&edited.text, line, &applied) {
        Some((content, stops)) => {
            answer["content"] = json!(content);
            answer["stops"] = json!(
                stops
                    .iter()
                    .map(|&stop| units_of(&content, stop))
                    .collect::<Vec<_>>()
            );
        }
        None => answer["buffer"] = json!(true),
    }
    answer
}

/// The page text after the command named `label` at UTF-16 unit `caret` of `content`, the
/// block editor's text of the block on `line` of `text`, with the line of the block that
/// holds the command's cursor, counted from 1, and the cursor in that block's text in UTF-16
/// units. `None` when no command with that label is offered there.
pub(crate) fn run(
    server: &Server,
    uri: &str,
    text: &str,
    line: usize,
    content: &str,
    caret: usize,
    label: &str,
) -> Option<(String, usize, usize)> {
    let edited = edited(text, line, content)?;
    let offset = edited.to_text(byte_of(content, caret));
    let (context, found) = completion::found_at(server, uri, &edited.text, offset)?;
    if !is_command(&context) {
        return None;
    }
    let candidate = found
        .candidates
        .iter()
        .find(|candidate| candidate.label == label)?;
    let applied = apply(&edited.text, context.replace, candidate);
    let cursor = applied.stops[0];
    let (focus, caret) = block_at(&applied.text, cursor)?;
    Some((applied.text, focus, caret))
}

/// The line, counted from 1, of the block whose own lines hold byte `at` of `text`, and `at`
/// as UTF-16 units of that block's text.
fn block_at(text: &str, at: usize) -> Option<(usize, usize)> {
    let at_line = text[..at].matches('\n').count() + 1;
    (1..=at_line).rev().find_map(|line| {
        let own = blocks::own_lines(text, line)?;
        if at < own.start || at > own.end {
            return None;
        }
        let written = edited(text, line, &own.text)?;
        let inside = written.to_content(at, &own.text)?;
        Some((line, units_of(&own.text, inside)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_block_holds_the_new_text_and_offsets_map_both_ways() {
        let text = "- a\n\t- see\n\t  more\n- b\n";
        let content = "see [[Pe\ntype:: fr";
        let edited = edited(text, 2, content).unwrap();
        assert_eq!(edited.text, "- a\n\t- see [[Pe\n\t  type:: fr\n- b\n");
        // The caret after `[[Pe` and after `fr`.
        assert_eq!(edited.to_text(8), "- a\n\t- see [[Pe".len());
        assert_eq!(
            edited.to_text(content.len()),
            "- a\n\t- see [[Pe\n\t  type:: fr".len()
        );
        assert_eq!(edited.to_content("- a\n\t- see [[".len(), content), Some(6));
        assert_eq!(
            edited.to_content("- a\n\t- see [[Pe\n\t  type:: ".len(), content),
            Some(16)
        );
        // The next block is outside.
        assert_eq!(edited.to_content(edited.text.len() - 2, content), None);
    }

    #[test]
    fn an_empty_first_line_and_a_blank_line() {
        let text = "- x\n";
        let edited = edited(text, 1, "\n\nz").unwrap();
        assert_eq!(edited.text, "-\n\n  z\n");
        assert_eq!(edited.to_text(0), 1);
        assert_eq!(edited.to_text(1), 2);
        assert_eq!(edited.to_text(2), 5);
        assert_eq!(edited.to_text(3), 6);
        assert_eq!(edited.to_content(5, "\n\nz"), Some(2));
    }

    #[test]
    fn utf16_units_and_bytes() {
        assert_eq!(byte_of("é😀a", 3), "é😀".len());
        assert_eq!(units_of("é😀a", "é😀".len()), 3);
        assert_eq!(byte_of("ab", 9), 2);
    }

    #[test]
    fn a_command_inside_a_nested_block_stays_in_the_editor() {
        let before = "- a\n\t- <quo\n- b\n";
        let text = "- a\n\t- #+BEGIN_QUOTE\n\t  \n\t  #+END_QUOTE\n- b\n";
        let stop = "- a\n\t- #+BEGIN_QUOTE\n\t  ".len();
        let applied = Applied {
            text: text.to_owned(),
            stops: vec![stop],
        };
        assert_eq!(
            in_block(before, 2, &applied),
            Some(("#+BEGIN_QUOTE\n\n#+END_QUOTE".to_owned(), vec![14]))
        );
    }

    #[test]
    fn a_change_outside_the_block_goes_to_the_buffer() {
        let before = "- a\n- /week\n- b\n";
        let applied = Applied {
            text: "- a\n- Weekly\n\t- Wins\n- b\n".to_owned(),
            stops: vec![0],
        };
        assert_eq!(in_block(before, 2, &applied), None);
        // An indent the editor's text doesn't map to also goes to the buffer.
        let applied = Applied {
            text: "- a\n- x\n    y\n- b\n".to_owned(),
            stops: vec![0],
        };
        assert_eq!(in_block(before, 2, &applied), None);
    }

    #[test]
    fn the_block_that_holds_a_cursor() {
        let text = "- a\n- Weekly\n\t- Wins\n\t- Plans\n- b\n";
        let at = "- a\n- Weekly\n\t- Wins\n\t- Plans".len();
        assert_eq!(block_at(text, at), Some((4, 5)));
        assert_eq!(block_at(text, 2), Some((1, 0)));
    }
}
