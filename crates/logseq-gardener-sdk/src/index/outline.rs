//! A document's block outline as a tree, and a fuzzy search over page names.
//!
//! [`block_tree`] reads one document's text and lists its bullets as nested [`TreeBlock`]s,
//! each with the source range of the block alone and with its children. An editor folds and
//! lists symbols from it. [`GardenIndex::search_pages`] ranks the pages and journals that
//! have a file by title and alias, in the order `[[` completion uses.
//!
//! ```
//! use logseq_gardener_sdk::index::block_tree;
//!
//! let text = "- Setup\n\t- Install\n- Use\n";
//! let tree = block_tree(text);
//! assert_eq!(tree.blocks[0].first_line, "Setup");
//! assert_eq!(tree.blocks[0].children[0].first_line, "Install");
//! assert_eq!(tree.blocks[0].range.text(text), "- Setup\n\t- Install");
//! ```

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::PathBuf;

use super::completion::{higher, matched};
use super::{GardenIndex, SourceRange};
use crate::ast::Block;
use crate::garden::parse_document;
use crate::outline::Outline;
use crate::page_names::page_alias_spellings;

/// One bullet and the bullets nested under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeBlock {
    /// From the start of the bullet's line to the end of the block's last line that is not
    /// blank, children included.
    pub range: SourceRange,
    /// The bullet's first line without its indentation, dash and the space after it.
    pub first_line: String,
    /// `1`–`6` for a heading block.
    pub heading: Option<u8>,
    /// The block writes `collapsed:: true` and has children.
    pub collapsed: bool,
    pub children: Vec<TreeBlock>,
}

/// The block tree of one document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlockTree {
    /// The page properties before the first bullet.
    pub properties: Option<SourceRange>,
    pub blocks: Vec<TreeBlock>,
}

/// The bullets of `text` as a tree, as the parser nests them.
pub fn block_tree(text: &str) -> BlockTree {
    let parsed = parse_document(text);
    let outline = Outline::from_blocks(&parsed.blocks);
    let properties = match parsed.blocks.first() {
        Some(Block::Properties {
            span: Some(span), ..
        }) => Some(trimmed(text, span.0, span.1)).filter(|range| range.start < range.end),
        _ => None,
    };
    let mut flat: Vec<(usize, Option<usize>, TreeBlock)> = Vec::new();
    for (at, block) in outline.blocks.iter().enumerate() {
        let Some(start) = block.start else {
            continue;
        };
        let start = line_start(text, start);
        let end = outline.blocks[at + 1..]
            .iter()
            .find(|next| next.depth <= block.depth)
            .and_then(|next| next.start)
            .map_or(text.len(), |next| line_start(text, next));
        let line_end = text[start..].find('\n').map_or(text.len(), |n| start + n);
        flat.push((
            at,
            block.parent,
            TreeBlock {
                range: trimmed(text, start, end),
                first_line: without_dash(&text[start..line_end]).to_owned(),
                heading: block.heading,
                collapsed: block.collapsed,
                children: Vec::new(),
            },
        ));
    }
    // Attach children to parents from the last block up, so each child is complete first.
    let mut built: BTreeMap<usize, TreeBlock> = BTreeMap::new();
    let mut roots = Vec::new();
    for (at, parent, mut block) in flat.into_iter().rev() {
        let mut children: Vec<_> = built
            .range(at + 1..)
            .filter(|(child, _)| outline.blocks[**child].parent == Some(at))
            .map(|(child, _)| *child)
            .collect();
        children.sort_unstable();
        block.children = children
            .into_iter()
            .filter_map(|child| built.remove(&child))
            .collect();
        match parent.filter(|parent| outline.blocks[*parent].start.is_some()) {
            Some(_) => {
                built.insert(at, block);
            }
            None => roots.push(block),
        }
    }
    roots.reverse();
    BlockTree {
        properties,
        blocks: roots,
    }
}

fn line_start(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())]
        .rfind('\n')
        .map_or(0, |n| n + 1)
}

/// `start..end` without the white space at its end.
fn trimmed(text: &str, start: usize, end: usize) -> SourceRange {
    let end = end.min(text.len());
    SourceRange::new(start, start + text[start..end].trim_end().len())
}

fn without_dash(line: &str) -> &str {
    let line = line.trim_start();
    let line = line.strip_prefix('-').unwrap_or(line);
    line.strip_prefix(' ').unwrap_or(line).trim_end()
}

/// A page found by [`GardenIndex::search_pages`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageMatch {
    pub title: String,
    /// The file, relative to the garden root.
    pub path: PathBuf,
    /// The alias that matched, when the title did not match better.
    pub alias: Option<String>,
    pub journal: bool,
}

impl GardenIndex {
    /// The pages and journals with a file whose title or alias matches `query`, best first
    /// and at most `limit` of them. Empty text lists them by title.
    pub fn search_pages(&self, query: &str, limit: usize) -> Vec<PageMatch> {
        let query = query.trim().to_lowercase();
        let mut found: Vec<((u8, f64), PageMatch)> = Vec::new();
        for document in self.documents() {
            let Some(title) = &document.title else {
                continue;
            };
            let mut best = matched(&query, &title.to_lowercase()).map(|rank| (rank, None));
            if !query.is_empty() && !document.aliases.is_empty() {
                for alias in page_alias_spellings(&document.document, title) {
                    if let Some(rank) = matched(&query, &alias.to_lowercase())
                        && best.as_ref().is_none_or(|(old, _)| better(rank, *old))
                    {
                        best = Some((rank, Some(alias)));
                    }
                }
            }
            if let Some((rank, alias)) = best {
                found.push((
                    rank,
                    PageMatch {
                        title: title.clone(),
                        path: document.path().to_path_buf(),
                        alias,
                        journal: document.journal.is_some(),
                    },
                ));
            }
        }
        found.sort_by(|(a, x), (b, y)| {
            a.0.cmp(&b.0)
                .then_with(|| higher(a.1, b.1))
                .then_with(|| x.title.to_lowercase().cmp(&y.title.to_lowercase()))
                .then_with(|| x.path.cmp(&y.path))
        });
        found.truncate(limit);
        found.into_iter().map(|(_, page)| page).collect()
    }
}

/// Whether rank `a` sorts before rank `b`.
fn better(a: (u8, f64), b: (u8, f64)) -> bool {
    a.0.cmp(&b.0).then_with(|| higher(a.1, b.1)) == Ordering::Less
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

    use super::*;

    fn names(blocks: &[TreeBlock]) -> Vec<&str> {
        blocks
            .iter()
            .map(|block| block.first_line.as_str())
            .collect()
    }

    #[test]
    fn nests_bullets_and_ends_a_block_after_its_children() {
        let text = "- Setup\n\t- Install\n\t\t- Fetch\n\n- Use\n";
        let tree = block_tree(text);
        assert_eq!(names(&tree.blocks), ["Setup", "Use"]);
        let setup = &tree.blocks[0];
        assert_eq!(names(&setup.children), ["Install"]);
        assert_eq!(names(&setup.children[0].children), ["Fetch"]);
        assert_eq!(setup.range.text(text), "- Setup\n\t- Install\n\t\t- Fetch");
        assert_eq!(tree.blocks[1].range.text(text), "- Use");
        assert_eq!(tree.properties, None);
    }

    #[test]
    fn a_dash_inside_a_code_block_is_text() {
        let text = "- Code\n  ```\n  - not a block\n  ```\n- After\n";
        let tree = block_tree(text);
        assert_eq!(names(&tree.blocks), ["Code", "After"]);
        assert!(tree.blocks[0].range.text(text).ends_with("```"));
    }

    #[test]
    fn reads_headings_and_collapsed_blocks() {
        let text = "- ## Plan\n  collapsed:: true\n\t- Step\n- Open\n\t- Child\n";
        let tree = block_tree(text);
        let plan = &tree.blocks[0];
        assert_eq!(plan.first_line, "## Plan");
        assert_eq!(plan.heading, Some(2));
        assert!(plan.collapsed);
        assert!(!tree.blocks[1].collapsed);
        assert_eq!(tree.blocks[1].heading, None);
    }

    #[test]
    fn reports_page_properties_apart() {
        let text = "alias:: A\ntags:: B\n\n- First\n";
        let tree = block_tree(text);
        assert_eq!(
            tree.properties.map(|range| range.text(text)),
            Some("alias:: A\ntags:: B")
        );
        assert_eq!(names(&tree.blocks), ["First"]);
    }

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Garden(PathBuf);

    impl Drop for Garden {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn garden() -> (Garden, GardenIndex) {
        // One folder per test, because tests run in parallel and each removes its folder.
        let root = std::env::temp_dir().join(format!(
            "lsg-outline-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, AtomicOrdering::Relaxed)
        ));
        for (path, text) in [
            (
                "logseq/config.edn",
                "{:file/name-format :triple-lowbar\n :journal/page-title-format \"MMM do, yyyy\"}\n",
            ),
            (
                "pages/Fruit___Apple.md",
                "alias:: Malus, [[Pomme]]\n\n- Red\n",
            ),
            ("pages/Pomegranate.md", "- Seeds\n"),
            ("pages/Recipes.md", "- Cake\n"),
            ("journals/2026_01_02.md", "- Baked\n"),
        ] {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let index = GardenIndex::load(&root).unwrap();
        (Garden(root), index)
    }

    #[test]
    fn finds_a_page_by_alias_once() {
        let (_garden, index) = garden();
        let found = index.search_pages("pomme", 10);
        assert_eq!(found[0].title, "Fruit/Apple");
        assert_eq!(found[0].alias.as_deref(), Some("Pomme"));
        assert_eq!(found[0].path, PathBuf::from("pages/Fruit___Apple.md"));
        let apples = found
            .iter()
            .filter(|page| page.title == "Fruit/Apple")
            .count();
        assert_eq!(apples, 1);
    }

    #[test]
    fn finds_a_journal_and_lists_all_for_empty_text() {
        let (_garden, index) = garden();
        let found = index.search_pages("jan 2", 10);
        assert!(
            found
                .iter()
                .any(|page| page.title == "Jan 2nd, 2026" && page.journal)
        );
        let all = index.search_pages("", 10);
        let titles: Vec<_> = all.iter().map(|page| page.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Fruit/Apple", "Jan 2nd, 2026", "Pomegranate", "Recipes"]
        );
        assert_eq!(index.search_pages("", 2).len(), 2);
    }
}
