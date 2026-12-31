//! Completion in the browser's block editor: the items `textDocument/completion` gives at the
//! editor's caret, over the page's text with the block's lines holding the editor's unsaved
//! text.
//!
//! The browser counts in UTF-16 code units, as a `textarea` does; this module converts its
//! caret to a byte offset and each item's range back.

use std::path::PathBuf;

use logseq_gardener_sdk::index::{
    BlockIdWrite, CompletionContext, CompletionKind, LineIndex, completion_context_with,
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
/// tags, properties and block references answer: the items of `/` commands move the caret or
/// edit other lines.
pub(crate) fn items(
    server: &Server,
    uri: &str,
    text: &str,
    line: usize,
    content: &str,
    caret: usize,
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
    let Some((context, found)) = completion::items_at(server, uri, &edited.text, offset) else {
        return Some(json!({ "items": [] }));
    };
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
}
