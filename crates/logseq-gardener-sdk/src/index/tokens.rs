//! The Logseq syntax in one document, for an editor to colour: each place that names a page,
//! a block or a property key, each planning date, and each block's task marker and priority.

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
}

/// One place of Logseq syntax in a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SyntaxToken {
    pub range: SourceRange,
    pub kind: TokenKind,
}

impl IndexedDocument {
    /// Every link, tag, embed, block reference, block id, property key, planning date, task
    /// marker and priority of the document, in source order. A token that starts inside the one before it is
    /// left out, so no two tokens overlap.
    pub fn syntax_tokens(&self) -> Vec<SyntaxToken> {
        let mut found: Vec<SyntaxToken> = self
            .occurrences
            .iter()
            .map(|occurrence| SyntaxToken {
                range: occurrence.range,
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
            })
            .chain(self.planning_dates.iter().map(|(range, _)| SyntaxToken {
                range: *range,
                kind: TokenKind::PlanningDate,
            }))
            .collect();
        for bullet in &self.bullets {
            task_tokens(self.source(), bullet.start, &mut found);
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
        found
    }
}

/// The task marker and the priority of the first line of the block whose bullet's line
/// starts at `bullet`, where Logseq's parser reads them: the marker first, then the priority
/// after the marker's white space.
fn task_tokens(source: &str, bullet: usize, found: &mut Vec<SyntaxToken>) {
    let Ok((mut start, mut rest)) = title_at(source, bullet) else {
        return;
    };
    if let Some(marker) = marker_of(rest) {
        found.push(SyntaxToken {
            range: SourceRange::new(start, start + marker.len()),
            kind: TokenKind::TaskMarker,
        });
        let after = &rest[marker.len()..];
        let text = after.trim_start_matches([' ', '\t']);
        start += rest.len() - text.len();
        rest = text;
    }
    if priority_of(rest).is_some() {
        found.push(SyntaxToken {
            range: SourceRange::new(start, start + 4),
            kind: TokenKind::Priority,
        });
    }
}
