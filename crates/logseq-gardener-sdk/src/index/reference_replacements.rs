//! Replacing a block reference with the block's text or with an embed of the block, as
//! Logseq 0.10.15 does with `mod+shift+r` and with "Replace with text" and "Replace with
//! embed" on a reference's right-click menu.
//!
//! Logseq's `mod+shift+r` puts the block's text without its properties and its `:LOGBOOK:`
//! drawer in place of `((id))`
//! ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3752-L3765)).
//! The menu's "Replace with embed" writes `{{embed ((id))}}`
//! ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3797-L3806)).

use std::collections::BTreeSet;
use std::path::Path;

use super::{
    GardenIndex, IndexedDocument, OccurrenceKind, Replacement, SourceRange, Target, TreeBlock,
    block_tree,
};

/// The two ways to replace one block reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceReplacements {
    /// The id the reference writes, in lower case.
    pub id: String,
    /// The edit that puts the block's text in place of `((id))`. Each line after the first
    /// gets the indentation of the reference's block, so it stays in that block.
    pub text: Replacement,
    /// The edit that puts `{{embed ((id))}}` in place of `((id))`.
    pub embed: Replacement,
}

impl GardenIndex {
    /// The ways to replace the block reference of a document that `range` touches. `None`
    /// when the range touches no `((id))`, when the reference is the target of a labelled
    /// link such as `[label](((id)))` or sits inside an embed, and when no block writes
    /// the id.
    pub fn reference_replacements(
        &self,
        path: &Path,
        range: SourceRange,
    ) -> Option<ReferenceReplacements> {
        let document = self.documents.get(path)?;
        let source = document.source();
        let occurrence = document.occurrences.iter().find(|occurrence| {
            occurrence.kind == OccurrenceKind::BlockReference
                && occurrence.range.start <= range.end
                && range.start <= occurrence.range.end
                && !source[..occurrence.range.start].ends_with("](")
        })?;
        let Target::Block(id) = &occurrence.target else {
            return None;
        };
        let written = &source[occurrence.range.start..occurrence.range.end];
        let inside = written.strip_prefix("((")?.strip_suffix("))")?;
        let location = self.block(id)?;
        let lines = own_lines(location.document, location.site.block_start)?;
        let indent = continuation_indent(document, occurrence.range.start);
        let mut text = String::new();
        for (at, line) in lines.iter().enumerate() {
            if at > 0 {
                text.push('\n');
                if !line.is_empty() {
                    text.push_str(&indent);
                }
            }
            text.push_str(line);
        }
        Some(ReferenceReplacements {
            id: id.clone(),
            text: Replacement {
                range: occurrence.range,
                text,
            },
            embed: Replacement {
                range: occurrence.range,
                text: format!("{{{{embed (({inside}))}}}}"),
            },
        })
    }
}

/// The block of a tree that starts at `start`.
fn block_starting_at(blocks: &[TreeBlock], start: usize) -> Option<&TreeBlock> {
    let block = blocks
        .iter()
        .find(|block| block.range.start <= start && start <= block.range.end)?;
    if block.range.start == start {
        Some(block)
    } else {
        block_starting_at(&block.children, start)
    }
}

/// The lines of the block that starts at `block_start`, without its children, its
/// indentation, its dash, its property lines, its `:LOGBOOK:` drawer and blank lines at its
/// end.
fn own_lines(document: &IndexedDocument, block_start: usize) -> Option<Vec<String>> {
    let source = document.source();
    let tree = block_tree(source);
    let block = block_starting_at(&tree.blocks, block_start)?;
    let end = block
        .children
        .first()
        .map_or(block.range.end, |child| child.range.start);
    let line_of = |offset: usize| document.lines.position(offset).line;
    let mut skipped: BTreeSet<usize> = document
        .properties
        .iter()
        .filter(|property| property.block_start == block_start)
        .map(|property| line_of(property.key_range.start))
        .collect();
    for drawer in &document.drawers {
        let opening = source[drawer.start..drawer.end].trim_start();
        if drawer.start >= block_start
            && drawer.end <= end
            && opening.len() >= ":LOGBOOK:".len()
            && opening[..":LOGBOOK:".len()].eq_ignore_ascii_case(":LOGBOOK:")
        {
            skipped.extend(line_of(drawer.start)..=line_of(drawer.end.saturating_sub(1)));
        }
    }
    let first = line_of(block_start);
    let last = line_of(end.saturating_sub(1).max(block_start));
    let first_text = line_text(document, first);
    let indent = first_text.len() - first_text.trim_start().len();
    let mut lines: Vec<String> = (first..=last)
        .filter(|line| !skipped.contains(line))
        .map(|line| without_bullet(line_text(document, line), indent, line == first).to_owned())
        .collect();
    // The first line may be a property line, as in `- key:: value`; the text then starts on
    // the next line kept.
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    while lines.first().is_some_and(|line| line.trim().is_empty()) {
        lines.remove(0);
    }
    Some(lines)
}

/// A line of the source without its line ending.
fn line_text(document: &IndexedDocument, line: usize) -> &str {
    let (start, end) = document.lines.line_range(line, document.source());
    &document.source()[start..end]
}

/// A line of a block without the block's indentation and its dash. `indent` is how much
/// white space starts the block's first line. Logseq writes a block's later lines two
/// spaces in from its dash.
fn without_bullet(line: &str, indent: usize, first: bool) -> &str {
    let space = line.len() - line.trim_start().len();
    let line = &line[space.min(indent)..];
    if first {
        let line = line.strip_prefix('-').unwrap_or(line);
        line.strip_prefix(' ').unwrap_or(line)
    } else {
        let line = line.strip_prefix(' ').unwrap_or(line);
        line.strip_prefix(' ').unwrap_or(line)
    }
}

/// The white space that starts a later line of the block holding `offset`: the bullet's
/// indentation and two spaces. Before a page's first bullet, the white space that starts
/// the offset's own line.
fn continuation_indent(document: &IndexedDocument, offset: usize) -> String {
    let source = document.source();
    let bullet = document
        .bullets
        .partition_point(|bullet| bullet.start <= offset)
        .checked_sub(1)
        .map(|at| document.bullets[at].start);
    let line_start = |at: usize| source[..at].rfind('\n').map_or(0, |n| n + 1);
    let start = bullet.unwrap_or_else(|| line_start(offset));
    let line = &source[start..];
    let space: String = line
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect();
    if bullet.is_some() {
        format!("{space}  ")
    } else {
        space
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

    use super::*;

    const APPLE: &str = "66f1a2b0-0000-4000-8000-0000000000a1";
    const PEAR: &str = "66f1a2b0-0000-4000-8000-0000000000a2";
    const MISSING: &str = "66f1a2b0-0000-4000-8000-0000000000ff";

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Garden(PathBuf);

    impl Drop for Garden {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn garden(notes: &str) -> (Garden, GardenIndex) {
        let root = std::env::temp_dir().join(format!(
            "lsg-reference-replacements-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, AtomicOrdering::Relaxed)
        ));
        let fruit = format!(
            "- An apple is **red**.\n  id:: {APPLE}\n  colour:: red\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 15:20:11]\n  :END:\n  It keeps for weeks.\n\n  Store it cold.\n\t- A child block\n- A pear\n  id:: {PEAR}\n"
        );
        for (path, text) in [
            ("pages/Fruit.md", fruit.as_str()),
            ("pages/Notes.md", notes),
        ] {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let index = GardenIndex::load(&root).unwrap();
        (Garden(root), index)
    }

    fn at(notes: &str, needle: &str) -> SourceRange {
        let start = notes.find(needle).unwrap() + needle.len();
        SourceRange::new(start, start)
    }

    #[test]
    fn text_leaves_out_properties_logbook_and_children_and_keeps_later_lines_in_the_block() {
        let notes = format!("- Top\n\t- See (({APPLE})) today\n");
        let (_garden, index) = garden(&notes);
        let found = index
            .reference_replacements(Path::new("pages/Notes.md"), at(&notes, "See (("))
            .unwrap();
        assert_eq!(found.id, APPLE);
        assert_eq!(
            found.text.text,
            "An apple is **red**.\n\t  It keeps for weeks.\n\n\t  Store it cold."
        );
        let written = notes.find("((").unwrap();
        assert_eq!(
            found.text.range,
            SourceRange::new(written, written + APPLE.len() + 4)
        );
        assert_eq!(found.embed.text, format!("{{{{embed (({APPLE}))}}}}"));
        assert_eq!(found.embed.range, found.text.range);
    }

    #[test]
    fn a_one_line_block_gives_its_line() {
        let notes = format!("- A (({PEAR})) and (({APPLE}))\n");
        let (_garden, index) = garden(&notes);
        let found = index
            .reference_replacements(Path::new("pages/Notes.md"), at(&notes, "A (("))
            .unwrap();
        assert_eq!(found.text.text, "A pear");
    }

    #[test]
    fn no_replacement_outside_a_plain_reference_or_for_a_missing_block() {
        let notes = format!(
            "- plain text\n- [label]((({APPLE})))\n- {{{{embed (({APPLE}))}}}}\n- (({MISSING}))\n"
        );
        let (_garden, index) = garden(&notes);
        let path = Path::new("pages/Notes.md");
        assert_eq!(
            index.reference_replacements(path, SourceRange::new(4, 4)),
            None
        );
        for needle in ["](((", "{{embed ((", "- (("] {
            assert_eq!(
                index.reference_replacements(path, at(&notes, needle)),
                None,
                "{needle}"
            );
        }
    }
}
