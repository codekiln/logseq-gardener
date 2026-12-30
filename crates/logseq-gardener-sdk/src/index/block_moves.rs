//! Moving blocks to another page: the blocks leave their page with their children and go
//! to the end of the page a name leads to, as dragging a bullet onto another page does in
//! Logseq.

use std::fmt;
use std::path::{Path, PathBuf};

use super::block_pages::{at_end, at_top_level, block_at};
use super::{GardenIndex, PageId, Replacement, SourceRange, TreeBlock, block_tree};

/// The change that moves blocks to another page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockMove {
    /// The receiving page's title: the title of the page with a file, the journal's title in
    /// the garden's `:journal/page-title-format`, or the name as given for a new page.
    pub name: String,
    /// The receiving page's file, or the file Logseq would create for it, relative to the
    /// garden root.
    pub path: PathBuf,
    /// Whether the receiving page is a journal.
    pub journal: bool,
    /// The moved blocks, each at the top level, in source order.
    pub text: String,
    /// The edit that adds the blocks to the end of the receiving page's file. `None` for a
    /// page without a file, which gets a new file holding `text`.
    pub append: Option<Replacement>,
    /// The edits that take the blocks out of their document, in source order.
    pub edits: Vec<Replacement>,
    /// The number of blocks moved, not counting their children.
    pub blocks: usize,
}

impl BlockMove {
    /// `Move the block to Fruit`, or `Move 2 blocks to Fruit`.
    pub fn title(&self) -> String {
        match self.blocks {
            1 => format!("Move the block to {}", self.name),
            blocks => format!("Move {blocks} blocks to {}", self.name),
        }
    }

    /// The text of a new file for the receiving page, ending with a line break.
    pub fn new_file_text(&self) -> String {
        format!("{}\n", self.text)
    }
}

/// Why [`GardenIndex::move_blocks`] moves nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveRefusal {
    /// The index holds no document at the path.
    NoDocument,
    /// The range holds no block, such as on the page properties above the first block.
    NoBlock,
    /// The page name is empty.
    NoName,
    /// The name leads to the page that holds the blocks.
    SamePage(String),
    /// Several files answer to the name.
    Ambiguous(String),
    /// The name makes no file name.
    NoFileName(String),
    /// A line of a block is indented less than the block's first line.
    Indentation,
}

impl fmt::Display for MoveRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocument => write!(f, "the file is not in the garden"),
            Self::NoBlock => write!(f, "no block is there"),
            Self::NoName => write!(f, "give the name of a page"),
            Self::SamePage(name) => write!(f, "the block is already on {name}"),
            Self::Ambiguous(name) => write!(f, "several pages answer to {name}"),
            Self::NoFileName(name) => write!(f, "{name} makes no file name"),
            Self::Indentation => {
                write!(
                    f,
                    "a line of the block is indented less than its first line"
                )
            }
        }
    }
}

impl GardenIndex {
    /// The change that moves blocks of a document, with their children, to the end of the
    /// page `name` leads to, as Logseq moves a block whose bullet is dragged onto another
    /// page.
    ///
    /// An empty range moves the deepest block that holds it. Any other range moves each
    /// block whose first line starts in the range and whose parent does not, and the block
    /// that holds the range's start when no block starts in it. Each block arrives at the
    /// top level, keeping every line of its text, so its properties and `id::` go with it.
    ///
    /// The name leads to a page as `[[` does: a title or an alias to the page's file, a
    /// journal's title to the journal, and any other name to the file Logseq would create.
    /// Outer `[[` and `]]` are left out.
    pub fn move_blocks(
        &self,
        path: &Path,
        range: SourceRange,
        name: &str,
    ) -> Result<BlockMove, MoveRefusal> {
        let document = self.documents.get(path).ok_or(MoveRefusal::NoDocument)?;
        let source = document.source();
        let name = name.trim();
        let name = name
            .strip_prefix("[[")
            .and_then(|inside| inside.strip_suffix("]]"))
            .unwrap_or(name)
            .trim();
        if name.is_empty() {
            return Err(MoveRefusal::NoName);
        }

        let tree = block_tree(source);
        let mut moved = Vec::new();
        if range.start < range.end {
            let from = source[..range.start].rfind('\n').map_or(0, |n| n + 1);
            top_blocks_in(&tree.blocks, from, range.end, &mut moved);
        }
        if moved.is_empty() {
            moved.push(block_at(&tree.blocks, range.start).ok_or(MoveRefusal::NoBlock)?);
        }

        let mut texts = Vec::new();
        let mut edits = Vec::new();
        for block in &moved {
            texts.push(at_top_level(block.range.text(source)).ok_or(MoveRefusal::Indentation)?);
            let end = block.range.end;
            // The block leaves with the line break after it, or with the one before it at
            // the end of a page that has no line break there.
            let removal = if source[end..].starts_with("\r\n") {
                SourceRange::new(block.range.start, end + 2)
            } else if source[end..].starts_with('\n') {
                SourceRange::new(block.range.start, end + 1)
            } else {
                SourceRange::new(block.range.start.saturating_sub(1), end)
            };
            // Removals that touch become one, so no two overlap.
            match edits.last_mut() {
                Some(Replacement { range: last, .. }) if last.end >= removal.start => {
                    *last = SourceRange::new(last.start, removal.end.max(last.end));
                }
                _ => edits.push(Replacement {
                    range: removal,
                    text: String::new(),
                }),
            }
        }
        let text = texts.join("\n");

        let (title, journal, page_path, append) = match self.page_id(name) {
            PageId::Document(page) if *page == *path => {
                let title = document.title.clone().unwrap_or_else(|| name.to_owned());
                return Err(MoveRefusal::SamePage(title));
            }
            PageId::Document(page) => {
                let page_document = self.documents.get(&*page).ok_or(MoveRefusal::NoDocument)?;
                (
                    page_document
                        .title
                        .clone()
                        .unwrap_or_else(|| name.to_owned()),
                    page_document.journal.is_some(),
                    page.to_path_buf(),
                    Some(at_end(page_document, &text)),
                )
            }
            PageId::Ambiguous(_) => return Err(MoveRefusal::Ambiguous(name.to_owned())),
            page => {
                let new_path = self
                    .new_page_path(name)
                    .ok_or_else(|| MoveRefusal::NoFileName(name.to_owned()))?;
                if new_path == path {
                    return Err(MoveRefusal::SamePage(name.to_owned()));
                }
                let (title, journal) = match page {
                    PageId::Journal(date) => (self.journal_title(date), true),
                    _ => (name.to_owned(), false),
                };
                // A file the index holds without a title for the name, such as an empty
                // one, takes the blocks at its end.
                let append = self
                    .documents
                    .get(&new_path)
                    .map(|page_document| at_end(page_document, &text));
                (title, journal, new_path, append)
            }
        };
        Ok(BlockMove {
            name: title,
            path: page_path,
            journal,
            text,
            append,
            edits,
            blocks: moved.len(),
        })
    }
}

/// Each block whose first line starts from `from` up to `to` and whose parent does not, in
/// source order.
fn top_blocks_in<'a>(
    blocks: &'a [TreeBlock],
    from: usize,
    to: usize,
    found: &mut Vec<&'a TreeBlock>,
) {
    for block in blocks {
        if block.range.start >= to {
            break;
        }
        if block.range.start >= from {
            found.push(block);
        } else if block.range.end >= from {
            top_blocks_in(&block.children, from, to, found);
        }
    }
}
