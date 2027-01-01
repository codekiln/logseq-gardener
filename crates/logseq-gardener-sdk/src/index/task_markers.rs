//! A block's next task state, as Logseq's "Toggle TODO" shortcut writes it.
//!
//! [`GardenIndex::next_task_state`] reads the task marker of the block at an offset and
//! plans the edit that writes the next one: `TODO`, `DOING`, `DONE` and then no marker, or
//! `LATER`, `NOW`, `DONE` and then no marker. [`GardenIndex::next_task_states`] plans one
//! such edit for every block of a range, as Logseq does for a selection of blocks. While the
//! garden tracks time, a task that starts or ends also gets its `CLOCK:` line.
//! [`GardenIndex::toggle_task_done`] and [`GardenIndex::switch_task`] plan what a click on
//! Logseq's checkbox and on its marker switch write.

use std::fmt;
use std::path::Path;

use super::completion::is_property_line;
use super::logbook::{ClockTime, logbook_edit, marker_clock};
use super::repeating_tasks::repeat_step;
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
    /// The edit to the block's first line, then the edit to its logbook when the step
    /// writes a `CLOCK:` line, in the order of the document. A repeating task's step also
    /// moves its dates.
    pub edits: Vec<Replacement>,
    /// For a checkbox click on a task whose date repeats, the date and weekday the first
    /// repeating date moves to, such as `2026-12-29 Tue`. The task stays open, so `to` is
    /// the marker it keeps.
    pub repeat: Option<String>,
}

impl TaskStep {
    /// The marker a checkbox click means to write: `DONE` for a repeating task, which keeps
    /// its marker, and otherwise the marker the step writes.
    fn checkbox_marker(&self) -> Option<&'static str> {
        if self.repeat.is_some() {
            Some("DONE")
        } else {
            self.to
        }
    }

    /// What the edit does, as an editor names it: `Mark as DOING`, `Remove the DONE
    /// marker`, or `Mark as DONE and repeat on 2026-12-29 Tue`.
    pub fn title(&self) -> String {
        if let Some(next) = &self.repeat {
            return format!("Mark as DONE and repeat on {next}");
        }
        match (self.to, self.from) {
            (Some(to), _) => format!("Mark as {to}"),
            (None, Some(from)) => format!("Remove the {from} marker"),
            (None, None) => String::new(),
        }
    }
}

/// The edits that move the blocks of a range to their next task states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSteps {
    /// One step for each block that changes, in the order of the document.
    pub steps: Vec<TaskStep>,
}

impl TaskSteps {
    /// What the edits do, as an editor names them: the title of the one step, or `Move 3
    /// blocks to their next task state`.
    pub fn title(&self) -> String {
        match self.steps.as_slice() {
            [step] => step.title(),
            steps => format!("Move {} blocks to their next task state", steps.len()),
        }
    }

    /// What the edits of a checkbox click do, as an editor names them: the title of the
    /// one step, or `Mark 3 blocks as DONE`.
    pub fn checkbox_title(&self) -> String {
        match self.steps.as_slice() {
            [step] => step.title(),
            steps => format!(
                "Mark {} blocks as {}",
                steps.len(),
                steps
                    .first()
                    .and_then(TaskStep::checkbox_marker)
                    .unwrap_or_default()
            ),
        }
    }
}

/// The markers Logseq draws an empty checkbox for, as `block-checkbox` lists them.
const OPEN_TASKS: [&str; 7] = [
    "TODO",
    "LATER",
    "DOING",
    "NOW",
    "IN-PROGRESS",
    "WAIT",
    "WAITING",
];

/// The marker a click on the block's checkbox writes: `DONE` for an open task, and the
/// garden's first marker for a `DONE` one. A block without a checkbox gets `None`.
fn checked(marker: Option<&str>, workflow: TaskWorkflow) -> Option<&'static str> {
    match marker {
        Some("DONE") => Some(match workflow {
            TaskWorkflow::Now => "LATER",
            TaskWorkflow::Todo => "TODO",
        }),
        Some(marker) if OPEN_TASKS.contains(&marker) => Some("DONE"),
        _ => None,
    }
}

/// The marker a click on the block's marker switch writes, as Logseq's `marker-switch`
/// pairs them: `TODO` and `DOING`, `LATER` and `NOW`. Any other block has no switch and
/// gets `None`.
fn switched(marker: Option<&str>) -> Option<&'static str> {
    match marker {
        Some("TODO") => Some("DOING"),
        Some("DOING") => Some("TODO"),
        Some("LATER") => Some("NOW"),
        Some("NOW") => Some("LATER"),
        _ => None,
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
    /// No block of the range holds text to mark.
    NoBlockWithText,
    /// The block is no task that Logseq draws a checkbox for: it has no marker, or it is
    /// `CANCELED`.
    NoCheckbox,
    /// No block of the range is a task that Logseq draws a checkbox for.
    NoBlockWithCheckbox,
    /// The block is no task that Logseq draws a marker switch for: its marker is not
    /// `TODO`, `DOING`, `LATER` or `NOW`.
    NoSwitch,
    /// No block of the range is a task that Logseq draws a marker switch for.
    NoBlockWithSwitch,
}

impl fmt::Display for TaskRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocument => write!(f, "the file is not in the garden"),
            Self::NoBlock => write!(f, "the cursor is in no block"),
            Self::NoText => write!(f, "the block's first line holds no text to mark"),
            Self::NoBlockWithText => write!(f, "no block in the range holds text to mark"),
            Self::NoCheckbox => write!(
                f,
                "the block is no task with a checkbox: it has no marker, or it is CANCELED"
            ),
            Self::NoBlockWithCheckbox => {
                write!(f, "no block in the range is a task with a checkbox")
            }
            Self::NoSwitch => write!(
                f,
                "the block is no TODO, DOING, LATER or NOW task, the markers Logseq's switch swaps"
            ),
            Self::NoBlockWithSwitch => write!(
                f,
                "no block in the range is a TODO, DOING, LATER or NOW task, the markers Logseq's switch swaps"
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
pub(super) fn block_at(blocks: &[TreeBlock], offset: usize) -> Option<&TreeBlock> {
    let block = blocks
        .iter()
        .find(|block| block.range.start <= offset && offset <= block.range.end)?;
    block_at(&block.children, offset).or(Some(block))
}

/// The blocks that have a line of their own between `first` and `last`, in the order of the
/// document, each with its depth: `1` for a top-level block. A block's own lines end before
/// its first child.
fn blocks_between<'a>(
    blocks: &'a [TreeBlock],
    first: usize,
    last: usize,
    depth: usize,
    found: &mut Vec<(&'a TreeBlock, usize)>,
) {
    for block in blocks {
        if block.range.end < first || last < block.range.start {
            continue;
        }
        let own_end = block
            .children
            .first()
            .map_or(block.range.end, |child| child.range.start.saturating_sub(1));
        if first <= own_end {
            found.push((block, depth));
        }
        blocks_between(&block.children, first, last, depth + 1, found);
    }
}

/// The blocks that have a line of their own between the first and the last line of
/// `range`, in the order of the document. A range that ends at the start of a line ends on
/// the line before.
pub(super) fn blocks_in_range<'a>(
    source: &str,
    blocks: &'a [TreeBlock],
    range: SourceRange,
) -> Vec<&'a TreeBlock> {
    leveled_blocks_in_range(source, blocks, range)
        .into_iter()
        .map(|(block, _)| block)
        .collect()
}

/// [`blocks_in_range`], each block with its depth: `1` for a top-level block, as Logseq's
/// `level` gives it.
pub(super) fn leveled_blocks_in_range<'a>(
    source: &str,
    blocks: &'a [TreeBlock],
    range: SourceRange,
) -> Vec<(&'a TreeBlock, usize)> {
    let start = range.start.min(source.len());
    let end = range.end.clamp(start, source.len());
    let first = source[..start].rfind('\n').map_or(0, |n| n + 1);
    let last = if end > start && source[..end].ends_with('\n') {
        end - 1
    } else {
        end
    };
    let mut found = Vec::new();
    blocks_between(blocks, first, last, 1, &mut found);
    found
}

/// The offset and the text of `block`'s first line after the bullet and a heading's `#`
/// marks. A first line that is empty, a property, or the start of a code block, a quote, a
/// table or an Org block holds no text to mark.
pub(super) fn title_of<'a>(
    source: &'a str,
    block: &TreeBlock,
) -> Result<(usize, &'a str), TaskRefusal> {
    title_at(source, block.range.start)
}

/// [`title_of`] for the block whose bullet's line starts at `start`.
pub(super) fn title_at(source: &str, start: usize) -> Result<(usize, &str), TaskRefusal> {
    let line_end = source[start..]
        .find('\n')
        .map_or(source.len(), |n| start + n);
    let line = source[start..line_end].trim_end_matches('\r');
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
    Ok((start + line.len() - rest.len(), rest))
}

/// The step that writes the garden's first marker and a space right after the bullet of the
/// block whose line starts at `start`, before whatever the line holds, as Logseq's
/// `cycle-marker` writes it at the start of the text it edits: before a code fence, a
/// property or a quote too. A line that holds only its bullet becomes `- <MARKER> `.
fn first_marker_step(
    source: &str,
    start: usize,
    workflow: TaskWorkflow,
) -> Result<TaskStep, TaskRefusal> {
    let line_end = source[start..]
        .find('\n')
        .map_or(source.len(), |n| start + n);
    let line = source[start..line_end].trim_end_matches('\r');
    let trimmed = line.trim_start();
    let rest = trimmed.strip_prefix('-').ok_or(TaskRefusal::NoBlock)?;
    let to = next(None, workflow);
    let bullet = start + (line.len() - trimmed.len()) + 1;
    // From just after the bullet to the start of the text, or to the end of an empty line.
    let text_start = bullet + (rest.len() - rest.trim_start().len());
    let end = if rest.trim().is_empty() {
        start + line.len()
    } else {
        text_start
    };
    Ok(TaskStep {
        from: None,
        to,
        edits: vec![Replacement {
            range: SourceRange::new(bullet, end),
            text: format!(" {} ", to.unwrap_or_default()),
        }],
        repeat: None,
    })
}

/// The marker a first line's text starts with: one of [`MARKERS`] before white space or
/// the end of the line, as Logseq's parser reads a task.
pub(super) fn marker_of(text: &str) -> Option<&'static str> {
    MARKERS.iter().copied().find(|marker| {
        text.strip_prefix(marker)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
    })
}

/// The edit that writes `to` in place of the marker that starts `rest`, a first line's text
/// at `start`, or before the text when it has no marker. `None` removes the marker.
pub(super) fn marker_edit(start: usize, rest: &str, to: Option<&str>) -> Replacement {
    let from = marker_of(rest);
    // The marker and the one white space after it, as Logseq's pattern takes them.
    let after = &rest[from.map_or(0, str::len)..];
    let space = usize::from(from.is_some() && after.starts_with([' ', '\t']));
    let end = start + from.map_or(0, str::len) + space;
    let text = match to {
        Some(to) if from.is_none() || space == 1 => format!("{to} "),
        Some(to) => to.to_owned(),
        None => String::new(),
    };
    Replacement {
        range: SourceRange::new(start, end),
        text,
    }
}

impl GardenIndex {
    /// The edit that moves the block that holds `offset` to its next task state, as
    /// Logseq's `cycle-todo!` does: no marker to `TODO`, `TODO` to `DOING`, `DOING` to
    /// `DONE` and `DONE` to no marker. `LATER` goes to `NOW` and `NOW` to `DONE`. A block
    /// without a marker gets `LATER` unless `logseq/config.edn` sets `:preferred-workflow`
    /// to a name without `now`. The marker goes after a heading block's `#` marks.
    ///
    /// While the garden tracks time, which it does unless `config.edn` sets
    /// `:feature/enable-timetracking? false`, the step from `TODO` to `DOING` or `LATER` to
    /// `NOW` also writes `CLOCK: [<now>]` into the block's `:LOGBOOK:` drawer, and the step
    /// from `DOING` or `NOW` to `DONE` closes that line with `--[<now>] =>  <duration>`, as
    /// Logseq does.
    pub fn next_task_state(
        &self,
        path: &Path,
        offset: usize,
        now: ClockTime,
    ) -> Result<TaskStep, TaskRefusal> {
        let document = self.documents.get(path).ok_or(TaskRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, offset).ok_or(TaskRefusal::NoBlock)?;
        self.task_step(source, block, now)
    }

    /// [`Self::next_task_state`] on `source`, a page's text that the index may not hold yet,
    /// such as the text of a block an editor is changing, as Logseq's `cycle-todo!` cycles
    /// the block being edited. The garden's settings still come from the index. A block whose
    /// first line holds no text to mark, such as an empty line, a property or a code fence,
    /// gets the garden's first marker and a space at its start, as Logseq's editor writes it.
    pub fn next_task_state_in(
        &self,
        source: &str,
        offset: usize,
        now: ClockTime,
    ) -> Result<TaskStep, TaskRefusal> {
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, offset).ok_or(TaskRefusal::NoBlock)?;
        match self.task_step(source, block, now) {
            Err(TaskRefusal::NoText) => {
                first_marker_step(source, block.range.start, self.settings.task_workflow)
            }
            step => step,
        }
    }

    /// The edits that move every block of `range` to its next task state, each from the
    /// marker it has, as Logseq's `cycle-todos!` does for a selection of blocks. The range
    /// takes the blocks that have a line of their own between its first and its last line;
    /// a range that ends at the start of a line ends on the line before.
    ///
    /// A block whose first line holds no text to mark stays as it is. A range in which no
    /// block changes is refused.
    pub fn next_task_states(
        &self,
        path: &Path,
        range: SourceRange,
        now: ClockTime,
    ) -> Result<TaskSteps, TaskRefusal> {
        let document = self.documents.get(path).ok_or(TaskRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let steps: Vec<TaskStep> = blocks_in_range(source, &tree.blocks, range)
            .into_iter()
            .filter_map(|block| self.task_step(source, block, now).ok())
            .collect();
        if steps.is_empty() {
            return Err(TaskRefusal::NoBlockWithText);
        }
        Ok(TaskSteps { steps })
    }

    /// The edit that moves `block` of `source` to its next task state.
    fn task_step(
        &self,
        source: &str,
        block: &TreeBlock,
        now: ClockTime,
    ) -> Result<TaskStep, TaskRefusal> {
        let (start, rest) = title_of(source, block)?;
        let from = marker_of(rest);
        let to = next(from, self.settings.task_workflow);
        Ok(self.step_to(source, block, (start, rest), from, to, now))
    }

    /// The edit that a click on `block`'s checkbox makes.
    fn checkbox_step(
        &self,
        source: &str,
        block: &TreeBlock,
        now: ClockTime,
    ) -> Result<TaskStep, TaskRefusal> {
        let (start, rest) = title_of(source, block)?;
        let from = marker_of(rest);
        let to = checked(from, self.settings.task_workflow).ok_or(TaskRefusal::NoCheckbox)?;
        if let (Some(from), "DONE") = (from, to)
            && let Some(repeat) = repeat_step(
                source,
                block,
                (start, rest),
                from,
                now,
                self.settings.clock_seconds,
            )
        {
            return Ok(TaskStep {
                from: Some(from),
                to: Some(repeat.marker),
                edits: repeat.edits,
                repeat: Some(repeat.next),
            });
        }
        Ok(self.step_to(source, block, (start, rest), from, Some(to), now))
    }

    /// The edit that a click on `block`'s marker switch makes.
    fn switch_step(
        &self,
        source: &str,
        block: &TreeBlock,
        now: ClockTime,
    ) -> Result<TaskStep, TaskRefusal> {
        let (start, rest) = title_of(source, block)?;
        let from = marker_of(rest);
        let to = switched(from).ok_or(TaskRefusal::NoSwitch)?;
        Ok(self.step_to(source, block, (start, rest), from, Some(to), now))
    }

    /// The edit that writes `to` in place of `from` in `block`'s first line, whose text
    /// starts at `title`, with the block's logbook edit while the garden tracks time.
    fn step_to(
        &self,
        source: &str,
        block: &TreeBlock,
        (start, rest): (usize, &str),
        from: Option<&'static str>,
        to: Option<&'static str>,
        now: ClockTime,
    ) -> TaskStep {
        let clock = if self.settings.timetracking {
            marker_clock(from, to)
        } else {
            None
        };
        let mut edits = vec![marker_edit(start, rest, to)];
        edits.extend(clock.and_then(|clock| {
            logbook_edit(source, block, clock, now, self.settings.clock_seconds)
        }));
        TaskStep {
            from,
            to,
            edits,
            repeat: None,
        }
    }

    /// The edit that a click on the checkbox of the block that holds `offset` makes, as
    /// Logseq's `check` and `uncheck` do: an open task, one of `TODO`, `LATER`, `DOING`,
    /// `NOW`, `IN-PROGRESS`, `WAIT` and `WAITING`, gets `DONE`, and a `DONE` task gets
    /// `LATER`, or `TODO` when `logseq/config.edn` sets `:preferred-workflow` to a name
    /// without `now`. A block without a marker and a `CANCELED` one have no checkbox and
    /// are refused. While the garden tracks time, `DOING` or `NOW` to `DONE` closes the
    /// open `CLOCK:` line, as the next task state does.
    pub fn toggle_task_done(
        &self,
        path: &Path,
        offset: usize,
        now: ClockTime,
    ) -> Result<TaskStep, TaskRefusal> {
        let document = self.documents.get(path).ok_or(TaskRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, offset).ok_or(TaskRefusal::NoBlock)?;
        self.checkbox_step(source, block, now)
    }

    /// The edits that check or uncheck the tasks of `range`, which takes its blocks as
    /// [`GardenIndex::next_task_states`] does. When any task of the range is open, each
    /// open task gets `DONE`; otherwise each `DONE` task gets the garden's first marker.
    /// Blocks without a checkbox stay as they are, and a range without one is refused.
    pub fn toggle_tasks_done(
        &self,
        path: &Path,
        range: SourceRange,
        now: ClockTime,
    ) -> Result<TaskSteps, TaskRefusal> {
        let document = self.documents.get(path).ok_or(TaskRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let steps: Vec<TaskStep> = blocks_in_range(source, &tree.blocks, range)
            .into_iter()
            .filter_map(|block| self.checkbox_step(source, block, now).ok())
            .collect();
        let checks = |step: &TaskStep| step.checkbox_marker() == Some("DONE");
        let any_open = steps.iter().any(checks);
        let steps: Vec<TaskStep> = steps
            .into_iter()
            .filter(|step| checks(step) == any_open)
            .collect();
        if steps.is_empty() {
            return Err(TaskRefusal::NoBlockWithCheckbox);
        }
        Ok(TaskSteps { steps })
    }

    /// The edit that a click on the marker switch of the block that holds `offset` makes,
    /// as Logseq's `marker-switch` does: `TODO` gets `DOING` and `DOING` gets `TODO`,
    /// `LATER` gets `NOW` and `NOW` gets `LATER`, whichever workflow the garden uses. A
    /// block with any other marker, or none, has no switch and is refused. While the garden
    /// tracks time, the step to `DOING` or `NOW` opens a `CLOCK:` line and the step back
    /// closes it, as Logseq's `with-marker-time` does.
    pub fn switch_task(
        &self,
        path: &Path,
        offset: usize,
        now: ClockTime,
    ) -> Result<TaskStep, TaskRefusal> {
        let document = self.documents.get(path).ok_or(TaskRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, offset).ok_or(TaskRefusal::NoBlock)?;
        self.switch_step(source, block, now)
    }

    /// The edits that click the marker switches of `range`, which takes its blocks as
    /// [`GardenIndex::next_task_states`] does. When any task of the range is started,
    /// `DOING` or `NOW`, each started task goes back to `TODO` or `LATER`; otherwise each
    /// `TODO` and `LATER` task starts. Blocks without a switch stay as they are, and a range
    /// without one is refused.
    pub fn switch_tasks(
        &self,
        path: &Path,
        range: SourceRange,
        now: ClockTime,
    ) -> Result<TaskSteps, TaskRefusal> {
        let document = self.documents.get(path).ok_or(TaskRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let steps: Vec<TaskStep> = blocks_in_range(source, &tree.blocks, range)
            .into_iter()
            .filter_map(|block| self.switch_step(source, block, now).ok())
            .collect();
        let started = |step: &TaskStep| matches!(step.from, Some("DOING" | "NOW"));
        let any_started = steps.iter().any(started);
        let steps: Vec<TaskStep> = steps
            .into_iter()
            .filter(|step| started(step) == any_started)
            .collect();
        if steps.is_empty() {
            return Err(TaskRefusal::NoBlockWithSwitch);
        }
        Ok(TaskSteps { steps })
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

    /// `source` after the step that [`GardenIndex::next_task_state_in`] plans at `at`.
    fn cycled_in(source: &str, at: &str) -> Result<String, TaskRefusal> {
        let index = GardenIndex::empty(Path::new("garden"));
        let date = crate::journals::JournalDate::new(2026, 12, 31).unwrap();
        let now = ClockTime::new(date, 9, 0, 0).unwrap();
        let step = index.next_task_state_in(source, source.find(at).unwrap(), now)?;
        let mut text = source.to_owned();
        for edit in step.edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        Ok(text)
    }

    #[test]
    fn the_editor_cycle_reads_the_text_it_is_given() {
        assert_eq!(cycled_in("- a\n- b\n", "b").unwrap(), "- a\n- LATER b\n");
        assert_eq!(cycled_in("- DONE b\n", "b").unwrap(), "- b\n");
        assert_eq!(cycled_in("- ## b\n", "b").unwrap(), "- ## LATER b\n");
        assert!(
            cycled_in("- LATER b\n", "b")
                .unwrap()
                .starts_with("- NOW b\n  :LOGBOOK:\n"),
            "a task that starts gets its clock"
        );
    }

    #[test]
    fn the_editor_cycle_marks_a_block_with_no_text_to_mark() {
        assert_eq!(cycled_in("- a\n- \n", "- \n").unwrap(), "- a\n- LATER \n");
        assert_eq!(cycled_in("- a\n\t-\n", "\t-").unwrap(), "- a\n\t- LATER \n");
        assert_eq!(
            cycled_in("- a\n-   \r\n", "-   ").unwrap(),
            "- a\n- LATER \r\n"
        );
        // Logseq writes the marker before whatever the first line holds.
        assert_eq!(
            cycled_in("- ```\n  x\n  ```\n", "```").unwrap(),
            "- LATER ```\n  x\n  ```\n"
        );
        assert_eq!(cycled_in("- p:: 1\n", "p::").unwrap(), "- LATER p:: 1\n");
        assert_eq!(cycled_in("- > q\n", "> q").unwrap(), "- LATER > q\n");
    }

    #[test]
    fn the_checkbox_follows_logseq() {
        let todo = TaskWorkflow::Todo;
        for open in [
            "TODO",
            "LATER",
            "DOING",
            "NOW",
            "IN-PROGRESS",
            "WAIT",
            "WAITING",
        ] {
            assert_eq!(checked(Some(open), todo), Some("DONE"), "{open}");
        }
        assert_eq!(checked(Some("DONE"), todo), Some("TODO"));
        assert_eq!(checked(Some("DONE"), TaskWorkflow::Now), Some("LATER"));
        assert_eq!(checked(None, todo), None);
        assert_eq!(checked(Some("CANCELED"), todo), None);
        assert_eq!(checked(Some("CANCELLED"), todo), None);
    }

    #[test]
    fn the_switch_follows_logseq() {
        assert_eq!(switched(Some("TODO")), Some("DOING"));
        assert_eq!(switched(Some("DOING")), Some("TODO"));
        assert_eq!(switched(Some("LATER")), Some("NOW"));
        assert_eq!(switched(Some("NOW")), Some("LATER"));
        for other in [
            None,
            Some("DONE"),
            Some("WAITING"),
            Some("IN-PROGRESS"),
            Some("CANCELED"),
        ] {
            assert_eq!(switched(other), None, "{other:?}");
        }
    }

    #[test]
    fn a_range_takes_the_blocks_with_a_line_of_their_own() {
        let text = "- a\n  p:: 1\n\t- b\n\t\t- c\n\t- d\n\n- e\n";
        let tree = block_tree(text);
        let between = |first: &str, last: &str| {
            let mut found = Vec::new();
            let first = text.find(first).unwrap();
            let last = text.find(last).unwrap();
            blocks_between(&tree.blocks, first, last, 1, &mut found);
            found
                .iter()
                .map(|(block, _)| block.first_line.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(between("- a", "- e"), "a b c d e");
        // The property line is a line of `a`, and the lines of `c` and `d` are not.
        assert_eq!(between("  p::", "  p::"), "a");
        assert_eq!(between("\t\t- c", "\t- d"), "c d");
        assert_eq!(between("\t- b", "\t- b"), "b");
        // The blank line before `e` is a line of no block.
        assert_eq!(between("\n- e", "\n- e"), "");
        let depths: Vec<usize> =
            leveled_blocks_in_range(text, &tree.blocks, SourceRange::new(0, text.len()))
                .iter()
                .map(|(_, depth)| *depth)
                .collect();
        assert_eq!(depths, [1, 2, 3, 2, 1]);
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
