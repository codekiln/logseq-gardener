//! Turning a block into a page: the nested blocks go to a new page named after the block,
//! and the block becomes a link to that page.

use std::path::{Path, PathBuf};

use super::{GardenIndex, PageId, Replacement, SourceRange, TreeBlock, block_tree};

/// The words Logseq reads as a task marker at the start of a block.
const MARKERS: [&str; 10] = [
    "TODO",
    "DOING",
    "DONE",
    "LATER",
    "NOW",
    "WAITING",
    "WAIT",
    "CANCELED",
    "CANCELLED",
    "IN-PROGRESS",
];

/// Text that makes a block's first line something other than a plain page name.
const MARKUP: [&str; 14] = [
    "[", "]", "#", "`", "((", "{{", "**", "~~", "==", "^^", "$$", "::", "://", "<",
];

/// The change that turns one block into a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockPage {
    /// The new page's name: the block's first line, or the journal's title in the garden's
    /// `:journal/page-title-format` for a first line that spells a date.
    pub name: String,
    /// The file Logseq would create for the page, relative to the garden root.
    pub path: PathBuf,
    /// Whether the page is a journal.
    pub journal: bool,
    /// The text of the new file: the nested blocks, with the first of them at the top level.
    pub text: String,
    /// The edits to the block's document, in source order. They write the first line as a
    /// link to the page, remove the block's `collapsed::` line and remove the nested blocks.
    pub edits: Vec<Replacement>,
}

impl GardenIndex {
    /// The change that turns the block at `range` of a document into a page, as the Logseq
    /// plugin "Turn into page" does. The range picks the block whose own lines hold both of
    /// its ends. The page's name is the block's first line after its heading marks, task
    /// marker and priority, or the name inside a first line that is one page link.
    ///
    /// `None` for a block without nested blocks, for a first line with other markup or no
    /// text, for a name that a file already answers to or that makes no file name, when the
    /// index holds a document at the file Logseq would create, and when a nested line is
    /// indented less than the first nested block.
    pub fn block_page(&self, path: &Path, range: SourceRange) -> Option<BlockPage> {
        let document = self.documents.get(path)?;
        let source = document.source();
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, range.start)?;
        let nested = block.children.first()?.range.start;
        if range.start > range.end || range.end >= nested {
            return None;
        }

        let line_end = source[block.range.start..]
            .find('\n')
            .map_or(source.len(), |n| block.range.start + n);
        let written = written_name(source, block.range.start, line_end)?;
        let name = written.text(source);
        let (name, link) = match name.strip_prefix("[[").and_then(|n| n.strip_suffix("]]")) {
            Some(inside) => (inside, false),
            None => (name, true),
        };
        if name.is_empty()
            || name != name.trim()
            || name.starts_with(['/', '>', '|'])
            || name.ends_with('/')
            || MARKUP.iter().any(|markup| name.contains(markup))
        {
            return None;
        }
        let (title, journal) = match self.page_id(name) {
            PageId::Journal(date) => (self.journal_title(date), true),
            PageId::Name(_) => (name.to_owned(), false),
            PageId::Document(_) | PageId::Ambiguous(_) => return None,
        };
        let new_path = self.new_page_path(name)?;
        if self.documents.contains_key(&new_path) {
            return None;
        }

        let text = at_top_level(&source[nested..block.range.end])?;
        let mut edits = Vec::new();
        if link {
            edits.push(Replacement {
                range: written,
                text: format!("[[{name}]]"),
            });
        }
        // Each removal starts at the line break before the text it removes, so the two
        // ranges touch and never overlap.
        if let Some(collapsed) = collapsed_line(source, line_end, nested) {
            edits.push(Replacement {
                range: collapsed,
                text: String::new(),
            });
        }
        edits.push(Replacement {
            range: SourceRange::new(nested - 1, block.range.end),
            text: String::new(),
        });
        Some(BlockPage {
            name: title,
            path: new_path,
            journal,
            text,
            edits,
        })
    }
}

/// The deepest block whose range holds `offset`, also at the range's end.
fn block_at(blocks: &[TreeBlock], offset: usize) -> Option<&TreeBlock> {
    let block = blocks
        .iter()
        .find(|block| block.range.start <= offset && offset <= block.range.end)?;
    block_at(&block.children, offset).or(Some(block))
}

/// The range of a first line's text after its indentation, dash, heading marks, task marker
/// and priority, without the white space at its end.
fn written_name(source: &str, line_start: usize, line_end: usize) -> Option<SourceRange> {
    let line = &source[line_start..line_end];
    let mut rest = line.trim_start();
    rest = rest.strip_prefix('-')?.trim_start();
    let marks = rest.len() - rest.trim_start_matches('#').len();
    if (1..=6).contains(&marks) && rest[marks..].starts_with(' ') {
        rest = rest[marks..].trim_start();
    }
    if let Some(after) = MARKERS
        .iter()
        .find_map(|marker| rest.strip_prefix(marker)?.strip_prefix(' '))
    {
        rest = after.trim_start();
    }
    if let Some(after) = ["[#A]", "[#B]", "[#C]"]
        .iter()
        .find_map(|priority| rest.strip_prefix(priority)?.strip_prefix(' '))
    {
        rest = after.trim_start();
    }
    let start = line_end - rest.len();
    let end = start + rest.trim_end().len();
    (start < end).then_some(SourceRange::new(start, end))
}

/// The range of the block's `collapsed::` line among its own lines after the first, from
/// the line break before it to its end.
fn collapsed_line(source: &str, first_line_end: usize, nested: usize) -> Option<SourceRange> {
    let mut start = first_line_end;
    while start + 1 < nested {
        let end = source[start + 1..nested]
            .find('\n')
            .map_or(nested, |n| start + 1 + n);
        let collapsed = source[start + 1..end]
            .trim()
            .split_once("::")
            .is_some_and(|(key, _)| key.eq_ignore_ascii_case("collapsed"));
        if collapsed {
            return Some(SourceRange::new(start, end));
        }
        start = end;
    }
    None
}

/// `nested` with the indentation of its first line taken off every line. `None` when a line
/// with text is indented less.
fn at_top_level(nested: &str) -> Option<String> {
    let indentation = &nested[..nested.len() - nested.trim_start_matches([' ', '\t']).len()];
    let lines: Option<Vec<&str>> = nested
        .split('\n')
        .map(|line| match line.strip_prefix(indentation) {
            Some(rest) => Some(rest),
            None if line.trim().is_empty() => Some(""),
            None => None,
        })
        .collect();
    Some(lines?.join("\n"))
}
