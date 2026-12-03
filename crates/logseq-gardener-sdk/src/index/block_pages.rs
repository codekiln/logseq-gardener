//! Turning a block into a page: the nested blocks go to the page named after the block, a
//! new page or the end of one that has a file, and the block becomes a link to that page.

use std::path::{Path, PathBuf};

use super::rename::append;
use super::{
    GardenIndex, IndexedDocument, PageId, Replacement, SourceRange, TreeBlock, block_tree,
};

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
    /// The page's name. For a page without a file it is the block's first line, or the
    /// journal's title in the garden's `:journal/page-title-format` for a first line that
    /// spells a date. For a page with a file it is that page's title.
    pub name: String,
    /// The page's file, or the file Logseq would create for it, relative to the garden root.
    pub path: PathBuf,
    /// Whether the page is a journal.
    pub journal: bool,
    /// The nested blocks, with the first of them at the top level: the text of the new file.
    pub text: String,
    /// The edit that adds the nested blocks to the end of the page's file, for a page that
    /// has a file. `None` for a page without one.
    pub append: Option<Replacement>,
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
    /// A name that one other page or journal with a file answers to, by its title or an
    /// alias, adds the nested blocks to the end of that file, as the plugin moves them after
    /// the page's last block.
    ///
    /// `None` for a block without nested blocks, for a first line with other markup or no
    /// text, for a name that several files answer to, that leads to the block's own page or
    /// that makes no file name, when the index holds a document at the file Logseq would
    /// create, and when a nested line is indented less than the first nested block.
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
        let text = at_top_level(&source[nested..block.range.end])?;
        let (title, journal, new_path, append) = match self.page_id(name) {
            PageId::Document(page) if page != path => {
                let page_document = self.documents.get(&page)?;
                (
                    page_document.title.clone().unwrap_or_else(|| name.into()),
                    page_document.journal.is_some(),
                    page,
                    Some(at_end(page_document, &text)),
                )
            }
            PageId::Document(_) | PageId::Ambiguous(_) => return None,
            page => {
                let new_path = self.new_page_path(name)?;
                if self.documents.contains_key(&new_path) {
                    return None;
                }
                match page {
                    PageId::Journal(date) => (self.journal_title(date), true, new_path, None),
                    _ => (name.to_owned(), false, new_path, None),
                }
            }
        };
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
            append,
            edits,
        })
    }
}

/// The replacement that adds `blocks` to the end of a page's document. It takes the place
/// of an empty bullet that ends the document, as the plugin removes an empty last block.
fn at_end(document: &IndexedDocument, blocks: &str) -> Replacement {
    let source = document.source();
    let written = source.trim_end();
    let last_line = written.rfind('\n').map_or(0, |n| n + 1);
    if &written[last_line..] != "-" {
        return append(document, blocks);
    }
    let mut text = blocks.to_owned();
    if source.ends_with('\n') {
        text.push('\n');
    }
    Replacement {
        range: SourceRange::new(last_line, source.len()),
        text,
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
