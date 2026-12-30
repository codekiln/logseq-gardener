//! A page's linked references as blocks an editor can change and write back: each block
//! that names the page, with all its children, as the lines its page holds. Logseq 0.10.15
//! lists them below the page, grouped by page, each block under its parents and with its
//! children, and edits each one in place
//! ([`references*`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245)).
//! The blocks, their order and their breadcrumbs come from
//! [`GardenIndex::reference_blocks`], as the Journals view shows them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::references::Subject;
use super::{BlockTree, GardenIndex, PageId, Reference, SourceRange, TreeBlock, block_tree};

/// A page's linked references, in the order Logseq lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedReferences {
    /// The page's title.
    pub title: String,
    /// How many blocks name the page, which Logseq shows as `3 Linked References`.
    pub count: usize,
    /// The blocks to edit. A block that sits inside another one of its page shows only
    /// inside that one, so no two blocks share a line.
    pub blocks: Vec<LinkedReferenceBlock>,
}

/// One block that names the page, with its children, as the lines of its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedReferenceBlock {
    pub path: PathBuf,
    /// The title of the block's page.
    pub page: String,
    /// The first line of each of the block's nearest ancestors, outermost first, after `…`
    /// when older ones come before them, as Logseq's breadcrumb shows them.
    pub breadcrumb: Vec<String>,
    /// The block's first line in its page, counted from 0.
    pub start: usize,
    /// The block's lines and its children's, as the page holds them, indentation included.
    pub lines: Vec<String>,
}

/// The innermost block of `blocks`, or of their children, that holds `offset`.
fn holding(blocks: &[TreeBlock], offset: usize) -> Option<&TreeBlock> {
    let block = blocks
        .iter()
        .find(|block| block.range.start <= offset && offset <= block.range.end)?;
    holding(&block.children, offset).or(Some(block))
}

/// The lines that show the reference at `offset`: its innermost block with its children,
/// the page's properties for a name before the first bullet, or else its one line.
fn reference_range(source: &str, tree: &BlockTree, offset: usize) -> SourceRange {
    if let Some(block) = holding(&tree.blocks, offset) {
        return block.range;
    }
    let first = source[..offset.min(source.len())]
        .rfind('\n')
        .map_or(0, |n| n + 1);
    if let Some(properties) = tree.properties
        && properties.start <= offset
        && offset <= properties.end
    {
        let from = source[..properties.start].rfind('\n').map_or(0, |n| n + 1);
        return SourceRange::new(from, properties.end);
    }
    let end = source[offset.min(source.len())..]
        .find('\n')
        .map_or(source.len(), |n| offset + n);
    SourceRange::new(first, end)
}

impl GardenIndex {
    /// The linked references of the page whose file is `path`, relative to the garden root:
    /// each block of another file that names the page by its title or an alias. A journal's
    /// path needs no file, as Logseq lists the references of a journal that only links name.
    /// `None` for any other path the garden holds no file for.
    pub fn linked_references(&self, path: &Path) -> Option<LinkedReferences> {
        let (page, title) = match self.documents.get(path) {
            Some(document) => (
                PageId::Document(path.to_path_buf().into()),
                document
                    .title
                    .clone()
                    .unwrap_or_else(|| self.page_title_of(path)),
            ),
            None => {
                let date = self.journal_date_of(path)?;
                (PageId::Journal(date), self.journal_title(date))
            }
        };
        let references: Vec<Reference> = self
            .references(&Subject::Page(page), false)
            .into_iter()
            .filter(|reference| reference.path != path)
            .collect();
        let shown = self.reference_blocks(&references);
        let mut trees: HashMap<PathBuf, BlockTree> = HashMap::new();
        let mut found: Vec<(&super::ReferenceBlock, SourceRange)> = Vec::new();
        for block in &shown {
            let Some(page_document) = self.documents.get(&block.path) else {
                continue;
            };
            let source = page_document.source();
            let tree = trees
                .entry(block.path.clone())
                .or_insert_with(|| block_tree(source));
            let range = reference_range(source, tree, block.reference.range.start);
            found.push((block, range));
        }
        let mut blocks = Vec::new();
        for (block, range) in &found {
            let inside = found.iter().any(|(other, other_range)| {
                other.path == block.path
                    && other_range != range
                    && other_range.start <= range.start
                    && range.end <= other_range.end
            });
            if inside {
                continue;
            }
            let page_document = &self.documents[&block.path];
            let source = page_document.source();
            let end = source[range.end.min(source.len())..]
                .find('\n')
                .map_or(source.len(), |n| range.end + n);
            let lines = source[range.start..end]
                .split('\n')
                .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
                .collect();
            let mut breadcrumb = Vec::new();
            if block.more_ancestors {
                breadcrumb.push("…".to_owned());
            }
            breadcrumb.extend(block.breadcrumb.iter().map(|(_, text)| text.clone()));
            blocks.push(LinkedReferenceBlock {
                path: block.path.clone(),
                page: self.page_title_of(&block.path),
                breadcrumb,
                start: page_document.lines.position(range.start).line,
                lines,
            });
        }
        Some(LinkedReferences {
            title,
            count: shown.len(),
            blocks,
        })
    }
}
