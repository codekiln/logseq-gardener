//! Logseq's unlinked references of a page: the blocks of other pages whose text names the
//! page's title or an alias without linking it, as `get-page-unlinked-references` in Logseq
//! 0.10.15's `frontend/db/model.cljs` finds them.

use std::path::Path;

use aho_corasick::AhoCorasick;

use super::{GardenIndex, IndexedDocument, Reference, SourceRange};
use crate::page_names::lookup_key;
use crate::references::is_mention;

impl GardenIndex {
    /// The first mention in each block of another document that names the title or an alias
    /// of the page at `path` without a link, in path and then source order. A mention follows
    /// the boundary rule of the published site's unlinked references: no letter, digit, `#`
    /// or `[[` before the name, and no letter or digit after it. Logbook drawers are skipped,
    /// and the page's own blocks are left out, as Logseq does.
    pub fn unlinked_references(&self, path: &Path) -> Vec<Reference> {
        let Some(page) = self.documents.get(path) else {
            return Vec::new();
        };
        let Some(title) = page.title.as_deref() else {
            return Vec::new();
        };
        let mut names: Vec<String> = std::iter::once(lookup_key(title))
            .chain(page.aliases.iter().map(|alias| lookup_key(alias)))
            .filter(|name| !name.is_empty())
            .collect();
        names.sort();
        names.dedup();
        // Lower-casing every block is most of the work, so a block is lower-cased only when
        // an ASCII name appears in it in some letter case. A name with other characters can
        // change length when lower-cased, so it turns the filter off.
        let filter = names
            .iter()
            .all(|name| name.is_ascii())
            .then(|| {
                AhoCorasick::builder()
                    .ascii_case_insensitive(true)
                    .build(&names)
                    .ok()
            })
            .flatten();
        let may_mention = |text: &str| filter.as_ref().is_none_or(|filter| filter.is_match(text));
        let mut found = Vec::new();
        for document in self.documents.values() {
            if document.path() == path || !may_mention(document.source()) {
                continue;
            }
            for (start, end) in block_spans(document) {
                let source = &document.source()[start..end];
                if !may_mention(source) {
                    continue;
                }
                if let Some(range) = first_mention(source, &names) {
                    found.push(Reference {
                        path: document.path().to_owned(),
                        range: SourceRange {
                            start: start + range.start,
                            end: start + range.end,
                        },
                    });
                }
            }
        }
        found
    }
}

/// The byte spans of a document's blocks: the text before the first bullet, such as page
/// properties, when it holds any, then each bullet up to the next bullet.
fn block_spans(document: &IndexedDocument) -> Vec<(usize, usize)> {
    let length = document.source().len();
    let mut starts: Vec<usize> = document.bullets.iter().map(|bullet| bullet.start).collect();
    if starts.first() != Some(&0) {
        starts.insert(0, 0);
    }
    let mut spans = Vec::with_capacity(starts.len());
    for (index, &start) in starts.iter().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(length);
        if start < end && !document.source()[start..end].trim().is_empty() {
            spans.push((start, end));
        }
    }
    spans
}

/// The range in `source` of the earliest mention of one of `names`, which are lower-cased.
fn first_mention(source: &str, names: &[String]) -> Option<SourceRange> {
    if source.is_ascii() {
        return first_ascii_mention(source, names);
    }
    // Lower-casing can change a character's length, so each byte of the lower-cased text
    // keeps the offset of the character it came from.
    let mut text = String::new();
    let mut origin: Vec<usize> = Vec::new();
    let mut logbook = false;
    let mut line_start = 0;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim().trim_start_matches("- ").trim_start();
        if trimmed.eq_ignore_ascii_case(":LOGBOOK:") {
            logbook = true;
        } else if logbook {
            logbook = !trimmed.eq_ignore_ascii_case(":END:");
        } else {
            for (at, character) in line.char_indices() {
                for lower in character.to_lowercase() {
                    let before = text.len();
                    text.push(lower);
                    origin.extend(std::iter::repeat_n(line_start + at, text.len() - before));
                }
            }
        }
        line_start += line.len();
    }
    let (start, end) = earliest(&text, names)?;
    let last = origin[end - 1];
    let last_length = source[last..].chars().next().map_or(0, char::len_utf8);
    Some(SourceRange {
        start: origin[start],
        end: last + last_length,
    })
}

/// [`first_mention`] for ASCII text, whose lower-cased bytes keep their offsets. A logbook
/// line becomes spaces, which no name holds and the boundary rule reads as a break.
fn first_ascii_mention(source: &str, names: &[String]) -> Option<SourceRange> {
    let mut text = source.to_ascii_lowercase().into_bytes();
    let mut logbook = false;
    let mut line_start = 0;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim().trim_start_matches("- ").trim_start();
        let skip = if trimmed.eq_ignore_ascii_case(":LOGBOOK:") {
            logbook = true;
            true
        } else if logbook {
            logbook = !trimmed.eq_ignore_ascii_case(":END:");
            true
        } else {
            false
        };
        if skip {
            text[line_start..line_start + line.trim_end_matches('\n').len()].fill(b' ');
        }
        line_start += line.len();
    }
    let text = String::from_utf8(text).ok()?;
    let (start, end) = earliest(&text, names)?;
    Some(SourceRange { start, end })
}

/// The start and end in `text` of the earliest name that the boundary rule counts.
fn earliest(text: &str, names: &[String]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for name in names {
        let mut from = 0;
        while let Some(found) = text[from..].find(name.as_str()) {
            let start = from + found;
            let end = start + name.len();
            if best.is_some_and(|(best, _)| best <= start) {
                break;
            }
            if is_mention(text, start, end) {
                best = Some((start, end));
                break;
            }
            from = start + text[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    best
}
