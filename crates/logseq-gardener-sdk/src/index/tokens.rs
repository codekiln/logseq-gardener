//! The Logseq syntax in one document, for an editor to colour: each place that names a page,
//! a block or a property key, each planning date, and each block's task marker and priority.
//! The first line of a finished task is marked whole, so an editor can strike it through as
//! Logseq does, and so is each highlight, `^^text^^` or `==text==`. A macro such as
//! `{{query (task TODO)}}` is marked at its opening braces and name and at its closing braces.
//! A property line Logseq hides, such as `id:: …` or `collapsed:: true`, is one token from
//! its key to the end of its value. A block such as `#+BEGIN_QUERY` … `#+END_QUERY` is
//! marked at `#+BEGIN_QUERY` and at `#+END_QUERY`. Each line of a drawer such as
//! `:LOGBOOK:` … `:END:` is one token, which Logseq shows folded and dimmed.

use super::priorities::priority_of;
use super::task_markers::{marker_of, title_at};
use super::{IndexedDocument, OccurrenceKind, SourceRange};

/// What a [`SyntaxToken`] marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TokenKind {
    /// `[[Page]]`, `{{embed [[Page]]}}`, or a page name in an `alias::`, `aliases::` or
    /// `tags::` value.
    Page,
    /// `#tag` or `#[[multi word]]`.
    Tag,
    /// `((uuid))`, `{{embed ((uuid))}}`, or the value of an `id::` line.
    Block,
    /// The key of a `key:: value` line.
    PropertyKey,
    /// The `<…>` date of a `SCHEDULED:` or `DEADLINE:` line.
    PlanningDate,
    /// The task marker that starts a block's first line, such as `TODO` or `DONE`.
    TaskMarker,
    /// The `[#A]`, `[#B]` or `[#C]` after a block's task marker, or at the start of the
    /// first line of a block without one.
    Priority,
    /// The text between the other tokens of a finished task's first line.
    Text,
    /// The text of a highlight, `^^text^^` or `==text==`, between the other tokens inside it.
    Highlight,
    /// The opening braces and name of a macro, such as `{{query`, or its closing braces.
    Macro,
    /// A property line whose key Logseq hides from the reader, such as `id:: …` or
    /// `collapsed:: true`, from the key to the end of the value.
    HiddenProperty,
    /// `#+BEGIN_NAME` or `#+END_NAME` of a block such as `#+BEGIN_QUERY` … `#+END_QUERY`.
    BlockDelimiter,
    /// One line of a drawer such as `:LOGBOOK:` … `:END:`, without the white space around it.
    Drawer,
}

/// One place of Logseq syntax in a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SyntaxToken {
    pub range: SourceRange,
    pub kind: TokenKind,
    /// The token is on the first line of a block whose task marker is `DONE`, `CANCELED` or
    /// `CANCELLED`, which Logseq draws struck through.
    pub finished: bool,
}

/// The task markers of a block that Logseq strikes through: its stylesheet gives `.done`,
/// `.canceled` and `.cancelled` a line through the text.
const FINISHED: [&str; 3] = ["DONE", "CANCELED", "CANCELLED"];

/// The property keys Logseq 0.10.15 hides from the reader, from `hidden-built-in-properties`
/// in the graph parser's `property.cljs`. The block view leaves out a line with one of them.
const HIDDEN: [&str; 30] = [
    "id",
    "custom-id",
    "background-color",
    "background_color",
    "heading",
    "collapsed",
    "created-at",
    "updated-at",
    "last-modified-at",
    "created_at",
    "last_modified_at",
    "query-table",
    "query-properties",
    "query-sort-by",
    "query-sort-desc",
    "ls-type",
    "hl-type",
    "hl-page",
    "hl-stamp",
    "hl-color",
    "logseq.macro-name",
    "logseq.macro-arguments",
    "logseq.order-list-type",
    "logseq.tldraw.page",
    "logseq.tldraw.shape",
    "todo",
    "doing",
    "now",
    "later",
    "done",
];

impl IndexedDocument {
    /// Every link, tag, embed, block reference, block id, property key, planning date, task
    /// marker, priority, macro delimiter and block delimiter of the document, in source
    /// order. A token that starts inside the one before it is left out, so no two tokens
    /// overlap. A property line whose key Logseq hides is one [`TokenKind::HiddenProperty`]
    /// token in place of the tokens inside it, and each line of a drawer is one
    /// [`TokenKind::Drawer`] token in the same way. [`TokenKind::Highlight`] tokens cover each
    /// highlight between the tokens inside it. On the first line of a finished
    /// task, every token is `finished` and [`TokenKind::Text`] tokens cover the text between
    /// them, from the marker to the end of the line.
    pub fn syntax_tokens(&self) -> Vec<SyntaxToken> {
        self.syntax_tokens_hiding(&[])
    }

    /// The tokens of [`IndexedDocument::syntax_tokens`], where a property line whose key is
    /// one of `hidden` is also one [`TokenKind::HiddenProperty`] token. `hidden` holds keys
    /// in lower case, such as a garden's `:block-hidden-properties` from
    /// [`crate::garden_settings::GardenSettings::hidden_properties`].
    pub fn syntax_tokens_hiding(&self, hidden: &[String]) -> Vec<SyntaxToken> {
        let mut found: Vec<SyntaxToken> = self
            .occurrences
            .iter()
            .map(|occurrence| SyntaxToken {
                range: match occurrence.kind {
                    OccurrenceKind::PageEmbed => inner(self.source(), occurrence.range, "[[", "]]"),
                    OccurrenceKind::BlockEmbed => {
                        inner(self.source(), occurrence.range, "((", "))")
                    }
                    _ => occurrence.range,
                },
                kind: match occurrence.kind {
                    OccurrenceKind::PageLink
                    | OccurrenceKind::PageEmbed
                    | OccurrenceKind::PropertyValue => TokenKind::Page,
                    OccurrenceKind::Tag => TokenKind::Tag,
                    OccurrenceKind::BlockReference
                    | OccurrenceKind::BlockEmbed
                    | OccurrenceKind::BlockId => TokenKind::Block,
                    OccurrenceKind::PropertyKey => TokenKind::PropertyKey,
                },
                finished: false,
            })
            .chain(self.planning_dates.iter().map(|(range, _)| SyntaxToken {
                range: *range,
                kind: TokenKind::PlanningDate,
                finished: false,
            }))
            .chain(self.macros.iter().map(|range| SyntaxToken {
                range: *range,
                kind: TokenKind::Macro,
                finished: false,
            }))
            .chain(self.block_delimiters.iter().map(|range| SyntaxToken {
                range: *range,
                kind: TokenKind::BlockDelimiter,
                finished: false,
            }))
            .collect();
        let mut finished_lines = Vec::new();
        for bullet in &self.bullets {
            if let Some(line) = task_tokens(self.source(), bullet.start, &mut found) {
                finished_lines.push(line);
            }
        }
        let hidden_lines: Vec<SourceRange> = self
            .properties
            .iter()
            .filter(|line| HIDDEN.contains(&line.key.as_str()) || hidden.contains(&line.key))
            .map(|line| {
                SourceRange::new(
                    line.key_range.start,
                    line.value_range.end.max(line.key_range.end + 2),
                )
            })
            .collect();
        let drawer_lines = self
            .drawers
            .iter()
            .flat_map(|drawer| lines_of(self.source(), *drawer))
            .collect::<Vec<_>>();
        let whole_lines: Vec<(SourceRange, TokenKind)> = hidden_lines
            .into_iter()
            .map(|range| (range, TokenKind::HiddenProperty))
            .chain(
                drawer_lines
                    .into_iter()
                    .map(|range| (range, TokenKind::Drawer)),
            )
            .collect();
        if !whole_lines.is_empty() {
            found.retain(|token| {
                !whole_lines
                    .iter()
                    .any(|(line, _)| line.start <= token.range.start && token.range.end <= line.end)
            });
            found.extend(whole_lines.into_iter().map(|(range, kind)| SyntaxToken {
                range,
                kind,
                finished: false,
            }));
        }
        found.sort();
        let mut end = 0;
        found.retain(|token| {
            let keep = token.range.start >= end && token.range.start < token.range.end;
            if keep {
                end = token.range.end;
            }
            keep
        });
        if !self.highlights.is_empty() {
            let mut highlights: Vec<SourceRange> = Vec::new();
            for range in &self.highlights {
                match highlights.last_mut() {
                    Some(last) if range.start < last.end => last.end = last.end.max(range.end),
                    _ => highlights.push(*range),
                }
            }
            let pieces = gaps(&found, &highlights);
            found.extend(pieces.into_iter().map(|range| SyntaxToken {
                range,
                kind: TokenKind::Highlight,
                finished: false,
            }));
            found.sort();
        }
        if !finished_lines.is_empty() {
            mark_finished(&mut found, &finished_lines);
        }
        found
    }
}

/// Each line of `range` that holds more than white space, from its first character that is
/// not white space to its last.
fn lines_of(source: &str, range: SourceRange) -> Vec<SourceRange> {
    let mut lines = Vec::new();
    let mut at = range.start;
    for line in range.text(source).split_inclusive('\n') {
        let trimmed = line.trim_start();
        let text = trimmed.trim_end();
        if !text.is_empty() {
            let start = at + line.len() - trimmed.len();
            lines.push(SourceRange::new(start, start + text.len()));
        }
        at += line.len();
    }
    lines
}

/// The part of `range` from the first `open` to the last `close`, which is the link inside an
/// embed such as `{{embed [[Page]]}}`, so the macro's braces and name get tokens of their own.
fn inner(source: &str, range: SourceRange, open: &str, close: &str) -> SourceRange {
    let text = range.text(source);
    match (text.find(open), text.rfind(close)) {
        (Some(start), Some(end)) if start < end => {
            SourceRange::new(range.start + start, range.start + end + close.len())
        }
        _ => range,
    }
}

/// The parts of each of `spans` that no token of `found` covers. `found` and `spans` are in
/// source order and neither has two ranges that overlap.
fn gaps(found: &[SyntaxToken], spans: &[SourceRange]) -> Vec<SourceRange> {
    let mut pieces = Vec::new();
    let mut index = 0;
    for span in spans {
        while index < found.len() && found[index].range.end <= span.start {
            index += 1;
        }
        let mut gap = span.start;
        let mut each = index;
        while each < found.len() && found[each].range.start < span.end {
            let token = found[each].range;
            if token.start > gap {
                pieces.push(SourceRange::new(gap, token.start));
            }
            gap = gap.max(token.end);
            each += 1;
        }
        if gap < span.end {
            pieces.push(SourceRange::new(gap, span.end));
        }
    }
    pieces
}

/// Marks the tokens on each finished line and adds [`TokenKind::Text`] tokens for the text
/// between them. `lines` and `found` are in source order and no two tokens overlap.
fn mark_finished(found: &mut Vec<SyntaxToken>, lines: &[SourceRange]) {
    let text = gaps(found, lines);
    let mut index = 0;
    for line in lines {
        while index < found.len() && found[index].range.start < line.start {
            index += 1;
        }
        while index < found.len() && found[index].range.start < line.end {
            found[index].finished = true;
            index += 1;
        }
    }
    found.extend(text.into_iter().map(|range| SyntaxToken {
        range,
        kind: TokenKind::Text,
        finished: true,
    }));
    found.sort();
}

/// The task marker and the priority of the first line of the block whose bullet's line
/// starts at `bullet`, where Logseq's parser reads them: the marker first, then the priority
/// after the marker's white space. Returns the line from the marker to its last character
/// that is not white space when the marker is a finished one.
fn task_tokens(source: &str, bullet: usize, found: &mut Vec<SyntaxToken>) -> Option<SourceRange> {
    let (mut start, mut rest) = title_at(source, bullet).ok()?;
    let mut finished = None;
    if let Some(marker) = marker_of(rest) {
        found.push(SyntaxToken {
            range: SourceRange::new(start, start + marker.len()),
            kind: TokenKind::TaskMarker,
            finished: false,
        });
        if FINISHED.contains(&marker) {
            finished = Some(SourceRange::new(start, start + rest.trim_end().len()));
        }
        let after = &rest[marker.len()..];
        let text = after.trim_start_matches([' ', '\t']);
        start += rest.len() - text.len();
        rest = text;
    }
    if priority_of(rest).is_some() {
        found.push(SyntaxToken {
            range: SourceRange::new(start, start + 4),
            kind: TokenKind::Priority,
            finished: false,
        });
    }
    finished
}
