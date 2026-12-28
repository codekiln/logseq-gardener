//! How many blocks reference a block, which a code lens on the block's first line counts, as
//! Logseq 0.10.15 shows the number at the block's right
//! ([`block-refs-count`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2378-L2393)).
//! Logseq counts `:block/_refs`, the blocks that reference the block, so a block that writes
//! the reference twice counts once.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::GardenIndex;
use crate::outline::Outline;

/// A block that other blocks reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockLens {
    /// The block's id in lower case.
    pub id: String,
    /// Where the block starts: the start of its bullet's line.
    pub block_start: usize,
    /// How many blocks reference the block.
    pub blocks: usize,
}

impl GardenIndex {
    /// How many blocks hold a block reference or block embed of `id`. The page properties
    /// before a page's first bullet count as one block.
    pub fn referencing_blocks(&self, id: &str) -> usize {
        let mut blocks: BTreeSet<(PathBuf, Option<usize>)> = BTreeSet::new();
        let mut starts: Option<(PathBuf, Vec<usize>)> = None;
        for (document, occurrence) in self.occurrences_of_block(id) {
            let path = document.path();
            if starts.as_ref().is_none_or(|(known, _)| known != path) {
                let mut found: Vec<usize> = Outline::from_blocks(&document.document.parsed.blocks)
                    .blocks
                    .iter()
                    .filter_map(|block| block.start)
                    .collect();
                found.sort_unstable();
                starts = Some((path.to_path_buf(), found));
            }
            let Some((_, bullets)) = starts.as_ref() else {
                continue;
            };
            let before = bullets.partition_point(|start| *start <= occurrence.range.start);
            let block = before.checked_sub(1).map(|index| bullets[index]);
            blocks.insert((path.to_path_buf(), block));
        }
        blocks.len()
    }

    /// The blocks of the document at `path` that give a block its id and that at least one
    /// block references, in source order. A block whose id an earlier block already gives
    /// gets none, since the id names that earlier block.
    pub fn block_lenses(&self, path: &Path) -> Vec<BlockLens> {
        let Some(document) = self.document(path) else {
            return Vec::new();
        };
        let mut lenses: Vec<BlockLens> = document
            .block_ids
            .iter()
            .filter(|site| {
                self.block(&site.id).is_some_and(|owner| {
                    owner.document.path() == path && owner.site.block_start == site.block_start
                })
            })
            .filter_map(|site| {
                let blocks = self.referencing_blocks(&site.id);
                (blocks > 0).then(|| BlockLens {
                    id: site.id.clone(),
                    block_start: site.block_start,
                    blocks,
                })
            })
            .collect();
        lenses.sort_by_key(|lens| lens.block_start);
        lenses.dedup_by_key(|lens| lens.block_start);
        lenses
    }
}
