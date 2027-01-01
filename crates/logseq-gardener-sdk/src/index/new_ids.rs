//! New block ids, and the edit that writes one on a block, as Logseq writes them.
//!
//! Logseq gives a block an id when someone references it: [`new_block_id`] makes one in the
//! form of Logseq's `new-block-id`, and [`id_line_edit`] says where the `id::` line goes, at
//! the end of the property lines after the block's first line, or before the text of a block
//! that opens with a code block, a quote or a table, as Logseq's `insert-property` puts it.
//! [`GardenIndex::block_reference_at`] gives the reference to the block that holds an offset,
//! as Logseq's `copy-block-ref!` does: the id the block writes, or a new one to write.
//!
//! ```
//! use logseq_gardener_sdk::index::id_line_edit;
//!
//! let text = "- Cake\n  type:: recipe\n\t- Step\n";
//! let (at, line) = id_line_edit(text, 0, "Cake", "abc").unwrap();
//! let mut written = text.to_owned();
//! written.insert_str(at, &line);
//! assert_eq!(written, "- Cake\n  type:: recipe\n  id:: abc\n\t- Step\n");
//! ```

use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::completion::{block_text, is_property_line};
use super::task_markers::leveled_blocks_in_range;
use super::{GardenIndex, IndexedDocument, SourceRange, block_tree};

/// A new block id: a lower-case hyphenated UUID whose first eight hex digits are the Unix
/// time in seconds and whose other digits are random, with the version 4 and variant bits
/// set, as datascript's `squuid` makes for Logseq.
pub fn new_block_id() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    new_block_id_at(seconds)
}

pub(super) fn new_block_id_at(seconds: u64) -> String {
    static STATE: OnceLock<RandomState> = OnceLock::new();
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let state = STATE.get_or_init(RandomState::new);
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    let random = |salt: u64| {
        let mut hasher = state.build_hasher();
        hasher.write_u64(count);
        hasher.write_u64(salt);
        hasher.write_u64(seconds);
        hasher.finish()
    };
    let (high, low) = (random(1), random(2));
    let time = seconds as u32;
    let version = (high >> 48) as u16 & 0x0fff | 0x4000;
    let variant = (high >> 32) as u16 & 0x3fff | 0x8000;
    format!(
        "{time:08x}-{:04x}-{version:04x}-{variant:04x}-{:012x}",
        high as u16,
        low & 0xffff_ffff_ffff
    )
}

/// A new id for a block that writes none, and where it goes. A completion candidate carries
/// one; [`id_line_edit`] checks the block again before the edit is applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockIdWrite {
    /// The block's file, relative to the garden root.
    pub path: PathBuf,
    /// The start of the bullet's line.
    pub block_start: usize,
    /// The block's first line without its dash, as the candidate showed it.
    pub first_line: String,
    pub id: String,
    /// Where the id line goes in the text the candidate came from.
    pub insert_at: usize,
    /// The text to insert there: the id line and a line break.
    pub text: String,
}

/// Why an id cannot be written on a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdRefusal {
    /// No bullet starts at the offset.
    NoBullet,
    /// The bullet's first line is not the one offered.
    Changed { now: String },
    /// The block already writes an id.
    HasId,
}

impl fmt::Display for IdRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoBullet => write!(f, "the block is no longer there"),
            Self::Changed { now } => write!(f, "the block's first line is now \"{now}\""),
            Self::HasId => write!(f, "the block already has an id"),
        }
    }
}

/// Where the `id::` line for the bullet at `block_start` goes in `text`, and the text to
/// insert there, after checking that the bullet's first line is `first_line` and that it
/// writes no id.
pub fn id_line_edit(
    text: &str,
    block_start: usize,
    first_line: &str,
    id: &str,
) -> Result<(usize, String), IdRefusal> {
    let rest = text.get(block_start..).ok_or(IdRefusal::NoBullet)?;
    let indent = &rest[..rest.len() - rest.trim_start_matches([' ', '\t']).len()];
    let after = &rest[indent.len()..];
    if !(after.starts_with("- ") || after == "-" || after.starts_with("-\n")) {
        return Err(IdRefusal::NoBullet);
    }
    let now = block_text(text, block_start);
    if now != first_line {
        return Err(IdRefusal::Changed { now });
    }
    if written_id(&now) {
        return Err(IdRefusal::HasId);
    }
    // A block that opens with a code block, a quote, a table or an Org block has no title
    // line in Logseq, which writes a new property before the block's text.
    if ["```", ">", "|", "#+"]
        .iter()
        .any(|opening| now.starts_with(opening))
    {
        let at = block_start + indent.len() + "- ".len();
        return Ok((at, format!("id:: {id}\n{indent}  ")));
    }
    // The first line, then each property line that follows it.
    let mut at = match rest.find('\n') {
        Some(end) => block_start + end + 1,
        None => text.len(),
    };
    let mut ends_without_break = !text[..at].ends_with('\n');
    while at < text.len() {
        let line_end = text[at..].find('\n').map_or(text.len(), |end| at + end + 1);
        let line = text[at..line_end].trim_end_matches(['\n', '\r']);
        let content = line.trim_start();
        if content.starts_with('-') || !is_property_line(content) {
            break;
        }
        if written_id(content) {
            return Err(IdRefusal::HasId);
        }
        ends_without_break = !text[..line_end].ends_with('\n');
        at = line_end;
    }
    let line = format!("{indent}  id:: {id}");
    Ok(if ends_without_break {
        (at, format!("\n{line}"))
    } else {
        (at, format!("{line}\n"))
    })
}

/// A reference to one block: its id, and the edit that writes the id when the block has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockReference {
    /// The id the block writes, in lower case, or a new id.
    pub id: String,
    /// The `id::` line to write, for a block that writes no id.
    pub write: Option<BlockIdWrite>,
}

impl BlockReference {
    /// The reference as a page writes it: `((id))`.
    pub fn reference(&self) -> String {
        format!("(({}))", self.id)
    }

    /// The embed of the block as a page writes it: `{{embed ((id))}}`.
    pub fn embed(&self) -> String {
        format!("{{{{embed (({}))}}}}", self.id)
    }
}

/// Why an offset of a document gives no block reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReferenceRefusal {
    /// The index holds no document at the path, or the offset is before its first bullet.
    NoBlock,
    /// The block writes an id that Logseq gives to another block, which reads it first.
    IdOfAnotherBlock { id: String },
    /// The block writes an `id::` line whose value is not a UUID.
    UnreadableId,
}

impl fmt::Display for ReferenceRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoBlock => write!(f, "the cursor is in no block"),
            Self::IdOfAnotherBlock { id } => write!(
                f,
                "another block also writes the id {id}, and Logseq keeps the id on that block"
            ),
            Self::UnreadableId => write!(f, "the block's id:: line holds no UUID"),
        }
    }
}

impl GardenIndex {
    /// The reference to the block that holds `offset` in the document at `path`: the last
    /// bullet that starts at or before the offset. A block that writes an id gives that id.
    /// A block that writes none gives a new id and the line that writes it, placed by
    /// [`id_line_edit`].
    pub fn block_reference_at(
        &self,
        path: &Path,
        offset: usize,
    ) -> Result<BlockReference, ReferenceRefusal> {
        let document = self.documents.get(path).ok_or(ReferenceRefusal::NoBlock)?;
        let bullet = document
            .bullets
            .partition_point(|bullet| bullet.start <= offset)
            .checked_sub(1)
            .map(|at| &document.bullets[at])
            .ok_or(ReferenceRefusal::NoBlock)?;
        reference_of(self, path, document, bullet.start)
    }

    /// The references to every block that has a line of its own in `range`, in the order
    /// of the document, as Logseq's "Copy block refs" and "Copy block embeds" take the blocks
    /// of a selection. Each block that writes no id gets a new one, as in
    /// [`GardenIndex::block_reference_at`].
    pub fn block_references_in(
        &self,
        path: &Path,
        range: SourceRange,
    ) -> Result<BlockReferences, ReferenceRefusal> {
        let document = self.documents.get(path).ok_or(ReferenceRefusal::NoBlock)?;
        let tree = block_tree(document.source());
        let blocks = leveled_blocks_in_range(document.source(), &tree.blocks, range)
            .into_iter()
            .map(|(block, level)| {
                reference_of(self, path, document, block.range.start)
                    .map(|reference| (reference, level))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if blocks.is_empty() {
            return Err(ReferenceRefusal::NoBlock);
        }
        Ok(BlockReferences { blocks })
    }

    /// The references to the blocks whose bullet lines start at the offsets `starts` of the
    /// document at `path`, in the order given, each with its level, as Logseq's "Copy block
    /// refs" and "Copy block embeds" take the selected blocks. `source` is the text the
    /// caller read the offsets from; when the index holds other text for the document, or an
    /// offset starts no block, the answer is [`ReferenceRefusal::NoBlock`].
    pub fn block_references_at(
        &self,
        path: &Path,
        source: &str,
        starts: &[usize],
    ) -> Result<BlockReferences, ReferenceRefusal> {
        let document = self.documents.get(path).ok_or(ReferenceRefusal::NoBlock)?;
        if document.source() != source || starts.is_empty() {
            return Err(ReferenceRefusal::NoBlock);
        }
        let tree = block_tree(source);
        let blocks = starts
            .iter()
            .map(|&start| {
                let level = level_of(&tree.blocks, start, 1).ok_or(ReferenceRefusal::NoBlock)?;
                reference_of(self, path, document, start).map(|reference| (reference, level))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(BlockReferences { blocks })
    }
}

/// The level of the block whose bullet line starts at `start` among `blocks` at `level`.
fn level_of(blocks: &[super::TreeBlock], start: usize, level: usize) -> Option<usize> {
    blocks.iter().find_map(|block| {
        if block.range.start == start {
            Some(level)
        } else if block.range.start < start && start < block.range.end {
            level_of(&block.children, start, level + 1)
        } else {
            None
        }
    })
}

/// The reference to the block whose bullet's line starts at `block_start`.
fn reference_of(
    index: &GardenIndex,
    path: &Path,
    document: &IndexedDocument,
    block_start: usize,
) -> Result<BlockReference, ReferenceRefusal> {
    if let Some(site) = document
        .block_ids
        .iter()
        .find(|site| site.block_start == block_start)
    {
        let kept_here = index.block(&site.id).is_some_and(|kept| {
            kept.document.path() == path && kept.site.block_start == block_start
        });
        return if kept_here {
            Ok(BlockReference {
                id: site.id.clone(),
                write: None,
            })
        } else {
            Err(ReferenceRefusal::IdOfAnotherBlock {
                id: site.id.clone(),
            })
        };
    }
    let source = document.source();
    let first_line = block_text(source, block_start);
    let id = new_block_id();
    let (insert_at, text) = id_line_edit(source, block_start, &first_line, &id)
        .map_err(|_| ReferenceRefusal::UnreadableId)?;
    Ok(BlockReference {
        id: id.clone(),
        write: Some(BlockIdWrite {
            path: path.to_path_buf(),
            block_start,
            first_line,
            id,
            insert_at,
            text,
        }),
    })
}

/// The references to the blocks of a selection, each with its level: `1` for a top-level
/// block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockReferences {
    pub blocks: Vec<(BlockReference, usize)>,
}

impl BlockReferences {
    /// The references as Logseq's "Copy block refs" copies them from a Markdown page: one
    /// `- ((id))` line for each block, indented with a tab for each level below the first,
    /// and a blank line between them
    /// ([`copy-block-refs` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1016-L1051)).
    ///
    /// Logseq counts the levels as it does: the blocks before the first top-level block of
    /// the selection are counted from the first block's level, which drops to the level of
    /// any shallower block among them; from the first top-level block on, and in a selection
    /// with no top-level block, each block keeps its own level.
    pub fn references(&self) -> String {
        let first_top = self.blocks.iter().position(|(_, level)| *level == 1);
        let mut root = self.blocks.first().map_or(1, |(_, level)| *level);
        self.blocks
            .iter()
            .enumerate()
            .map(|(index, (reference, level))| {
                let level = match first_top {
                    Some(top) if index < top => {
                        if *level < root {
                            root = *level;
                            1
                        } else {
                            level - root + 1
                        }
                    }
                    _ => *level,
                };
                format!("{}- {}", "\t".repeat(level - 1), reference.reference())
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// The embeds as Logseq's "Copy block embeds" copies them: one `{{embed ((id))}}` line
    /// for each block, with a blank line between them
    /// ([`copy-block-embeds` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1053-L1064)).
    pub fn embeds(&self) -> String {
        self.blocks
            .iter()
            .map(|(reference, _)| reference.embed())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// The `id::` lines to write, for the blocks that write no id.
    pub fn writes(&self) -> impl Iterator<Item = &BlockIdWrite> {
        self.blocks
            .iter()
            .filter_map(|(reference, _)| reference.write.as_ref())
    }
}

/// Whether a property line writes the block's id.
fn written_id(line: &str) -> bool {
    is_property_line(line)
        && line.split_once("::").is_some_and(|(key, _)| {
            matches!(
                key.trim().to_ascii_lowercase().as_str(),
                "id" | "custom-id" | "custom_id"
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// References with the given levels and ids `a`, `b` and so on.
    fn leveled(levels: &[usize]) -> BlockReferences {
        BlockReferences {
            blocks: levels
                .iter()
                .enumerate()
                .map(|(at, level)| {
                    let id = char::from(b'a' + at as u8).to_string();
                    (BlockReference { id, write: None }, *level)
                })
                .collect(),
        }
    }

    #[test]
    fn a_block_start_gives_its_level() {
        let text = "- a\n\t- b\n\t\t- c\n- d\n";
        let tree = block_tree(text);
        let at = |name: &str| text.find(&format!("- {name}")).unwrap();
        let start_of_line = |name: &str| text[..at(name)].rfind('\n').map_or(0, |n| n + 1);
        assert_eq!(level_of(&tree.blocks, start_of_line("a"), 1), Some(1));
        assert_eq!(level_of(&tree.blocks, start_of_line("c"), 1), Some(3));
        assert_eq!(level_of(&tree.blocks, start_of_line("d"), 1), Some(1));
        assert_eq!(level_of(&tree.blocks, at("b"), 1), None);
    }

    #[test]
    fn selected_references_follow_logseq() {
        assert_eq!(
            leveled(&[1, 2, 1]).references(),
            "- ((a))\n\n\t- ((b))\n\n- ((c))"
        );
        // Before the first top-level block, levels count from the first block.
        assert_eq!(
            leveled(&[3, 4, 2, 1]).references(),
            "- ((a))\n\n\t- ((b))\n\n- ((c))\n\n- ((d))"
        );
        // With no top-level block, each block keeps its level, as Logseq copies it.
        assert_eq!(leveled(&[2, 2]).references(), "\t- ((a))\n\n\t- ((b))");
        assert_eq!(
            leveled(&[1, 2]).embeds(),
            "{{embed ((a))}}\n\n{{embed ((b))}}"
        );
    }

    fn written(text: &str, block_start: usize, first: &str) -> String {
        let (at, line) = id_line_edit(text, block_start, first, "ID").unwrap();
        let mut text = text.to_owned();
        text.insert_str(at, &line);
        text
    }

    #[test]
    fn a_new_id_starts_with_the_time_and_has_the_uuid_form() {
        let id = new_block_id_at(1_764_673_200);
        assert!(id.starts_with("692ec6b0-"), "{id}");
        let parts: Vec<_> = id.split('-').map(str::len).collect();
        assert_eq!(parts, [8, 4, 4, 4, 12]);
        assert!(
            id.chars()
                .all(|c| c == '-' || c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
        assert_eq!(&id[14..15], "4");
        assert!(matches!(&id[19..20], "8" | "9" | "a" | "b"), "{id}");
        assert_ne!(new_block_id(), new_block_id());
    }

    #[test]
    fn the_id_follows_the_block_properties() {
        assert_eq!(
            written(
                "- Cake\n  type:: recipe\n  serves:: 8\n\t- Step\n",
                0,
                "Cake"
            ),
            "- Cake\n  type:: recipe\n  serves:: 8\n  id:: ID\n\t- Step\n"
        );
    }

    #[test]
    fn a_nested_block_gets_its_indentation_and_two_spaces() {
        let text = "- Top\n\t\t- Store apart\n\t\t  more text\n";
        let start = text.find("\t\t- Store").unwrap();
        assert_eq!(
            written(text, start, "Store apart"),
            "- Top\n\t\t- Store apart\n\t\t  id:: ID\n\t\t  more text\n"
        );
    }

    #[test]
    fn the_id_goes_before_a_block_that_opens_without_a_title_line() {
        assert_eq!(
            written("- ```rust\n  let x = 1;\n  ```\n", 0, "```rust"),
            "- id:: ID\n  ```rust\n  let x = 1;\n  ```\n"
        );
        let text = "- Top\n\t- > A quote\n\t  second line\n";
        let start = text.find("\t- >").unwrap();
        assert_eq!(
            written(text, start, "> A quote"),
            "- Top\n\t- id:: ID\n\t  > A quote\n\t  second line\n"
        );
        assert_eq!(
            written("- | a | b |\n  | 1 | 2 |", 0, "| a | b |"),
            "- id:: ID\n  | a | b |\n  | 1 | 2 |"
        );
    }

    #[test]
    fn the_last_line_without_a_line_break() {
        assert_eq!(written("- Only", 0, "Only"), "- Only\n  id:: ID");
        assert_eq!(
            written("- Only\n  a:: b", 0, "Only"),
            "- Only\n  a:: b\n  id:: ID"
        );
    }

    #[test]
    fn refuses_a_changed_block_one_with_an_id_and_no_bullet() {
        let text = "- Cake\n  id:: x\n- Pie\n";
        assert_eq!(id_line_edit(text, 0, "Cake", "ID"), Err(IdRefusal::HasId));
        assert_eq!(
            id_line_edit("- id:: x\n  ```\n  code\n  ```\n", 0, "id:: x", "ID"),
            Err(IdRefusal::HasId)
        );
        assert_eq!(
            id_line_edit(text, 0, "Tart", "ID"),
            Err(IdRefusal::Changed {
                now: "Cake".to_owned()
            })
        );
        assert_eq!(
            id_line_edit(text, 2, "Cake", "ID"),
            Err(IdRefusal::NoBullet)
        );
        assert_eq!(
            id_line_edit(text, 999, "Cake", "ID"),
            Err(IdRefusal::NoBullet)
        );
    }
}
