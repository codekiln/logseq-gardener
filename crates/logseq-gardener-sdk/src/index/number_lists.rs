//! A numbered list turned on or off for a block or for every block of a selection, as
//! Logseq's `t n` does.
//!
//! Logseq 0.10.15 binds `t n` to `:editor/toggle-own-number-list` with the selected blocks
//! ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L358-L359)).
//! When any of them has `logseq.order-list-type:: number`, it removes the property from every
//! one; otherwise it writes `number` on every one
//! ([`toggle-blocks-as-own-order-list!` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L96-L104),
//! [`:editor/toggle-own-number-list` in `events.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L950-L960)).
//! The property goes after the block's other properties, as `/Number list` writes it.

use std::fmt;
use std::path::Path;

use super::slash_commands::{BlockProperty, order_list_type};
use super::task_markers::blocks_in_range;
use super::{GardenIndex, Replacement, SourceRange, TreeBlock, block_tree};

/// The edits that turn a numbered list on or off for the blocks of a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberListSteps {
    /// Whether the edits write `number`, or remove the property.
    pub numbered: bool,
    /// How many blocks change.
    pub blocks: usize,
    /// The edits, in the order of the document.
    pub edits: Vec<Replacement>,
}

impl NumberListSteps {
    /// What the edits do, as an editor names them: `Number list` for one block, or
    /// `Remove number list from 3 blocks`.
    pub fn title(&self) -> String {
        match (self.numbered, self.blocks) {
            (true, 1) => "Number list".to_owned(),
            (true, blocks) => format!("Number list on {blocks} blocks"),
            (false, 1) => "Remove number list".to_owned(),
            (false, blocks) => format!("Remove number list from {blocks} blocks"),
        }
    }
}

/// Why a range gets no change to its numbered list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberListRefusal {
    /// The index holds no document at the path.
    NoDocument,
    /// The range has a line in no block, such as a page property.
    NoBlock,
}

impl fmt::Display for NumberListRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocument => write!(f, "the file is not in the garden"),
            Self::NoBlock => write!(f, "the cursor or selection is in no block"),
        }
    }
}

impl GardenIndex {
    /// The edits that turn a numbered list on or off for every block that has a line of its
    /// own in `range`, as Logseq's `t n` does for the selected blocks. An empty range at an
    /// offset takes the block of that line.
    pub fn toggle_number_list(
        &self,
        path: &Path,
        range: SourceRange,
    ) -> Result<NumberListSteps, NumberListRefusal> {
        let document = self
            .documents
            .get(path)
            .ok_or(NumberListRefusal::NoDocument)?;
        toggle(document.source(), range)
    }
}

/// The edits that turn a numbered list on or off for the blocks whose bullet lines start at
/// the offsets `starts` of `source`, by the rule of [`GardenIndex::toggle_number_list`], as
/// Logseq's block menu toggles the selected blocks. An offset that starts no block is
/// refused with [`NumberListRefusal::NoBlock`].
pub fn toggle_number_list_at(
    source: &str,
    starts: &[usize],
) -> Result<NumberListSteps, NumberListRefusal> {
    let tree = block_tree(source);
    let mut found = Vec::new();
    for &start in starts {
        let block = tree_block_at(&tree.blocks, start).ok_or(NumberListRefusal::NoBlock)?;
        if !found
            .iter()
            .any(|other: &&TreeBlock| other.range.start == start)
        {
            found.push(block);
        }
    }
    found.sort_by_key(|block| block.range.start);
    toggle_blocks(source, &found)
}

/// The block whose bullet line starts at `start`.
fn tree_block_at(blocks: &[TreeBlock], start: usize) -> Option<&TreeBlock> {
    blocks.iter().find_map(|block| {
        if block.range.start == start {
            Some(block)
        } else if block.range.start < start && start < block.range.end {
            tree_block_at(&block.children, start)
        } else {
            None
        }
    })
}

/// [`GardenIndex::toggle_number_list`] on `source`.
fn toggle(source: &str, range: SourceRange) -> Result<NumberListSteps, NumberListRefusal> {
    let tree = block_tree(source);
    toggle_blocks(source, &blocks_in_range(source, &tree.blocks, range))
}

/// The edits for `blocks` of `source`, in the order of the document.
fn toggle_blocks(
    source: &str,
    blocks: &[&TreeBlock],
) -> Result<NumberListSteps, NumberListRefusal> {
    let blocks: Vec<BlockProperty> = blocks
        .iter()
        .map(|block| order_list_type(source, block.range.start, own_end(source, block)))
        .collect();
    if blocks.is_empty() {
        return Err(NumberListRefusal::NoBlock);
    }
    // As Logseq does: one numbered block removes the property from every block.
    let numbered = !blocks.iter().any(BlockProperty::is_number);
    let edits: Vec<Replacement> = blocks
        .iter()
        .filter_map(|block| {
            if numbered {
                block.numbered()
            } else {
                block.removed()
            }
        })
        .collect();
    Ok(NumberListSteps {
        numbered,
        blocks: edits.len(),
        edits,
    })
}

/// Where `block`'s own lines end: at its first nested block, or at its end.
fn own_end(source: &str, block: &TreeBlock) -> usize {
    block
        .children
        .first()
        .map_or(block.range.end, |child| child.range.start)
        .min(source.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` after toggling the blocks from `from` to the end of `to`.
    fn toggled(text: &str, from: &str, to: &str) -> String {
        let start = text.find(from).unwrap();
        let end = text.find(to).unwrap() + to.len();
        let steps = toggle(text, SourceRange::new(start, end)).unwrap();
        let mut text = text.to_owned();
        for edit in steps.edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        text
    }

    /// `text` after toggling the blocks whose lines start with the given names.
    fn toggled_at(text: &str, names: &[&str]) -> Result<String, NumberListRefusal> {
        let starts: Vec<usize> = names
            .iter()
            .map(|name| {
                let at = text.find(&format!("- {name}\n")).unwrap();
                text[..at].rfind('\n').map_or(0, |n| n + 1)
            })
            .collect();
        let steps = toggle_number_list_at(text, &starts)?;
        let mut text = text.to_owned();
        for edit in steps.edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        Ok(text)
    }

    #[test]
    fn listed_blocks_toggle_as_a_range_does() {
        assert_eq!(
            toggled_at("- one\n\t- two\n- three\n", &["three", "one"]).unwrap(),
            "- one\n  logseq.order-list-type:: number\n\t- two\n- three\n  logseq.order-list-type:: number\n"
        );
        assert_eq!(
            toggled_at(
                "- one\n  logseq.order-list-type:: number\n- two\n",
                &["one", "two"]
            )
            .unwrap(),
            "- one\n- two\n"
        );
        assert_eq!(
            toggle_number_list_at("- one\n", &[1]),
            Err(NumberListRefusal::NoBlock)
        );
    }

    #[test]
    fn a_cursor_numbers_its_block_and_numbers_it_no_more() {
        assert_eq!(
            toggled("- one\n- two\n", "one", "one"),
            "- one\n  logseq.order-list-type:: number\n- two\n"
        );
        assert_eq!(
            toggled(
                "- one\n  logseq.order-list-type:: number\n- two\n",
                "one",
                "one"
            ),
            "- one\n- two\n"
        );
    }

    #[test]
    fn a_cursor_on_a_property_line_takes_its_block() {
        assert_eq!(
            toggled("- one\n  id:: 1\n- two\n", "id", "id"),
            "- one\n  id:: 1\n  logseq.order-list-type:: number\n- two\n"
        );
    }

    #[test]
    fn a_selection_numbers_every_block() {
        assert_eq!(
            toggled("- one\n\t- two\n\t  kind:: x\n- three\n", "one", "three"),
            "- one\n  logseq.order-list-type:: number\n\t- two\n\t  kind:: x\n\t  logseq.order-list-type:: number\n- three\n  logseq.order-list-type:: number\n"
        );
    }

    #[test]
    fn one_numbered_block_removes_the_numbers_from_every_block() {
        assert_eq!(
            toggled(
                "- one\n- two\n  logseq.order-list-type:: number\n- three\n  logseq.order-list-type:: bullet\n",
                "one",
                "three"
            ),
            "- one\n- two\n- three\n"
        );
    }

    #[test]
    fn another_value_becomes_number() {
        assert_eq!(
            toggled(
                "- one\n  logseq.order-list-type:: bullet\n- two\n",
                "one",
                "two"
            ),
            "- one\n  logseq.order-list-type:: number\n- two\n  logseq.order-list-type:: number\n"
        );
    }

    #[test]
    fn a_file_with_crlf_keeps_its_line_breaks() {
        let numbered = "- one\r\n  id:: 1\r\n  logseq.order-list-type:: number\r\n- two\r\n";
        assert_eq!(
            toggled("- one\r\n  id:: 1\r\n- two\r\n", "one", "one"),
            numbered
        );
        assert_eq!(
            toggled(numbered, "one", "one"),
            "- one\r\n  id:: 1\r\n- two\r\n"
        );
    }

    #[test]
    fn page_properties_are_in_no_block() {
        let text = "title:: Fruit\n- one\n";
        assert_eq!(
            toggle(text, SourceRange::new(0, 0)),
            Err(NumberListRefusal::NoBlock)
        );
    }

    #[test]
    fn titles_count_the_blocks() {
        let steps = |numbered, blocks| NumberListSteps {
            numbered,
            blocks,
            edits: Vec::new(),
        };
        assert_eq!(steps(true, 1).title(), "Number list");
        assert_eq!(steps(true, 3).title(), "Number list on 3 blocks");
        assert_eq!(steps(false, 2).title(), "Remove number list from 2 blocks");
    }
}
