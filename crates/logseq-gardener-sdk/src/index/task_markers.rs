//! A block's next task state, as Logseq's "Toggle TODO" shortcut writes it.
//!
//! [`GardenIndex::next_task_state`] reads the task marker of the block at an offset and
//! plans the edit that writes the next one: `TODO`, `DOING`, `DONE` and then no marker, or
//! `LATER`, `NOW`, `DONE` and then no marker.

use std::fmt;
use std::path::Path;

use super::completion::is_property_line;
use super::{GardenIndex, Replacement, SourceRange, TreeBlock, block_tree};
use crate::garden_settings::TaskWorkflow;

/// The words Logseq reads as a task marker at the start of a block.
pub(super) const MARKERS: [&str; 10] = [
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

/// The edit that moves one block to its next task state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskStep {
    /// The marker the block has, or `None` for a block without one.
    pub from: Option<&'static str>,
    /// The marker the edit writes, or `None` when it removes `DONE`.
    pub to: Option<&'static str>,
    /// The edit to the block's first line.
    pub edit: Replacement,
}

impl TaskStep {
    /// What the edit does, as an editor names it: `Mark as DOING` or `Remove the DONE
    /// marker`.
    pub fn title(&self) -> String {
        match (self.to, self.from) {
            (Some(to), _) => format!("Mark as {to}"),
            (None, Some(from)) => format!("Remove the {from} marker"),
            (None, None) => String::new(),
        }
    }
}

/// Why a position has no next task state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskRefusal {
    /// The index holds no document at the path.
    NoDocument,
    /// The offset is in no block: in the page properties, or in a document without a bullet.
    NoBlock,
    /// The block's first line holds no text to mark: it is empty, a property, or the start
    /// of a code block, a quote, a table or an Org block.
    NoText,
    /// Logseq writes a `CLOCK:` line with this step while the garden tracks time.
    Clock {
        from: &'static str,
        to: &'static str,
    },
}

impl fmt::Display for TaskRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocument => write!(f, "the file is not in the garden"),
            Self::NoBlock => write!(f, "the cursor is in no block"),
            Self::NoText => write!(f, "the block's first line holds no text to mark"),
            Self::Clock { from, to } => write!(
                f,
                "Logseq writes a CLOCK line from {from} to {to} unless logseq/config.edn sets :feature/enable-timetracking? false"
            ),
        }
    }
}

/// The marker after `marker` in Logseq's cycle. A block without a marker, and one with a
/// marker outside the cycle such as `WAITING`, starts the garden's workflow.
fn next(marker: Option<&str>, workflow: TaskWorkflow) -> Option<&'static str> {
    match marker {
        Some("TODO") => Some("DOING"),
        Some("LATER") => Some("NOW"),
        Some("DOING" | "NOW") => Some("DONE"),
        Some("DONE") => None,
        _ => Some(match workflow {
            TaskWorkflow::Now => "LATER",
            TaskWorkflow::Todo => "TODO",
        }),
    }
}

/// The deepest block whose range holds `offset`, also at the range's end.
fn block_at(blocks: &[TreeBlock], offset: usize) -> Option<&TreeBlock> {
    let block = blocks
        .iter()
        .find(|block| block.range.start <= offset && offset <= block.range.end)?;
    block_at(&block.children, offset).or(Some(block))
}

/// The marker a first line's text starts with: one of [`MARKERS`] before white space or
/// the end of the line, as Logseq's parser reads a task.
fn marker_of(text: &str) -> Option<&'static str> {
    MARKERS.iter().copied().find(|marker| {
        text.strip_prefix(marker)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
    })
}

impl GardenIndex {
    /// The edit that moves the block that holds `offset` to its next task state, as
    /// Logseq's `cycle-todo!` does: no marker to `TODO`, `TODO` to `DOING`, `DOING` to
    /// `DONE` and `DONE` to no marker. `LATER` goes to `NOW` and `NOW` to `DONE`. A block
    /// without a marker gets `LATER` unless `logseq/config.edn` sets `:preferred-workflow`
    /// to a name without `now`. The marker goes after a heading block's `#` marks.
    ///
    /// While the garden tracks time, which it does unless `config.edn` sets
    /// `:feature/enable-timetracking? false`, Logseq writes a `CLOCK:` line when a task
    /// starts or ends. Those steps are refused with [`TaskRefusal::Clock`].
    pub fn next_task_state(&self, path: &Path, offset: usize) -> Result<TaskStep, TaskRefusal> {
        let document = self.documents.get(path).ok_or(TaskRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, offset).ok_or(TaskRefusal::NoBlock)?;
        let line_end = source[block.range.start..]
            .find('\n')
            .map_or(source.len(), |n| block.range.start + n);
        let line = source[block.range.start..line_end].trim_end_matches('\r');
        let mut rest = line
            .trim_start()
            .strip_prefix('-')
            .ok_or(TaskRefusal::NoBlock)?
            .trim_start();
        if rest.is_empty()
            || is_property_line(rest)
            || ["```", ">", "|", "#+"]
                .iter()
                .any(|opening| rest.starts_with(opening))
        {
            return Err(TaskRefusal::NoText);
        }
        let marks = rest.len() - rest.trim_start_matches('#').len();
        if (1..=6).contains(&marks) && rest[marks..].starts_with([' ', '\t']) {
            rest = rest[marks..].trim_start();
        }
        let start = block.range.start + line.len() - rest.len();
        let from = marker_of(rest);
        let to = next(from, self.settings.task_workflow);
        if self.settings.timetracking
            && let (Some(from), Some(to)) = (from, to)
            && matches!(
                (from, to),
                ("TODO", "DOING") | ("LATER", "NOW") | ("DOING" | "NOW", "DONE")
            )
        {
            return Err(TaskRefusal::Clock { from, to });
        }
        // The marker and the one white space after it, as Logseq's pattern takes them.
        let after = &rest[from.map_or(0, str::len)..];
        let space = usize::from(from.is_some() && after.starts_with([' ', '\t']));
        let end = start + from.map_or(0, str::len) + space;
        let text = match to {
            Some(to) if from.is_none() || space == 1 => format!("{to} "),
            Some(to) => to.to_owned(),
            None => String::new(),
        };
        Ok(TaskStep {
            from,
            to,
            edit: Replacement {
                range: SourceRange::new(start, end),
                text,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cycle_follows_logseq() {
        let todo = TaskWorkflow::Todo;
        assert_eq!(next(None, todo), Some("TODO"));
        assert_eq!(next(Some("TODO"), todo), Some("DOING"));
        assert_eq!(next(Some("DOING"), todo), Some("DONE"));
        assert_eq!(next(Some("DONE"), todo), None);
        assert_eq!(next(None, TaskWorkflow::Now), Some("LATER"));
        assert_eq!(next(Some("LATER"), todo), Some("NOW"));
        assert_eq!(next(Some("NOW"), todo), Some("DONE"));
        assert_eq!(next(Some("WAITING"), todo), Some("TODO"));
        assert_eq!(next(Some("CANCELED"), TaskWorkflow::Now), Some("LATER"));
    }

    #[test]
    fn a_marker_ends_at_white_space() {
        assert_eq!(marker_of("TODO buy pears"), Some("TODO"));
        assert_eq!(marker_of("TODO"), Some("TODO"));
        assert_eq!(marker_of("WAITING for rain"), Some("WAITING"));
        assert_eq!(marker_of("TODOs for the week"), None);
        assert_eq!(marker_of("todo buy pears"), None);
    }
}
