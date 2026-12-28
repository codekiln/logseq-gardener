//! What an editor shows beside a block reference: the first line of the block it names.

use std::collections::BTreeMap;
use std::path::Path;

use super::{GardenIndex, OccurrenceKind, SourceRange, Target};

/// How many characters of a block's first line a hint shows.
pub const HINT_CHARACTERS: usize = 60;

/// The text to show after one block reference or block embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockHint {
    /// The offset after the reference's last character.
    pub offset: usize,
    /// The id the reference writes, in lower case.
    pub id: String,
    /// Whether the hint follows a block embed rather than a block reference.
    pub embed: bool,
    /// The first line of the block that holds text, without a heading's `#` marks, and
    /// shortened to [`HINT_CHARACTERS`] characters with `…` after them.
    pub text: String,
}

/// The first line of a block that holds text, as a hint shows it.
fn hint_text(lines: &[String]) -> Option<String> {
    let line = lines
        .iter()
        .map(|line| line.trim())
        .find(|line| !line.is_empty())?;
    let marks = line.len() - line.trim_start_matches('#').len();
    let line = match line[marks..].strip_prefix(' ') {
        Some(title) if (1..=6).contains(&marks) && !title.trim().is_empty() => title.trim(),
        _ => line,
    };
    let mut text: String = line.chars().take(HINT_CHARACTERS).collect();
    if text.len() < line.len() {
        text.push('…');
    }
    Some(text)
}

impl GardenIndex {
    /// A hint for each block reference and block embed of a document that ends inside
    /// `range`, in source order. A reference to an id that no block writes, or to a block
    /// without text, gets none.
    pub fn block_hints(&self, path: &Path, range: SourceRange) -> Vec<BlockHint> {
        let Some(document) = self.documents.get(path) else {
            return Vec::new();
        };
        let mut texts: BTreeMap<&str, Option<String>> = BTreeMap::new();
        document
            .occurrences
            .iter()
            .filter(|occurrence| {
                matches!(
                    occurrence.kind,
                    OccurrenceKind::BlockReference | OccurrenceKind::BlockEmbed
                ) && range.start <= occurrence.range.end
                    && occurrence.range.end <= range.end
            })
            .filter_map(|occurrence| {
                let Target::Block(id) = &occurrence.target else {
                    return None;
                };
                let text = texts
                    .entry(id.as_str())
                    .or_insert_with(|| hint_text(&self.block_text(id)?))
                    .clone()?;
                Some(BlockHint {
                    offset: occurrence.range.end,
                    id: id.clone(),
                    embed: occurrence.kind == OccurrenceKind::BlockEmbed,
                    text,
                })
            })
            .collect()
    }
}
