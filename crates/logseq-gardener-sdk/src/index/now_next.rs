//! The NOW and NEXT lists that Logseq shows below today's journal.
//!
//! Logseq 0.10.15 writes two `:default-queries` into a new graph's `logseq/config.edn`:
//! NOW, the tasks in progress on the journals of the last two weeks, and NEXT, the tasks to
//! do on the journals of the coming week. They are Datalog queries over blocks, which
//! `lsg` does not run, so [`GardenIndex::now_and_next`] builds the two lists from what they
//! ask for, and [`shipped_list`] says whether a default query is one of the two.

use std::path::Path;

use super::priorities::{Priority, priority_of};
use super::task_markers::{marker_of, title_at};
use super::{GardenIndex, TreeBlock, block_tree};
use crate::journals::JournalDate;
use crate::query::map_value_text;

/// The `:default-queries {:journals [...]}` maps Logseq 0.10.15 writes into a new graph's
/// `logseq/config.edn`, NOW and then NEXT, as its template writes them:
/// <https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L209-L241>
pub(super) const SHIPPED_QUERIES: [&str; 2] = [
    r#"{:title "🔨 NOW"
    :query [:find (pull ?h [*])
            :in $ ?start ?today
            :where
            [?h :block/marker ?marker]
            [(contains? #{"NOW" "DOING"} ?marker)]
            [?h :block/page ?p]
            [?p :block/journal? true]
            [?p :block/journal-day ?d]
            [(>= ?d ?start)]
            [(<= ?d ?today)]]
    :inputs [:14d :today]
    :result-transform (fn [result]
                        (sort-by (fn [h]
                                   (get h :block/priority "Z")) result))
    :group-by-page? false
    :collapsed? false}"#,
    r#"{:title "📅 NEXT"
    :query [:find (pull ?h [*])
            :in $ ?start ?next
            :where
            [?h :block/marker ?marker]
            [(contains? #{"NOW" "LATER" "TODO"} ?marker)]
            [?h :block/page ?p]
            [?p :block/journal? true]
            [?p :block/journal-day ?d]
            [(> ?d ?start)]
            [(< ?d ?next)]]
    :inputs [:today :7d-after]
    :group-by-page? false
    :collapsed? false}"#,
];

/// The list a default query's map runs as, when its `:query`, `:inputs` and
/// `:result-transform` are those of the template's NOW or NEXT, whitespace aside.
pub(super) fn shipped_list(map: &str) -> Option<TaskList> {
    fn key(text: &str) -> [Option<String>; 3] {
        ["query", "inputs", "result-transform"].map(|name| {
            map_value_text(text, name)
                .map(|value| value.split_whitespace().collect::<Vec<_>>().join(" "))
        })
    }
    let wanted = key(map);
    wanted[0].as_ref()?;
    [TaskList::Now, TaskList::Next]
        .into_iter()
        .zip(SHIPPED_QUERIES)
        .find(|(_, shipped)| key(shipped) == wanted)
        .map(|(list, _)| list)
}

/// One of the two lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskList {
    /// Tasks in progress on the journals from 14 days ago through today.
    Now,
    /// Tasks to do on the journals of the six days after today.
    Next,
}

impl TaskList {
    /// The list's name, as Logseq titles it without the emoji: `NOW` or `NEXT`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Now => "NOW",
            Self::Next => "NEXT",
        }
    }

    /// The markers the list's query asks for.
    fn markers(self) -> &'static [&'static str] {
        match self {
            Self::Now => &["NOW", "DOING"],
            Self::Next => &["NOW", "LATER", "TODO"],
        }
    }

    /// The list a journal `day` belongs to, counted from `today`: NOW from `:14d` through
    /// `:today`, NEXT after `:today` and before `:7d-after`.
    fn of_day(today: JournalDate, day: JournalDate) -> Option<Self> {
        let offset = day.unix_days() - today.unix_days();
        match offset {
            -14..=0 => Some(Self::Now),
            1..=6 => Some(Self::Next),
            _ => None,
        }
    }
}

/// A block in the NOW or NEXT list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedTask<'a> {
    pub list: TaskList,
    /// The block's file, relative to the garden root.
    pub path: &'a Path,
    /// The place of the bullet's `-`.
    pub start: usize,
    /// The end of the bullet's line.
    pub line_end: usize,
    /// The first line's text after the bullet.
    pub title: &'a str,
    /// The priority after the marker, which orders the NOW list.
    pub priority: Option<Priority>,
}

impl GardenIndex {
    /// The NOW list and then the NEXT list that Logseq 0.10.15's default queries show below
    /// the journal of `today`. A block whose parent is in the same list is left out, as
    /// Logseq shows it inside its parent. Blocks come in path order and then source order;
    /// NOW is then sorted by priority, `A` first and no priority last.
    pub fn now_and_next(&self, today: JournalDate) -> Vec<ListedTask<'_>> {
        let mut now = Vec::new();
        let mut next = Vec::new();
        for document in self.documents.values() {
            let path = document.path();
            let Some(list) = self
                .journal_date_of(path)
                .and_then(|day| TaskList::of_day(today, day))
            else {
                continue;
            };
            let source = document.source();
            let found = match list {
                TaskList::Now => &mut now,
                TaskList::Next => &mut next,
            };
            collect(source, path, list, &block_tree(source).blocks, false, found);
        }
        // A stable sort, as Logseq's `sort-by` is, with "Z" for a block without a priority.
        now.sort_by_key(|task: &ListedTask<'_>| task.priority.map_or("Z", Priority::letter));
        now.extend(next);
        now
    }
}

/// Push each block of `blocks` and their children that `list` holds, leaving out a block
/// whose parent is listed: `parent_listed` says whether the parent of `blocks` is.
fn collect<'a>(
    source: &'a str,
    path: &'a Path,
    list: TaskList,
    blocks: &[TreeBlock],
    parent_listed: bool,
    found: &mut Vec<ListedTask<'a>>,
) {
    for block in blocks {
        let start = block.range.start;
        let task = title_at(source, start).ok().and_then(|(_, text)| {
            let marker = marker_of(text).filter(|marker| list.markers().contains(marker))?;
            Some(priority_of(text[marker.len()..].trim_start()))
        });
        let listed = task.is_some();
        if let Some(priority) = task.filter(|_| !parent_listed) {
            let line_end = source[start..]
                .find('\n')
                .map_or(source.len(), |n| start + n);
            let line = source[start..line_end].trim_end_matches('\r');
            let title = line.trim_start().strip_prefix('-').unwrap_or(line).trim();
            found.push(ListedTask {
                list,
                path,
                start: start + line.len() - line.trim_start().len(),
                line_end: start + line.len(),
                title,
                priority,
            });
        }
        collect(source, path, list, &block.children, listed, found);
    }
}
