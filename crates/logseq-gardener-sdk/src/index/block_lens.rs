//! How many blocks reference a block, which a code lens on the block's first line counts, as
//! Logseq 0.10.15 shows the number at the block's right
//! ([`block-refs-count`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2378-L2393)).
//! Logseq counts `:block/_refs`, the blocks that reference the block, so a block that writes
//! the reference twice counts once.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::{GardenIndex, IndexedDocument};
use crate::ast::Block;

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

/// Where each bullet of a document starts, in source order.
fn bullet_starts(document: &IndexedDocument) -> Vec<usize> {
    let mut starts: Vec<usize> = document
        .document
        .parsed
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Bullet {
                span: Some(span), ..
            } => Some(span.0),
            _ => None,
        })
        .collect();
    starts.sort_unstable();
    starts
}

impl GardenIndex {
    /// How many blocks hold a block reference or block embed of `id`. The page properties
    /// before a page's first bullet count as one block.
    pub fn referencing_blocks(&self, id: &str) -> usize {
        self.count_referencing_blocks(id, &mut HashMap::new())
    }

    /// [`Self::referencing_blocks`], reading the bullets of each document once for all the
    /// ids counted with the same `starts`.
    fn count_referencing_blocks<'a>(
        &'a self,
        id: &str,
        starts: &mut HashMap<&'a Path, Vec<usize>>,
    ) -> usize {
        let mut blocks: BTreeSet<(PathBuf, Option<usize>)> = BTreeSet::new();
        for (document, occurrence) in self.occurrences_of_block(id) {
            let path = document.path();
            let bullets = starts
                .entry(path)
                .or_insert_with(|| bullet_starts(document));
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
        let mut starts = HashMap::new();
        let mut lenses: Vec<BlockLens> = document
            .block_ids
            .iter()
            .filter(|site| {
                self.block(&site.id).is_some_and(|owner| {
                    owner.document.path() == path && owner.site.block_start == site.block_start
                })
            })
            .filter_map(|site| {
                let blocks = self.count_referencing_blocks(&site.id, &mut starts);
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
