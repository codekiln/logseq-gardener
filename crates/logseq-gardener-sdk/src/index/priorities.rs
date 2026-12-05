//! A block's priority, as Logseq's `/A`, `/B` and `/C` commands write it.
//!
//! [`GardenIndex::set_priority`] plans the edit that writes `[#A]`, `[#B]` or `[#C]` into
//! the first line of the block at an offset, after the task marker, in place of the priority
//! the block has. [`GardenIndex::set_priorities`] plans one such edit for every block of a
//! range.

use std::fmt;
use std::path::Path;

use super::task_markers::{TaskRefusal, block_at, blocks_in_range, marker_of, title_at};
use super::{GardenIndex, Replacement, SourceRange, TreeBlock, block_tree};

/// The priorities Logseq reads in a block's first line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    A,
    B,
    C,
}

impl Priority {
    /// The priority a letter names: `A`, `B` or `C`.
    pub fn from_letter(letter: &str) -> Option<Self> {
        match letter {
            "A" => Some(Self::A),
            "B" => Some(Self::B),
            "C" => Some(Self::C),
            _ => None,
        }
    }

    /// The priority's letter.
    pub fn letter(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
        }
    }

    /// The priority as a block writes it: `[#A]`.
    fn written(self) -> String {
        format!("[#{}]", self.letter())
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.letter())
    }
}

/// The edit that sets one block's priority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorityStep {
    /// The priority the block has, or `None` for a block without one.
    pub from: Option<Priority>,
    /// The priority the edit writes.
    pub to: Priority,
    /// The edit to the block's first line.
    pub edit: Replacement,
}

impl PriorityStep {
    /// What the edit does, as an editor names it: `Set priority A`.
    pub fn title(&self) -> String {
        format!("Set priority {}", self.to)
    }
}

/// The edits that set the priority of the blocks of a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrioritySteps {
    /// The priority the edits write.
    pub to: Priority,
    /// One step for each block that changes, in the order of the document.
    pub steps: Vec<PriorityStep>,
}

impl PrioritySteps {
    /// What the edits do, as an editor names them: `Set priority A` for one block, or `Set
    /// priority A on 3 blocks`.
    pub fn title(&self) -> String {
        match self.steps.len() {
            1 => format!("Set priority {}", self.to),
            blocks => format!("Set priority {} on {blocks} blocks", self.to),
        }
    }
}

/// Why a position or a range gets no new priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriorityRefusal {
    /// The index holds no document at the path.
    NoDocument,
    /// The offset is in no block: in the page properties, or in a document without a bullet.
    NoBlock,
    /// The block's first line holds no text to mark: it is empty, a property, or the start
    /// of a code block, a quote, a table or an Org block.
    NoText,
    /// The block has the priority already.
    Set(Priority),
    /// No block of the range changes.
    NoBlockToChange(Priority),
}

impl fmt::Display for PriorityRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocument => write!(f, "the file is not in the garden"),
            Self::NoBlock => write!(f, "the cursor is in no block"),
            Self::NoText => write!(f, "the block's first line holds no text to mark"),
            Self::Set(priority) => write!(f, "the block has priority {priority} already"),
            Self::NoBlockToChange(priority) => write!(
                f,
                "every block in the range with text to mark has priority {priority} already"
            ),
        }
    }
}

/// The priority at the start of `text`: `[#A]`, `[#B]` or `[#C]`.
pub(super) fn priority_of(text: &str) -> Option<Priority> {
    let letter = text.strip_prefix("[#")?.get(..2)?.strip_suffix(']')?;
    Priority::from_letter(letter)
}

impl GardenIndex {
    /// The edit that sets the priority of the block that holds `offset`, as Logseq's `/A`,
    /// `/B` and `/C` commands do. The priority goes after a heading block's `#` marks and
    /// after a task marker and the white space after it. A priority there is replaced, with
    /// one white space after it; otherwise the priority and a space are inserted.
    pub fn set_priority(
        &self,
        path: &Path,
        offset: usize,
        priority: Priority,
    ) -> Result<PriorityStep, PriorityRefusal> {
        let document = self
            .documents
            .get(path)
            .ok_or(PriorityRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, offset).ok_or(PriorityRefusal::NoBlock)?;
        priority_step(source, block, priority)
    }

    /// The edits that set the priority of every block that has a line of its own in
    /// `range`. A block that has the priority already, or whose first line holds no text to
    /// mark, stays as it is. A range in which no block changes is refused.
    pub fn set_priorities(
        &self,
        path: &Path,
        range: SourceRange,
        priority: Priority,
    ) -> Result<PrioritySteps, PriorityRefusal> {
        let document = self
            .documents
            .get(path)
            .ok_or(PriorityRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let mut set = false;
        let mut steps = Vec::new();
        for block in blocks_in_range(source, &tree.blocks, range) {
            match priority_step(source, block, priority) {
                Ok(step) => steps.push(step),
                Err(PriorityRefusal::Set(_)) => set = true,
                Err(_) => {}
            }
        }
        match (steps.is_empty(), set) {
            (false, _) => Ok(PrioritySteps {
                to: priority,
                steps,
            }),
            (true, true) => Err(PriorityRefusal::NoBlockToChange(priority)),
            (true, false) => Err(PriorityRefusal::NoText),
        }
    }
}

/// The edit that sets the priority of `block` of `source`.
fn priority_step(
    source: &str,
    block: &TreeBlock,
    priority: Priority,
) -> Result<PriorityStep, PriorityRefusal> {
    priority_step_at(source, block.range.start, priority)
}

/// [`priority_step`] for the block whose bullet's line starts at `line_start`.
pub(super) fn priority_step_at(
    source: &str,
    line_start: usize,
    priority: Priority,
) -> Result<PriorityStep, PriorityRefusal> {
    let (mut start, mut rest) = title_at(source, line_start).map_err(|refusal| match refusal {
        TaskRefusal::NoBlock => PriorityRefusal::NoBlock,
        _ => PriorityRefusal::NoText,
    })?;
    if let Some(marker) = marker_of(rest) {
        let after = &rest[marker.len()..];
        if after.is_empty() {
            let at = start + rest.len();
            return Ok(PriorityStep {
                from: None,
                to: priority,
                edit: Replacement {
                    range: SourceRange::new(at, at),
                    text: format!(" {}", priority.written()),
                },
            });
        }
        let text = after.trim_start_matches([' ', '\t']);
        start += rest.len() - text.len();
        rest = text;
    }
    let from = priority_of(rest);
    if from == Some(priority) {
        return Err(PriorityRefusal::Set(priority));
    }
    let (end, text) = match from {
        Some(_) => {
            let after = &rest[4..];
            if after.is_empty() {
                (start + 4, priority.written())
            } else {
                let space = usize::from(after.starts_with([' ', '\t']));
                (start + 4 + space, format!("{} ", priority.written()))
            }
        }
        None => (start, format!("{} ", priority.written())),
    };
    Ok(PriorityStep {
        from,
        to: priority,
        edit: Replacement {
            range: SourceRange::new(start, end),
            text,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first line of `text` after the plan for `priority` at its first block.
    fn set(text: &str, priority: Priority) -> Result<String, PriorityRefusal> {
        let tree = block_tree(text);
        let step = priority_step(text, &tree.blocks[0], priority)?;
        let mut text = text.to_owned();
        text.replace_range(step.edit.range.start..step.edit.range.end, &step.edit.text);
        Ok(text.lines().next().unwrap().to_owned())
    }

    #[test]
    fn the_priority_goes_after_the_marker() {
        assert_eq!(set("- Pear tart", Priority::A).unwrap(), "- [#A] Pear tart");
        assert_eq!(
            set("- ## TODO Pear tart", Priority::A).unwrap(),
            "- ## TODO [#A] Pear tart"
        );
        assert_eq!(
            set("- LATER  Pear tart", Priority::B).unwrap(),
            "- LATER  [#B] Pear tart"
        );
        assert_eq!(set("- TODO", Priority::C).unwrap(), "- TODO [#C]");
        assert_eq!(
            set("- TODOs for the week", Priority::A).unwrap(),
            "- [#A] TODOs for the week"
        );
    }

    #[test]
    fn a_priority_is_replaced() {
        assert_eq!(
            set("- [#A] Pear tart", Priority::C).unwrap(),
            "- [#C] Pear tart"
        );
        assert_eq!(
            set("- DOING [#B]  Pear tart", Priority::A).unwrap(),
            "- DOING [#A]  Pear tart"
        );
        assert_eq!(set("- TODO [#A]", Priority::B).unwrap(), "- TODO [#B]");
        assert_eq!(
            set("- [#B]Pear tart", Priority::A).unwrap(),
            "- [#A] Pear tart"
        );
        assert_eq!(
            set("- [#D] Pear tart", Priority::A).unwrap(),
            "- [#A] [#D] Pear tart"
        );
        assert_eq!(
            set("- TODO [#B] tart", Priority::B),
            Err(PriorityRefusal::Set(Priority::B))
        );
    }

    #[test]
    fn a_block_without_text_is_refused() {
        for text in [
            "-",
            "- type:: recipe",
            "- ```rust",
            "- > A quote",
            "- | a |",
        ] {
            assert_eq!(
                set(text, Priority::A),
                Err(PriorityRefusal::NoText),
                "{text}"
            );
        }
    }
}
