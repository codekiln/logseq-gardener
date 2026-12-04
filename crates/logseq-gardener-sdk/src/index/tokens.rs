//! The Logseq syntax in one document, for an editor to colour: each place that names a page,
//! a block or a property key, and each planning date.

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
}

/// One place of Logseq syntax in a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SyntaxToken {
    pub range: SourceRange,
    pub kind: TokenKind,
}

impl IndexedDocument {
    /// Every link, tag, embed, block reference, block id, property key and planning date
    /// of the document, in source order. A token that starts inside the one before it is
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
