//! Logseq's `/` commands, such as `/Today`, `/Underline`, `/TODO` and `/h2`.
//!
//! Logseq 0.10.15 lists its commands after `/` and filters them with its fuzzy search as
//! letters follow ([`commands-map` in `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L218-L310)).
//! Most commands here write text where the `/` was. The headings, task markers and
//! priorities remove the typed command and change the first line of the block, as
//! [`->marker`, `->priority` and `->heading`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L84-L140)
//! do. `Deadline` and `Scheduled` open a date picker in Logseq, which starts on today and
//! writes the planning line after the block's first line
//! ([`add-timestamp` in `text.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/text.cljs#L35-L59));
//! here they write today's date. `Number list` toggles the block's
//! `logseq.order-list-type:: number` property
//! ([`:editor/toggle-own-number-list`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L950-L960)),
//! which Logseq writes after the block's other properties
//! ([`insert-property` in `property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L226-L316)).
//! `Number children` sets that property on each child block, or removes it from each child
//! when any child has the value `number`
//! ([`toggle-blocks-as-own-order-list!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L96-L104)).
//! `Link` and `Image link` ask for a URL and then a label in Logseq, and write
//! `[label](url)` or `![label](url)`
//! ([`link-steps`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L55-L73),
//! [`handle-command-input`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1798-L1822));
//! here they write `[]()` or `![]()` with the cursor at the URL, then at the label.
//! `Code block` and `Calculator` write a code block on lines of their own, with a line
//! break first when the `/` does not start a line
//! ([`handle-step :editor/input`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L502-L513)).
//! `Template` opens a search of the garden's templates in Logseq; here each template is a
//! command of its own, such as `Template: Weekly review`, after `Underline`.
//! `Cards` and `Cloze` come last: Logseq's flashcard extension registers them after the
//! built-in commands
//! ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L770-L777)).
//! Other commands that open a picker, such as `Date picker`, are left out.

use super::block_commands::ranked;
use super::completion::{Candidate, CandidateKind, RelativeDay};
use super::logbook::{ClockTime, logbook_edit, marker_clock};
use super::planning_dates::written as planning_date;
use super::priorities::{Priority, PriorityRefusal, priority_step_at};
use super::task_markers::{marker_edit, marker_of, title_at};
use super::templates::Variables;
use super::{GardenIndex, Replacement, SourceRange, TreeBlock, block_tree};
use crate::garden_settings::TaskWorkflow;
use crate::journals::JournalDate;

/// What a command does.
#[derive(Clone, Copy)]
enum Writes {
    /// Text, with the cursor at a byte offset in it, as Logseq's `:backward-pos` puts it.
    Text(&'static str, usize),
    /// A link written after this text, `[]()` or, after `!`, an image link, with the cursor
    /// at the URL and then at the label.
    Link(&'static str),
    /// A link to the journal of a day.
    Day(RelativeDay),
    /// The time of day, `HH:MM`.
    Time,
    /// Lines of their own at the block's indent, with the cursor at a line and a byte
    /// offset in it.
    Lines(&'static [&'static str], (usize, usize)),
    /// A change to the first line of the block.
    Change(Change),
    /// The blocks of a template.
    Template,
}

/// A change to the first line of a block.
#[derive(Clone, Copy)]
enum Change {
    /// A heading of this level, written with as many `#` marks.
    Heading(usize),
    /// This task marker.
    Marker(&'static str),
    /// This priority.
    Priority(Priority),
    /// A planning line with this keyword, such as `SCHEDULED`, and today's date.
    Planning(&'static str),
    /// The block's `logseq.order-list-type:: number` property, added or removed.
    NumberList,
    /// The same property on each child block, added or removed.
    NumberChildren,
}

/// The property that numbers a block.
const ORDER_LIST_TYPE: &str = "logseq.order-list-type";

/// The commands before the headings, in Logseq's order.
const BASIC: [(&str, Writes); 7] = [
    ("Page reference", Writes::Text("[[]]", 2)),
    ("Page embed", Writes::Text("{{embed [[]]}}", 10)),
    ("Block reference", Writes::Text("(())", 2)),
    ("Block embed", Writes::Text("{{embed (())}}", 10)),
    ("Link", Writes::Link("")),
    ("Image link", Writes::Link("!")),
    ("Underline", Writes::Text("<ins></ins>", 5)),
];

/// The headings.
const HEADINGS: [(&str, Writes); 6] = [
    ("h1", Writes::Change(Change::Heading(1))),
    ("h2", Writes::Change(Change::Heading(2))),
    ("h3", Writes::Change(Change::Heading(3))),
    ("h4", Writes::Change(Change::Heading(4))),
    ("h5", Writes::Change(Change::Heading(5))),
    ("h6", Writes::Change(Change::Heading(6))),
];

/// The days and the time.
const TIME: [(&str, Writes); 4] = [
    ("Tomorrow", Writes::Day(RelativeDay::Tomorrow)),
    ("Yesterday", Writes::Day(RelativeDay::Yesterday)),
    ("Today", Writes::Day(RelativeDay::Today)),
    ("Current time", Writes::Time),
];

/// The list types, after the time.
const LIST_TYPES: [(&str, Writes); 2] = [
    ("Number list", Writes::Change(Change::NumberList)),
    ("Number children", Writes::Change(Change::NumberChildren)),
];

/// The task markers of the `now` workflow first, as Logseq lists them for a garden whose
/// `:preferred-workflow` is `:now`.
const NOW_MARKERS: [&str; 4] = ["LATER", "NOW", "TODO", "DOING"];

/// The task markers of the `todo` workflow first.
const TODO_MARKERS: [&str; 4] = ["TODO", "DOING", "LATER", "NOW"];

/// The task markers after those of the workflows.
const OTHER_MARKERS: [&str; 3] = ["DONE", "WAITING", "CANCELED"];

/// The planning lines, after the task markers.
const PLANNING: [(&str, Writes); 2] = [
    ("Deadline", Writes::Change(Change::Planning("DEADLINE"))),
    ("Scheduled", Writes::Change(Change::Planning("SCHEDULED"))),
];

/// The priorities.
const PRIORITIES: [(&str, Writes); 3] = [
    ("A", Writes::Change(Change::Priority(Priority::A))),
    ("B", Writes::Change(Change::Priority(Priority::B))),
    ("C", Writes::Change(Change::Priority(Priority::C))),
];

/// The commands after the priorities.
const ADVANCED: [(&str, Writes); 7] = [
    ("Query", Writes::Text("{{query }}", 8)),
    ("Query function", Writes::Text("{{function }}", 11)),
    ("Calculator", Writes::Lines(&["```calc", "", "```"], (1, 0))),
    ("Embed HTML", Writes::Text("@@html: @@", 8)),
    ("Embed Video URL", Writes::Text("{{video }}", 8)),
    ("Embed Twitter tweet", Writes::Text("{{tweet }}", 8)),
    ("Code block", Writes::Lines(&["```", "```"], (0, 3))),
];

/// The flashcard commands, which Logseq's flashcard extension adds after the built-in
/// commands.
const FLASHCARDS: [(&str, Writes); 2] = [
    ("Cards", Writes::Text("{{cards }}", 8)),
    ("Cloze", Writes::Text("{{cloze }}", 8)),
];

/// Every command's name and what it does, in Logseq's order for a garden's workflow.
fn slash_commands(workflow: TaskWorkflow) -> Vec<(&'static str, Writes)> {
    let markers = match workflow {
        TaskWorkflow::Now => NOW_MARKERS,
        TaskWorkflow::Todo => TODO_MARKERS,
    };
    let mut commands = Vec::new();
    commands.extend(BASIC);
    commands.extend(HEADINGS);
    commands.extend(TIME);
    commands.extend(LIST_TYPES);
    commands.extend(
        markers
            .into_iter()
            .chain(OTHER_MARKERS)
            .map(|marker| (marker, Writes::Change(Change::Marker(marker)))),
    );
    commands.extend(PLANNING);
    commands.extend(PRIORITIES);
    commands.extend(ADVANCED);
    commands.extend(FLASHCARDS);
    commands
}

/// The text a command that writes `lines` puts in place of the typed command, `replace` in
/// `text`, the cursor's offset in it, and the edit that removes the white space before any
/// text after the typed command on its line. Each line after the first starts with the
/// line's indent, and two spaces more when the line holds the bullet. When text comes before
/// the `/` on its line, the lines start on the next line. Text after the typed command goes
/// on the line after them.
fn lines_written(
    text: &str,
    replace: SourceRange,
    lines: &[&str],
    (cursor_line, cursor_offset): (usize, usize),
) -> (String, usize, Option<Replacement>) {
    let line_start = text[..replace.start].rfind('\n').map_or(0, |at| at + 1);
    let before = &text[line_start..replace.start];
    let own = before.trim_start_matches([' ', '\t']);
    let line_indent = &before[..before.len() - own.len()];
    let indent = if own.starts_with("- ") {
        format!("{line_indent}  ")
    } else {
        line_indent.to_owned()
    };
    let mut insert = String::new();
    if !(own.is_empty() || own == "- ") {
        insert.push('\n');
        insert.push_str(&indent);
    }
    let mut cursor = 0;
    for (at, line) in lines.iter().enumerate() {
        if at > 0 {
            insert.push('\n');
            insert.push_str(&indent);
        }
        if at == cursor_line {
            cursor = insert.len() + cursor_offset;
        }
        insert.push_str(line);
    }
    let line_end = text[replace.end..]
        .find('\n')
        .map_or(text.len(), |at| replace.end + at);
    let rest = text[replace.end..line_end].trim_end_matches('\r');
    if rest.trim().is_empty() {
        return (insert, cursor, None);
    }
    insert.push('\n');
    insert.push_str(&indent);
    let spaces = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    let edit = (spaces > 0).then(|| Replacement {
        range: SourceRange::new(replace.end, replace.end + spaces),
        text: String::new(),
    });
    (insert, cursor, edit)
}

/// What a command that changes the block writes: text in place of the typed command, the
/// cursor's offset in that text when it is not at its end, and edits to the block or to its
/// children.
#[derive(Default)]
struct BlockChange {
    insert: String,
    cursor: Option<usize>,
    edits: Vec<Replacement>,
}

/// The block that holds a typed command, as Logseq sees it once it removes the command.
struct TypedBlock {
    /// The text without the typed command.
    cut: String,
    /// The typed command's range in the text with it.
    replace: SourceRange,
    /// Where the line of the block's bullet starts in `cut`.
    line_start: usize,
    /// Where the block's own lines end in `cut`: at its first nested block, or at its end.
    own_end: usize,
    /// Where each child block's line starts and its own lines end in `cut`.
    children: Vec<(usize, usize)>,
    /// The block in `cut`.
    block: TreeBlock,
}

impl TypedBlock {
    /// The block that holds the typed command, `replace` in `text`, or `None` when the
    /// command is in no block, such as in the page properties.
    fn new(text: &str, replace: SourceRange) -> Option<Self> {
        let cut = format!("{}{}", &text[..replace.start], &text[replace.end..]);
        let tree = block_tree(&cut);
        let block = block_before(&tree.blocks, replace.start)?;
        let lines = |block: &TreeBlock| {
            let own_end = block
                .children
                .first()
                .map_or(block.range.end, |child| child.range.start)
                .min(cut.len());
            (block.range.start, own_end)
        };
        let (line_start, own_end) = lines(block);
        let children = block.children.iter().map(lines).collect();
        let block = block.clone();
        Some(Self {
            cut,
            replace,
            line_start,
            own_end,
            children,
            block,
        })
    }
}

/// The change to the block that holds the typed command, as Logseq makes it after it removes
/// the typed command. `None` when a marker or a priority has no text to go before: a first
/// line that is a property, or that starts a code block, a quote, a table or an Org block.
/// A planning line needs `now` and a first line with text, and a number list needs a first
/// line with text. Numbered children need a block with children. With `clock`, the time and
/// whether the garden writes seconds, a task marker also starts or stops the clock in the
/// block's logbook, as Logseq does when the garden tracks time.
fn block_change(
    block: &TypedBlock,
    change: Change,
    now: Option<ClockTime>,
    clock: Option<(ClockTime, bool)>,
) -> Option<BlockChange> {
    let TypedBlock {
        cut,
        replace,
        line_start,
        own_end,
        children,
        block,
    } = block;
    let (cut, replace, line_start) = (cut.as_str(), *replace, *line_start);
    let line_end = cut[line_start..]
        .find('\n')
        .map_or(cut.len(), |at| line_start + at);
    let line = cut[line_start..line_end].trim_end_matches('\r');
    let content = line.trim_start().strip_prefix('-')?;
    let content = content.trim_start();
    let content_start = line_start + line.len() - content.len();
    if let Change::Planning(keyword) = change {
        if content.trim().is_empty() {
            return None;
        }
        let today = now?.date();
        let edit = planning_edit(cut, line_start, line, *own_end, keyword, today);
        return Some(placed(cut, replace, edit));
    }
    if let Change::NumberList = change {
        if content.trim().is_empty() {
            return None;
        }
        let edit = number_list_edit(cut, line_start, *own_end);
        return Some(placed(cut, replace, edit));
    }
    if let Change::NumberChildren = change {
        let children: Vec<BlockProperty> = children
            .iter()
            .map(|&(start, end)| order_list_type(cut, start, end))
            .collect();
        if children.is_empty() {
            return None;
        }
        // As Logseq does: one numbered child removes the property from every child.
        let numbered = children.iter().any(BlockProperty::is_number);
        let edits = children
            .iter()
            .filter_map(|child| {
                if numbered {
                    child.removed()
                } else {
                    child.numbered()
                }
            })
            .map(|edit| after_command(replace, edit))
            .collect();
        return Some(BlockChange {
            cursor: None,
            insert: String::new(),
            edits,
        });
    }
    // A first line with nothing but the typed command gets the change in its place.
    let empty = content.trim().is_empty() && replace.start <= line_end;
    if let Change::Marker(marker) = change {
        let (from, mut written) = if empty {
            let insert = format!("{marker} ");
            (
                None,
                BlockChange {
                    insert,
                    ..BlockChange::default()
                },
            )
        } else {
            let (start, rest) = title_at(cut, line_start).ok()?;
            let from = marker_of(rest);
            if from == Some(marker) {
                return Some(BlockChange::default());
            }
            let edit = marker_edit(start, rest, Some(marker));
            (from, placed(cut, replace, edit))
        };
        let logbook = clock.and_then(|(now, seconds)| {
            let clock = marker_clock(from, Some(marker))?;
            logbook_edit(cut, block, clock, now, seconds)
        });
        if let Some(edit) = logbook {
            let logged = placed(cut, replace, break_first(cut, edit));
            if !logged.insert.is_empty() {
                // The cursor stays where the marker's text ends, before the logbook.
                written.cursor = Some(written.insert.len());
                written.insert.push_str(&logged.insert);
            }
            written.edits.extend(logged.edits);
        }
        return Some(written);
    }
    let edit = match change {
        _ if empty => {
            let insert = match change {
                Change::Heading(level) => format!("{} ", "#".repeat(level)),
                Change::Priority(priority) => format!("[#{priority}] "),
                Change::Marker(_)
                | Change::Planning(_)
                | Change::NumberList
                | Change::NumberChildren => {
                    unreachable!(
                        "a marker, a planning line and the number lists were planned above"
                    )
                }
            };
            return Some(BlockChange {
                cursor: None,
                insert,
                edits: Vec::new(),
            });
        }
        Change::Heading(level) => heading_edit(content_start, content, level),
        Change::Priority(priority) => match priority_step_at(cut, line_start, priority) {
            Ok(step) => Some(step.edit),
            Err(PriorityRefusal::Set(_)) => None,
            Err(_) => return None,
        },
        Change::Marker(_) | Change::Planning(_) | Change::NumberList | Change::NumberChildren => {
            unreachable!("a marker, a planning line and the number lists were planned above")
        }
    };
    Some(match edit {
        None => BlockChange {
            cursor: None,
            insert: String::new(),
            edits: Vec::new(),
        },
        Some(edit) => placed(cut, replace, edit),
    })
}

/// The edit that writes the planning line `keyword` with `today`'s date in a block whose
/// first line, `line`, starts at `line_start` in `cut`: in place of the block's own line with
/// that keyword, or after the first line, two spaces past the bullet.
fn planning_edit(
    cut: &str,
    line_start: usize,
    line: &str,
    own_end: usize,
    keyword: &str,
    today: JournalDate,
) -> Replacement {
    let written = format!("{keyword}: <{}>", planning_date(today));
    let line_end = line_start + line.len();
    let opener = format!("{keyword}:");
    let mut start = cut[line_end..]
        .find('\n')
        .map_or(own_end, |at| line_end + at + 1);
    while start < own_end {
        let end = cut[start..].find('\n').map_or(cut.len(), |at| start + at);
        let text = cut[start..end].trim_end_matches('\r');
        let trimmed = text.trim_start_matches([' ', '\t']);
        if trimmed.starts_with(&opener) {
            let at = start + text.len() - trimmed.len();
            return Replacement {
                range: SourceRange::new(at, start + text.len()),
                text: written,
            };
        }
        start = end + 1;
    }
    let indent = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
    Replacement {
        range: SourceRange::new(line_end, line_end),
        text: format!("\n{indent}  {written}"),
    }
}

/// One property of a block, as Logseq reads a block's properties: the first line when it is a
/// property, and the property lines right after it and after its planning lines. Logseq's
/// `Number list` reads `logseq.order-list-type` this way, and a query's table reads
/// `query-table` and the properties beside it.
pub(super) struct BlockProperty<'a> {
    /// The text the block is in.
    cut: &'a str,
    /// The property's key, in lower case.
    key: &'a str,
    /// The property's range in `cut` and its value, when the block has it.
    found: Option<(usize, usize, &'a str)>,
    /// Where the block's first line ends.
    line_end: usize,
    /// Where the block's last property line ends, or its first line when it has none.
    last_end: usize,
    /// The white space before the block's bullet.
    indent: &'a str,
    /// Where the block's text starts after its bullet, when its first line starts a block
    /// such as `#+BEGIN_QUERY` or a code fence, which is no title: a new property goes
    /// there, before the first line, as Logseq's `insert-property` puts it.
    untitled: Option<usize>,
}

/// The `logseq.order-list-type` property of the block whose line starts at `line_start` in
/// `cut` and whose own lines end at `own_end`.
pub(super) fn order_list_type(cut: &str, line_start: usize, own_end: usize) -> BlockProperty<'_> {
    block_property(cut, line_start, own_end, ORDER_LIST_TYPE)
}

/// The property `key` of the block whose line starts at `line_start` in `cut` and whose own
/// lines end at `own_end`.
pub(super) fn block_property<'a>(
    cut: &'a str,
    line_start: usize,
    own_end: usize,
    key: &'a str,
) -> BlockProperty<'a> {
    let line_end = cut[line_start..]
        .find('\n')
        .map_or(cut.len(), |at| line_start + at);
    let line = cut[line_start..line_end].trim_end_matches('\r');
    let line_end = line_start + line.len();
    let first = line
        .trim_start()
        .strip_prefix('-')
        .unwrap_or(line)
        .trim_start();
    let mut last_end = line_end;
    let mut found = None;
    if let Some(value) = property_value(first, key) {
        let at = line_end - first.len();
        found = Some((at, line_end, value));
    }
    let mut start = cut[line_end..]
        .find('\n')
        .map_or(own_end, |at| line_end + at + 1);
    while start < own_end {
        let end = cut[start..].find('\n').map_or(cut.len(), |at| start + at);
        let text = cut[start..end].trim_end_matches('\r');
        let trimmed = text.trim_start_matches([' ', '\t']);
        if !is_property_line(trimmed) {
            if trimmed.starts_with("SCHEDULED:") || trimmed.starts_with("DEADLINE:") {
                start = end + 1;
                continue;
            }
            break;
        }
        if found.is_none()
            && let Some(value) = property_value(trimmed, key)
        {
            found = Some((start, start + text.len(), value));
        }
        last_end = start + text.len();
        start = end + 1;
    }
    let opens_block = first
        .get(..8)
        .is_some_and(|start| start.eq_ignore_ascii_case("#+BEGIN_"))
        || first.starts_with("```");
    BlockProperty {
        cut,
        key,
        found,
        line_end,
        last_end,
        indent: &line[..line.len() - line.trim_start_matches([' ', '\t']).len()],
        untitled: (opens_block && last_end == line_end).then(|| line_end - first.len()),
    }
}

impl BlockProperty<'_> {
    /// The property's value, when the block has it.
    pub(super) fn value(&self) -> Option<&str> {
        self.found.map(|(_, _, value)| value)
    }

    /// Whether the block has the property with the value `number`.
    pub(super) fn is_number(&self) -> bool {
        self.found
            .is_some_and(|(_, _, value)| value.eq_ignore_ascii_case("number"))
    }

    /// The edit that removes the property, or `None` when the block does not have it.
    pub(super) fn removed(&self) -> Option<Replacement> {
        let (at, end, _) = self.found?;
        // The first line keeps its bullet and loses only the property. A later line goes
        // with the line break before it.
        // A later line goes with the line break before it, `\r\n` in a file that uses it.
        let start = if at < self.line_end {
            at
        } else if self.cut[..at - 1].ends_with('\r') {
            at - 2
        } else {
            at - 1
        };
        Some(Replacement {
            range: SourceRange::new(start, end),
            text: String::new(),
        })
    }

    /// The edit that gives the property the value `number`: in place of another value, or
    /// on a line after the block's last property line, two spaces past the bullet. `None`
    /// when the value is `number` already.
    pub(super) fn numbered(&self) -> Option<Replacement> {
        if self.is_number() {
            return None;
        }
        Some(self.set("number"))
    }

    /// The edit that gives the property `value`: in place of the value it has, or on a line
    /// after the block's last property line, two spaces past the bullet.
    pub(super) fn set(&self, value: &str) -> Replacement {
        match self.found {
            Some((at, end, _)) => {
                let colons = self.cut[at..end].find("::").map_or(0, |colons| colons + 2);
                Replacement {
                    range: SourceRange::new(at + colons, end),
                    text: format!(" {value}"),
                }
            }
            None if self.untitled.is_some() => {
                let at = self.untitled.expect("checked above");
                Replacement {
                    range: SourceRange::new(at, at),
                    text: format!(
                        "{}:: {value}{}{}  ",
                        self.key,
                        if self.cut[self.line_end..].starts_with('\r') {
                            "\r\n"
                        } else {
                            "\n"
                        },
                        self.indent
                    ),
                }
            }
            None => Replacement {
                range: SourceRange::new(self.last_end, self.last_end),
                text: format!(
                    "{}{}  {}:: {value}",
                    if self.cut[self.last_end..].starts_with('\r') {
                        "\r\n"
                    } else {
                        "\n"
                    },
                    self.indent,
                    self.key
                ),
            },
        }
    }
}

/// The edit that toggles the `logseq.order-list-type:: number` property of the block whose
/// line starts at `line_start` in `cut`, as Logseq's `Number list` does: a property with the
/// value `number` is removed, and another value or a missing property becomes `number`.
fn number_list_edit(cut: &str, line_start: usize, own_end: usize) -> Replacement {
    let property = order_list_type(cut, line_start, own_end);
    if property.is_number() {
        property.removed()
    } else {
        property.numbered()
    }
    .expect("a property is either `number` or not")
}

/// Whether `text`, a line without its indent, is a property line such as `key:: value`: a key
/// without white space, then `::`, then white space or the end of the line.
fn is_property_line(text: &str) -> bool {
    text.split_once("::").is_some_and(|(key, value)| {
        !key.is_empty()
            && !key.contains(char::is_whitespace)
            && (value.is_empty() || value.starts_with(char::is_whitespace))
    })
}

/// The value of the property `key` when `text`, a line without its indent, is that
/// property's line. Logseq reads property keys in lower case.
fn property_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    if !is_property_line(text) {
        return None;
    }
    let (found, value) = text.split_once("::")?;
    found.eq_ignore_ascii_case(key).then(|| value.trim())
}

/// The deepest block whose bullet starts at or before `offset`: the block a cursor at the end
/// of a block's white space is in, where a block's range has ended.
fn block_before(blocks: &[TreeBlock], offset: usize) -> Option<&TreeBlock> {
    let block = blocks
        .iter()
        .rev()
        .find(|block| block.range.start <= offset)?;
    block_before(&block.children, offset).or(Some(block))
}

/// The edit that makes the block's text, `content` at `start`, a heading of `level`, as
/// Logseq's `set-markdown-heading` does: in place of the `#` marks and the white space after
/// them, or before the text.
fn heading_edit(start: usize, content: &str, level: usize) -> Option<Replacement> {
    let marks = content.len() - content.trim_start_matches('#').len();
    let after = &content[marks..];
    let spaces = after.len() - after.trim_start_matches([' ', '\t']).len();
    let end = if marks > 0 && spaces > 0 {
        if marks == level && spaces == 1 {
            return None;
        }
        start + marks + spaces
    } else {
        start
    };
    Some(Replacement {
        range: SourceRange::new(start, end),
        text: format!("{} ", "#".repeat(level)),
    })
}

/// An edit planned on `cut`, the text without the typed command, placed back in the text
/// with it. An edit before the command keeps its offsets and ends at the command at the
/// latest. An insertion where the command starts, or after only white space, takes the
/// command's place. An edit after the command moves by the command's length.
fn placed(cut: &str, replace: SourceRange, edit: Replacement) -> BlockChange {
    let SourceRange { start, end } = edit.range;
    if start < replace.start {
        return BlockChange {
            cursor: None,
            insert: String::new(),
            edits: vec![Replacement {
                range: SourceRange::new(start, end.min(replace.start)),
                text: edit.text,
            }],
        };
    }
    let between = &cut[replace.start..start];
    if start == end && between.trim().is_empty() {
        let insert = if between.is_empty() {
            edit.text
        } else {
            edit.text.trim_end().to_owned()
        };
        return BlockChange {
            cursor: None,
            insert,
            edits: Vec::new(),
        };
    }
    BlockChange {
        cursor: None,
        insert: String::new(),
        edits: vec![after_command(replace, edit)],
    }
}

/// `edit`, an insertion at the start of a line whose text ends with a line break, written
/// instead at the end of the line before with the line break first, so that [`placed`] puts
/// it in place of a typed command at the end of that line. Other edits stay as they are.
fn break_first(cut: &str, edit: Replacement) -> Replacement {
    let SourceRange { start, end } = edit.range;
    let line_before = &cut[..start];
    match edit.text.strip_suffix('\n') {
        Some(text)
            if start == end && line_before.ends_with('\n') && !line_before.ends_with("\r\n") =>
        {
            Replacement {
                range: SourceRange::new(start - 1, start - 1),
                text: format!("\n{text}"),
            }
        }
        _ => edit,
    }
}

/// An edit planned on the text without the typed command, `replace`, that starts at or after
/// the command, moved by the command's length.
fn after_command(replace: SourceRange, edit: Replacement) -> Replacement {
    let typed = replace.end - replace.start;
    let SourceRange { start, end } = edit.range;
    Replacement {
        range: SourceRange::new(start + typed, end + typed),
        text: edit.text,
    }
}

/// What a template whose blocks are `lines`, from a root at no indent, writes for the block
/// that holds the typed command, as Logseq inserts it: in place of a block that holds nothing
/// but the command, as the first children of a block with children, and after the block
/// otherwise. A nested block is indented with a tab.
fn template_change(block: &TypedBlock, lines: &[String]) -> BlockChange {
    let TypedBlock {
        cut,
        replace,
        line_start,
        own_end,
        children,
        block,
    } = block;
    let (cut, replace, line_start) = (cut.as_str(), *replace, *line_start);
    let line_end = cut[line_start..]
        .find('\n')
        .map_or(cut.len(), |at| line_start + at);
    let line = cut[line_start..line_end].trim_end_matches('\r');
    let own = line.trim_start_matches([' ', '\t']);
    let indent = &line[..line.len() - own.len()];
    let content = own.strip_prefix('-').unwrap_or(own);
    // A block's range ends at its last character that is not white space.
    let only_line = cut
        .get(line_end..(*own_end).max(line_end))
        .is_none_or(|rest| rest.trim().is_empty());
    if content.trim().is_empty() && children.is_empty() && only_line {
        // The bullet stays, and the template's first line takes the typed command's place.
        let mut insert = lines[0]
            .strip_prefix('-')
            .unwrap_or(&lines[0])
            .trim_start()
            .to_owned();
        for line in &lines[1..] {
            insert.push('\n');
            insert.push_str(indent);
            insert.push_str(line);
        }
        return BlockChange {
            insert,
            ..BlockChange::default()
        };
    }
    let edit = if children.is_empty() {
        // The white space before the typed command stays on the block's line.
        let end = block.range.end.max(replace.start).min(cut.len());
        let text: String = lines
            .iter()
            .map(|line| format!("\n{indent}{line}"))
            .collect();
        Replacement {
            range: SourceRange::new(end, end),
            text,
        }
    } else {
        let text: String = lines
            .iter()
            .map(|line| format!("{indent}\t{line}\n"))
            .collect();
        break_first(
            cut,
            Replacement {
                range: SourceRange::new(*own_end, *own_end),
                text,
            },
        )
    };
    placed(cut, replace, edit)
}

impl GardenIndex {
    /// The `/` commands whose names match `typed`, best first, and every command in
    /// Logseq's order when nothing is typed. Without `now`, the commands that write a day
    /// or the time are left out. Without `block`, the text and the typed command's range in
    /// it, the commands that change the block or write lines are left out, and so are those
    /// that cannot change the block that holds the command. The garden's templates follow
    /// `Underline` when there is a block; `page` is the title `<% current page %>` writes.
    pub(super) fn slash_command_candidates(
        &self,
        typed: &str,
        now: Option<ClockTime>,
        block: Option<(&str, SourceRange)>,
        page: Option<&str>,
    ) -> Vec<Candidate> {
        let typed_text = block;
        let clock = now
            .filter(|_| self.settings.timetracking)
            .map(|now| (now, self.settings.clock_seconds));
        // Read once for all the commands that change the block.
        let block = block.and_then(|(text, replace)| TypedBlock::new(text, replace));
        let mut commands: Vec<(String, Writes, Option<BlockChange>)> =
            slash_commands(self.settings.task_workflow)
                .into_iter()
                .filter_map(|(name, writes)| match writes {
                    Writes::Text(..) | Writes::Link(_) => Some((name, writes, None)),
                    Writes::Lines(..) => typed_text.map(|_| (name, writes, None)),
                    Writes::Day(_) | Writes::Time => now.map(|_| (name, writes, None)),
                    Writes::Change(change) => {
                        let change = block_change(block.as_ref()?, change, now, clock)?;
                        Some((name, writes, Some(change)))
                    }
                    Writes::Template => None,
                })
                .map(|(name, writes, change)| (name.to_owned(), writes, change))
                .collect();
        if let Some(block) = &block {
            let variables = Variables { now, page };
            let templates: Vec<_> = self
                .templates()
                .into_iter()
                .filter_map(|template| {
                    let lines = self.template_lines(&template, &variables)?;
                    let change = template_change(block, &lines);
                    Some((
                        format!("Template: {}", template.name),
                        Writes::Template,
                        Some(change),
                    ))
                })
                .collect();
            let at = commands
                .iter()
                .position(|(name, ..)| name == "Underline")
                .map_or(commands.len(), |at| at + 1);
            commands.splice(at..at, templates);
        }
        let order = ranked(commands.iter().map(|(name, ..)| name.as_str()), typed);
        let mut commands: Vec<Option<_>> = commands.into_iter().map(Some).collect();
        order
            .into_iter()
            .filter_map(|at| commands[at].take())
            .map(|(name, writes, change)| {
                let second_stop = match writes {
                    Writes::Link(before) => Some(before.len() + 1),
                    _ => None,
                };
                let (insert, cursor, block_edits) = match (writes, now, change) {
                    (Writes::Text(text, cursor), ..) => (text.to_owned(), Some(cursor), Vec::new()),
                    (Writes::Link(before), ..) => {
                        (format!("{before}[]()"), Some(before.len() + 3), Vec::new())
                    }
                    (Writes::Lines(lines, cursor), ..) => {
                        let (text, replace) =
                            typed_text.expect("the commands that write lines need the text");
                        let (insert, cursor, edit) = lines_written(text, replace, lines, cursor);
                        (insert, Some(cursor), edit.into_iter().collect())
                    }
                    (Writes::Day(day), Some(now), _) => (
                        format!("[[{}]]", self.journal_title(day.date(now.date()))),
                        None,
                        Vec::new(),
                    ),
                    (Writes::Time, Some(now), _) => {
                        let time = format!("{:02}:{:02}", now.hour(), now.minute());
                        (time, None, Vec::new())
                    }
                    (Writes::Change(_) | Writes::Template, _, Some(change)) => {
                        (change.insert, change.cursor, change.edits)
                    }
                    _ => unreachable!("the commands without `now` or a block were left out"),
                };
                Candidate {
                    kind: CandidateKind::SlashCommand,
                    label: name.clone(),
                    insert,
                    // The replaced text starts with the `/`, and a client matches the filter
                    // text against it.
                    filter: format!("/{name}"),
                    day: None,
                    page: None,
                    uses: None,
                    write_id: None,
                    cursor,
                    second_stop,
                    block_edits,
                    block_text: None,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journals::JournalDate;

    fn labels(candidates: &[Candidate]) -> Vec<&str> {
        candidates.iter().map(|c| c.label.as_str()).collect()
    }

    fn now() -> Option<ClockTime> {
        ClockTime::new(JournalDate::new(2026, 12, 4).unwrap(), 9, 5, 30)
    }

    fn index() -> GardenIndex {
        GardenIndex::empty(std::path::Path::new("garden"))
    }

    /// `text` after the command `name` is chosen with the cursor at `|`, the end of the
    /// typed command, or `None` when the command is not offered there.
    fn chosen(text: &str, name: &str) -> Option<String> {
        chosen_in(&index(), text, name, false)
    }

    /// As [`chosen`], in `index`, with a `|` where the cursor goes when `cursor` is set.
    fn chosen_in(index: &GardenIndex, text: &str, name: &str, cursor: bool) -> Option<String> {
        let mark = cursor;
        let cursor = text.find('|').unwrap();
        let text = text.replace('|', "");
        let start = text[..cursor].rfind('/').unwrap();
        let replace = SourceRange::new(start, cursor);
        let typed = &text[start + 1..cursor];
        let candidate = index
            .slash_command_candidates(typed, now(), Some((&text, replace)), None)
            .into_iter()
            .find(|candidate| candidate.label == name)?;
        let mut insert = candidate.insert;
        if mark {
            insert.insert(candidate.cursor.unwrap_or(insert.len()), '|');
        }
        let mut edits = vec![Replacement {
            range: replace,
            text: insert,
        }];
        edits.extend(candidate.block_edits);
        edits.sort_by_key(|edit| std::cmp::Reverse(edit.range.start));
        for pair in edits.windows(2) {
            assert!(
                pair[1].range.end <= pair[0].range.start,
                "overlap in {text:?}"
            );
        }
        let mut written = text.clone();
        for edit in edits {
            written.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        Some(written)
    }

    /// An index whose page `Templates` holds `text`.
    fn templates_index(text: &str) -> GardenIndex {
        let mut index = index();
        assert!(index.set_buffer("pages/Templates.md".as_ref(), text.to_owned()));
        index
    }

    const WEEKLY: &str = "- Weekly review\n  template:: Weekly\n  id:: 6566e0aa-0000-4000-8000-000000000001\n\t- Wins on <% today %>\n\t- Plans\n";

    #[test]
    fn templates_follow_underline_by_name() {
        let index = templates_index(&format!(
            "{WEEKLY}- Meeting\n  template:: meeting\n- template:: Weekly\n"
        ));
        let text = "- /";
        let block = Some((text, SourceRange::new(2, 3)));
        let all = index.slash_command_candidates("", now(), block, None);
        let names = labels(&all);
        let at = names.iter().position(|name| *name == "Underline").unwrap();
        assert_eq!(
            names[at + 1..at + 3],
            ["Template: meeting", "Template: Weekly"]
        );
        assert_eq!(
            names
                .iter()
                .filter(|name| name.starts_with("Template"))
                .count(),
            2
        );
        let without_block = index.slash_command_candidates("", now(), None, None);
        assert!(
            !labels(&without_block)
                .iter()
                .any(|name| name.starts_with("Template"))
        );
        let narrowed = index.slash_command_candidates("weekly", now(), block, None);
        assert_eq!(narrowed[0].label, "Template: Weekly");
    }

    #[test]
    fn a_template_takes_the_place_of_an_empty_block() {
        let index = templates_index(WEEKLY);
        assert_eq!(
            chosen_in(
                &index,
                "- pears\n\t- /week|\n- plums",
                "Template: Weekly",
                false
            )
            .unwrap(),
            "- pears\n\t- Weekly review\n\t\t- Wins on [[Dec 4th, 2026]]\n\t\t- Plans\n- plums"
        );
    }

    #[test]
    fn a_template_goes_after_a_block_with_text() {
        let index = templates_index(WEEKLY);
        assert_eq!(
            chosen_in(&index, "- pears /week|\n- plums", "Template: Weekly", false).unwrap(),
            "- pears \n- Weekly review\n\t- Wins on [[Dec 4th, 2026]]\n\t- Plans\n- plums"
        );
    }

    #[test]
    fn a_template_goes_first_among_the_blocks_children() {
        let index = templates_index(WEEKLY);
        assert_eq!(
            chosen_in(
                &index,
                "- pears /week|\n\t- pips",
                "Template: Weekly",
                false
            )
            .unwrap(),
            "- pears \n\t- Weekly review\n\t\t- Wins on [[Dec 4th, 2026]]\n\t\t- Plans\n\t- pips"
        );
    }

    #[test]
    fn a_template_can_leave_out_its_parent() {
        let index = templates_index(
            "- template:: day\n  template-including-parent:: false\n\t- At <% time %> on <% current page %>\n\t\t- <% next friday %><% %>\n",
        );
        let text = "- |";
        let cursor = text.find('|').unwrap();
        let text = format!("{}/day", &text[..cursor]);
        let candidate = index
            .slash_command_candidates(
                "day",
                now(),
                Some((&text, SourceRange::new(2, 6))),
                Some("Fruit"),
            )
            .into_iter()
            .find(|candidate| candidate.label == "Template: day")
            .unwrap();
        assert_eq!(
            candidate.insert,
            "At 09:05 on [[Fruit]]\n\t- <% next friday %>"
        );
        assert!(candidate.block_edits.is_empty());
    }

    #[test]
    fn a_template_whose_first_line_is_its_name_keeps_its_bullet() {
        let index = templates_index("- template:: plain\n  type:: note\n\t- body\n");
        assert_eq!(
            chosen_in(&index, "- /plain|", "Template: plain", false).unwrap(),
            "- type:: note\n\t- body"
        );
    }

    #[test]
    fn a_template_with_no_child_to_copy_is_left_out() {
        let index = templates_index("- template:: none\n  template-including-parent:: false\n");
        assert!(chosen_in(&index, "- /none|", "Template: none", false).is_none());
    }

    #[test]
    fn offers_every_command_in_logseqs_order_after_a_bare_slash() {
        let index = index();
        let text = "- pears /\n\t- pips";
        let block = Some((text, SourceRange::new(8, 9)));
        let all = index.slash_command_candidates("", now(), block, None);
        assert_eq!(all.len(), slash_commands(TaskWorkflow::Now).len());
        assert_eq!(labels(&all)[..2], ["Page reference", "Page embed"]);
        assert_eq!(labels(&all)[4..7], ["Link", "Image link", "Underline"]);
        assert_eq!(labels(&all)[7..9], ["h1", "h2"]);
        assert_eq!(
            labels(&all)[16..19],
            ["Current time", "Number list", "Number children"]
        );
        assert_eq!(labels(&all)[19..23], ["LATER", "NOW", "TODO", "DOING"]);
        assert_eq!(labels(&all)[26..28], ["Deadline", "Scheduled"]);
        assert_eq!(labels(&all)[28..31], ["A", "B", "C"]);
        // Without the time, the days and the time are left out, and without the text the
        // commands that change the block or write lines.
        let text = index.slash_command_candidates("", None, None, None);
        let writes_text =
            |command: &&(&str, Writes)| matches!(command.1, Writes::Text(..) | Writes::Link(_));
        assert_eq!(
            text.len(),
            BASIC
                .iter()
                .chain(&ADVANCED)
                .chain(&FLASHCARDS)
                .filter(writes_text)
                .count()
        );
        assert!(!labels(&text).contains(&"Code block"));
        assert!(!labels(&text).contains(&"Today"));
        assert!(!labels(&text).contains(&"TODO"));
    }

    #[test]
    fn a_todo_workflow_lists_todo_first() {
        let names: Vec<&str> = slash_commands(TaskWorkflow::Todo)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        let todo = names.iter().position(|name| *name == "TODO").unwrap();
        assert_eq!(names[todo..todo + 4], ["TODO", "DOING", "LATER", "NOW"]);
    }

    #[test]
    fn matches_names_by_fuzzy_search() {
        let index = index();
        let first = |typed: &str| {
            let text = format!("- /{typed}");
            let block = Some((text.as_str(), SourceRange::new(2, text.len())));
            index.slash_command_candidates(typed, now(), block, None)[0]
                .label
                .clone()
        };
        assert_eq!(first("tod"), "TODO");
        assert_eq!(first("toda"), "Today");
        assert_eq!(first("under"), "Underline");
        assert_eq!(first("query"), "Query");
        assert_eq!(first("curr"), "Current time");
        assert_eq!(first("h2"), "h2");
        assert_eq!(first("done"), "DONE");
        assert!(
            index
                .slash_command_candidates("zzz", now(), None, None)
                .is_empty()
        );
    }

    #[test]
    fn writes_text_with_the_cursor_where_logseq_puts_it() {
        let index = index();
        let written = |typed: &str| {
            let candidate = index
                .slash_command_candidates(typed, now(), None, None)
                .remove(0);
            let cursor = candidate.cursor.unwrap_or(candidate.insert.len());
            format!(
                "{}|{}",
                &candidate.insert[..cursor],
                &candidate.insert[cursor..]
            )
        };
        assert_eq!(written("underline"), "<ins>|</ins>");
        assert_eq!(written("query"), "{{query |}}");
        assert_eq!(written("pageembed"), "{{embed [[|]]}}");
        assert_eq!(written("blockref"), "((|))");
        assert_eq!(written("embedhtml"), "@@html: |@@");
        assert_eq!(written("current"), "09:05|");
        assert_eq!(written("today"), "[[Dec 4th, 2026]]|");
        assert_eq!(written("tomorrow"), "[[Dec 5th, 2026]]|");
    }

    #[test]
    fn a_link_puts_the_cursor_at_the_url_and_then_at_the_label() {
        let index = index();
        let stops = |name: &str| {
            let candidate = index
                .slash_command_candidates("", None, None, None)
                .into_iter()
                .find(|candidate| candidate.label == name)
                .unwrap();
            let mut text = candidate.insert;
            text.insert(candidate.cursor.unwrap(), '1');
            text.insert(candidate.second_stop.unwrap(), '2');
            text
        };
        assert_eq!(stops("Link"), "[2](1)");
        assert_eq!(stops("Image link"), "![2](1)");
        assert_eq!(chosen("- see /link|", "Link").unwrap(), "- see []()");
    }

    #[test]
    fn a_marker_goes_at_the_start_of_the_block() {
        let set = |text: &str| chosen(text, "TODO").unwrap();
        assert_eq!(set("- buy pears /todo|"), "- TODO buy pears ");
        assert_eq!(set("- /todo|"), "- TODO ");
        assert_eq!(set("- /todo| buy pears"), "- TODO buy pears");
        assert_eq!(set("- DONE buy pears /todo|"), "- TODO buy pears ");
        assert_eq!(set("- ## LATER buy pears /todo|"), "- ## TODO buy pears ");
        assert_eq!(set("- TODO /todo|"), "- TODO ");
        assert_eq!(
            set("- buy pears\n  from the market /todo|"),
            "- TODO buy pears\n  from the market "
        );
        assert_eq!(
            set("- a\n\t- buy pears /todo|\n- b"),
            "- a\n\t- TODO buy pears \n- b"
        );
        // A first line that holds no text to mark.
        assert_eq!(chosen("- id:: 1\n  /todo|", "TODO"), None);
        assert_eq!(chosen("title:: Pears\n/todo|", "TODO"), None);
    }

    #[test]
    fn a_marker_that_starts_a_task_starts_the_clock() {
        let set = |text: &str, name: &str| chosen_in(&index(), text, name, true).unwrap();
        let drawer = "  :LOGBOOK:\n  CLOCK: [2026-12-04 Fri 09:05:30]\n  :END:";
        assert_eq!(
            set("- buy pears /doing|", "DOING"),
            format!("- DOING buy pears |\n{drawer}")
        );
        assert_eq!(
            set("- TODO buy pears /doing|\n- next", "DOING"),
            format!("- DOING buy pears |\n{drawer}\n- next")
        );
        assert_eq!(
            set("- LATER buy pears /now|", "NOW"),
            format!("- NOW buy pears |\n{drawer}")
        );
        assert_eq!(
            set("- /doing|\n\t- child", "DOING"),
            format!("- DOING |\n{drawer}\n\t- child")
        );
        assert_eq!(
            set(
                "- buy pears /doing|\n  id:: 1\n  SCHEDULED: <2026-12-04 Fri>",
                "DOING"
            ),
            format!("- DOING buy pears |\n  id:: 1\n  SCHEDULED: <2026-12-04 Fri>\n{drawer}")
        );
        // A logbook that exists gets a new line at its end.
        assert_eq!(
            set(
                "- TODO buy pears /doing|\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 10:00:00]--[2026-12-03 Thu 10:30:00] =>  00:30:00\n  :END:",
                "DOING"
            ),
            "- DOING buy pears |\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 10:00:00]--[2026-12-03 Thu 10:30:00] =>  00:30:00\n  CLOCK: [2026-12-04 Fri 09:05:30]\n  :END:"
        );
        // Logseq starts the clock only from no marker, `TODO` or `LATER`.
        assert_eq!(
            set("- WAITING buy pears /doing|", "DOING"),
            "- DOING buy pears |"
        );
        assert_eq!(set("- TODO buy pears /now|", "NOW"), "- NOW buy pears |");
        assert_eq!(set("- buy pears /todo|", "TODO"), "- TODO buy pears |");
    }

    #[test]
    fn a_marker_that_ends_a_task_stops_the_clock() {
        let set = |text: &str, name: &str| chosen_in(&index(), text, name, true).unwrap();
        let open = "\n  :LOGBOOK:\n  CLOCK: [2026-12-04 Fri 08:00:00]\n  :END:";
        let closed = "\n  :LOGBOOK:\n  CLOCK: [2026-12-04 Fri 08:00:00]--[2026-12-04 Fri 09:05:30] =>  01:05:30\n  :END:";
        assert_eq!(
            set(&format!("- DOING buy pears /done|{open}"), "DONE"),
            format!("- DONE buy pears |{closed}")
        );
        assert_eq!(
            set(&format!("- NOW buy pears /done|{open}"), "DONE"),
            format!("- DONE buy pears |{closed}")
        );
        assert_eq!(
            set(&format!("- DOING buy pears /todo|{open}"), "TODO"),
            format!("- TODO buy pears |{closed}")
        );
        assert_eq!(
            set(&format!("- NOW buy pears /later|{open}"), "LATER"),
            format!("- LATER buy pears |{closed}")
        );
        // Logseq leaves the clock running for `CANCELED` and `WAITING`.
        assert_eq!(
            set(&format!("- DOING buy pears /canceled|{open}"), "CANCELED"),
            format!("- CANCELED buy pears |{open}")
        );
        // No open line, nothing to close.
        assert_eq!(
            set("- DOING buy pears /done|", "DONE"),
            "- DONE buy pears |"
        );
    }

    #[test]
    fn a_garden_that_tracks_no_time_writes_no_clock() {
        let mut index = index();
        index.settings.timetracking = false;
        assert_eq!(
            chosen_in(&index, "- buy pears /doing|", "DOING", true).unwrap(),
            "- DOING buy pears |"
        );
        let mut index = self::index();
        index.settings.clock_seconds = false;
        assert_eq!(
            chosen_in(&index, "- buy pears /doing|", "DOING", true).unwrap(),
            "- DOING buy pears |\n  :LOGBOOK:\n  CLOCK: [2026-12-04 Fri 09:05]\n  :END:"
        );
    }

    #[test]
    fn a_priority_goes_after_the_marker() {
        let set = |text: &str| chosen(text, "A").unwrap();
        assert_eq!(set("- buy pears /a|"), "- [#A] buy pears ");
        assert_eq!(set("- TODO buy pears /a|"), "- TODO [#A] buy pears ");
        assert_eq!(set("- TODO [#C] buy pears /a|"), "- TODO [#A] buy pears ");
        assert_eq!(set("- TODO /a|"), "- TODO [#A] ");
        assert_eq!(set("- /a|"), "- [#A] ");
        assert_eq!(set("- [#A] buy pears /a|"), "- [#A] buy pears ");
    }

    #[test]
    fn a_heading_replaces_the_marks_or_goes_before_the_text() {
        let set = |text: &str, name: &str| chosen(text, name).unwrap();
        assert_eq!(set("- Pears /h2|", "h2"), "- ## Pears ");
        assert_eq!(set("- # Pears /h3|", "h3"), "- ### Pears ");
        assert_eq!(set("- ## TODO Pears /h1|", "h1"), "- # TODO Pears ");
        assert_eq!(set("- ## Pears /h2|", "h2"), "- ## Pears ");
        assert_eq!(set("- #pears /h2|", "h2"), "- ## #pears ");
        assert_eq!(set("- /h2|", "h2"), "- ## ");
        assert_eq!(set("- /h2| Pears", "h2"), "- ## Pears");
        // An empty first line above the typed command.
        assert_eq!(set("- \n  Pears /h2|", "h2"), "- ## \n  Pears ");
        assert_eq!(chosen("- \n  Pears /todo|", "TODO"), None);
    }

    #[test]
    fn a_planning_line_goes_after_the_first_line_with_todays_date() {
        let set = |text: &str, name: &str| chosen(text, name).unwrap();
        assert_eq!(
            set("- buy pears /sched|", "Scheduled"),
            "- buy pears \n  SCHEDULED: <2026-12-04 Fri>"
        );
        assert_eq!(
            set("- buy pears /dead|\n- next", "Deadline"),
            "- buy pears \n  DEADLINE: <2026-12-04 Fri>\n- next"
        );
        assert_eq!(
            set(
                "- a\n\t- buy pears\n\t  more /sched|\n\t\t- child",
                "Scheduled"
            ),
            "- a\n\t- buy pears\n\t  SCHEDULED: <2026-12-04 Fri>\n\t  more \n\t\t- child"
        );
        assert_eq!(
            set("- buy /sched| pears", "Scheduled"),
            "- buy  pears\n  SCHEDULED: <2026-12-04 Fri>"
        );
    }

    #[test]
    fn a_planning_line_the_block_has_gets_todays_date() {
        let set = |text: &str, name: &str| chosen(text, name).unwrap();
        assert_eq!(
            set(
                "- buy pears /sched|\n  SCHEDULED: <2026-11-01 Sun>\n  id:: 1",
                "Scheduled"
            ),
            "- buy pears \n  SCHEDULED: <2026-12-04 Fri>\n  id:: 1"
        );
        assert_eq!(
            set(
                "- buy pears\n  SCHEDULED: <2026-11-01 Sun>\n  more /dead|",
                "Deadline"
            ),
            "- buy pears\n  DEADLINE: <2026-12-04 Fri>\n  SCHEDULED: <2026-11-01 Sun>\n  more "
        );
        assert_eq!(
            set(
                "- buy pears\n  more /sched|\n  SCHEDULED: <2026-11-01 Sun>",
                "Scheduled"
            ),
            "- buy pears\n  more \n  SCHEDULED: <2026-12-04 Fri>"
        );
        // A nested block's planning line belongs to that block.
        assert_eq!(
            set(
                "- pears /sched|\n\t- b\n\t  SCHEDULED: <2026-11-01 Sun>",
                "Scheduled"
            ),
            "- pears \n  SCHEDULED: <2026-12-04 Fri>\n\t- b\n\t  SCHEDULED: <2026-11-01 Sun>"
        );
    }

    #[test]
    fn a_planning_line_needs_text_and_the_date() {
        assert_eq!(chosen("- /sched|", "Scheduled"), None);
        assert_eq!(chosen("title:: Pears\n/sched|", "Scheduled"), None);
        let text = "- buy pears /sched";
        let block = Some((text, SourceRange::new(12, text.len())));
        let without_time = index().slash_command_candidates("sched", None, block, None);
        assert!(!labels(&without_time).contains(&"Scheduled"));
    }

    #[test]
    fn a_number_list_property_goes_after_the_blocks_properties() {
        let set = |text: &str| chosen(text, "Number list").unwrap();
        assert_eq!(
            set("- step one /num|"),
            "- step one \n  logseq.order-list-type:: number"
        );
        assert_eq!(
            set("- a\n\t- step one /num|\n\t  more\n\t\t- child"),
            "- a\n\t- step one \n\t  logseq.order-list-type:: number\n\t  more\n\t\t- child"
        );
        assert_eq!(
            set("- step one /num|\n  id:: 1\n  more"),
            "- step one \n  id:: 1\n  logseq.order-list-type:: number\n  more"
        );
        assert_eq!(
            set("- step one /num|\n  SCHEDULED: <2026-11-01 Sun>\n  id:: 1"),
            "- step one \n  SCHEDULED: <2026-11-01 Sun>\n  id:: 1\n  logseq.order-list-type:: number"
        );
        assert_eq!(
            set("- step one\n  more /num|"),
            "- step one\n  logseq.order-list-type:: number\n  more "
        );
    }

    #[test]
    fn a_number_list_property_the_block_has_is_removed() {
        let set = |text: &str| chosen(text, "Number list").unwrap();
        assert_eq!(
            set("- step one /num|\n  logseq.order-list-type:: number\n- next"),
            "- step one \n- next"
        );
        assert_eq!(
            set("- step one\n  id:: 1\n  Logseq.Order-List-Type:: Number\n  more /num|"),
            "- step one\n  id:: 1\n  more "
        );
        // Another value becomes `number`.
        assert_eq!(
            set("- step one /num|\n  logseq.order-list-type:: bullet"),
            "- step one \n  logseq.order-list-type:: number"
        );
        // A child's property belongs to the child.
        assert_eq!(
            set("- step one /num|\n\t- b\n\t  logseq.order-list-type:: number"),
            "- step one \n  logseq.order-list-type:: number\n\t- b\n\t  logseq.order-list-type:: number"
        );
    }

    #[test]
    fn a_number_list_needs_text() {
        assert_eq!(chosen("- /num|", "Number list"), None);
        assert_eq!(chosen("title:: Pears\n/num|", "Number list"), None);
        assert!(is_property_line("id:: 1"));
        assert!(is_property_line("empty::"));
        assert!(!is_property_line("a b:: c"));
        assert!(!is_property_line("see https://x.org::y"));
    }

    #[test]
    fn number_children_sets_the_property_on_each_child() {
        let set = |text: &str| chosen(text, "Number children").unwrap();
        assert_eq!(
            set("- steps /num|\n\t- one\n\t- two"),
            "- steps \n\t- one\n\t  logseq.order-list-type:: number\n\t- two\n\t  logseq.order-list-type:: number"
        );
        // A grandchild keeps its lines, and a child's property goes after its properties.
        assert_eq!(
            set("- steps\n  more /num|\n\t- one\n\t  id:: 1\n\t\t- deep"),
            "- steps\n  more \n\t- one\n\t  id:: 1\n\t  logseq.order-list-type:: number\n\t\t- deep"
        );
        // Another value becomes `number`, and the block itself needs no text.
        assert_eq!(
            set("- /num|\n\t- one\n\t  logseq.order-list-type:: bullet\n\t- two"),
            "- \n\t- one\n\t  logseq.order-list-type:: number\n\t- two\n\t  logseq.order-list-type:: number"
        );
    }

    #[test]
    fn one_numbered_child_removes_the_property_from_each_child() {
        let set = |text: &str| chosen(text, "Number children").unwrap();
        assert_eq!(
            set(
                "- steps /num|\n\t- one\n\t  logseq.order-list-type:: number\n\t- two\n\t  Logseq.Order-List-Type:: bullet\n\t- three\n- next"
            ),
            "- steps \n\t- one\n\t- two\n\t- three\n- next"
        );
        assert_eq!(
            set("- steps /num|\n\t- logseq.order-list-type:: number\n\t- two"),
            "- steps \n\t- \n\t- two"
        );
    }

    #[test]
    fn number_children_needs_a_child() {
        assert_eq!(chosen("- steps /num|\n- next", "Number children"), None);
        assert_eq!(
            chosen("title:: Steps\n/num|\n- one", "Number children"),
            None
        );
    }

    /// `text` after the command `name` is chosen at `|`, with the cursor written as `^`.
    fn chosen_with_cursor(text: &str, name: &str) -> String {
        let cursor = text.find('|').unwrap();
        let text = text.replace('|', "");
        let start = text[..cursor].rfind('/').unwrap();
        let tail = text[cursor..]
            .find(|c: char| !c.is_ascii_alphanumeric())
            .map_or(text.len(), |at| cursor + at);
        let replace = SourceRange::new(start, tail);
        let candidate = index()
            .slash_command_candidates(
                &text[start + 1..cursor],
                now(),
                Some((&text, replace)),
                None,
            )
            .into_iter()
            .find(|candidate| candidate.label == name)
            .unwrap();
        let mut insert = candidate.insert.clone();
        insert.insert(candidate.cursor.unwrap(), '^');
        let mut written = text.clone();
        for edit in candidate.block_edits {
            assert!(edit.range.start >= replace.end);
            written.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        written.replace_range(replace.start..replace.end, &insert);
        written
    }

    #[test]
    fn a_code_block_opens_where_the_block_text_starts() {
        assert_eq!(
            chosen_with_cursor("- /code|", "Code block"),
            "- ```^\n  ```"
        );
        assert_eq!(
            chosen_with_cursor("- a\n\t- /co|\n- b", "Code block"),
            "- a\n\t- ```^\n\t  ```\n- b"
        );
        // A later line of the block starts at its own indent.
        assert_eq!(
            chosen_with_cursor("- a\n  /code|", "Code block"),
            "- a\n  ```^\n  ```"
        );
    }

    #[test]
    fn a_calculator_after_text_starts_on_the_next_line() {
        assert_eq!(
            chosen_with_cursor("\t- sum /calc|", "Calculator"),
            "\t- sum \n\t  ```calc\n\t  ^\n\t  ```"
        );
    }

    #[test]
    fn text_after_the_command_goes_after_the_block() {
        assert_eq!(
            chosen_with_cursor("- /code|  tail\n- b", "Code block"),
            "- ```^\n  ```\n  tail\n- b"
        );
        assert_eq!(
            chosen_with_cursor("- /calc|x", "Calculator"),
            "- ```calc\n  ^\n  ```"
        );
    }

    #[test]
    fn the_code_block_commands_follow_logseqs_order() {
        let names: Vec<&str> = slash_commands(TaskWorkflow::Now)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        let query = names
            .iter()
            .position(|name| *name == "Query function")
            .unwrap();
        assert_eq!(names[query + 1], "Calculator");
        assert_eq!(names[names.len() - 3], "Code block");
    }

    #[test]
    fn the_flashcard_commands_follow_the_code_block() {
        let names: Vec<&str> = slash_commands(TaskWorkflow::Todo)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(names[names.len() - 3..], ["Code block", "Cards", "Cloze"]);
    }

    #[test]
    fn the_flashcard_commands_write_their_macros() {
        assert_eq!(chosen_with_cursor("- /cards|", "Cards"), "- {{cards ^}}");
        assert_eq!(
            chosen_with_cursor("- Use /cloz| to open a fold", "Cloze"),
            "- Use {{cloze ^}} to open a fold"
        );
    }
}
