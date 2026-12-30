//! The `:LOGBOOK:` drawer, where Logseq records when a task ran.
//!
//! While a garden tracks time, Logseq 0.10.15 writes `CLOCK: [2026-12-03 Thu 15:20:11]` into
//! a block's logbook when the task starts, and turns that line into
//! `CLOCK: [2026-12-03 Thu 15:20:11]--[2026-12-03 Thu 15:25:00] =>  00:04:49` when the task
//! is done. [`logbook_edit`] plans that edit for one block.
//!
//! Logseq also shows, beside a `TODO`, `LATER` or `DONE` block, the time its finished
//! `CLOCK:` lines add up to. [`GardenIndex::clock_summaries`] gives that total for each
//! such block of a document.

use std::path::Path;

use super::completion::is_property_line;
use super::task_markers::{marker_of, title_of};
use super::{GardenIndex, Replacement, SourceRange, TreeBlock, block_tree};
use crate::journals::JournalDate;

/// A local date and time, to the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockTime {
    date: JournalDate,
    hour: u8,
    minute: u8,
    second: u8,
}

/// Weekday names as Logseq writes them in a `CLOCK:` line, from Monday.
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

impl ClockTime {
    /// A time of day on `date`, or `None` for an hour, minute or second out of range.
    pub fn new(date: JournalDate, hour: u8, minute: u8, second: u8) -> Option<Self> {
        (hour < 24 && minute < 60 && second < 60).then_some(Self {
            date,
            hour,
            minute,
            second,
        })
    }

    /// The date.
    pub fn date(self) -> JournalDate {
        self.date
    }

    /// The hour, from 0 to 23.
    pub fn hour(self) -> u8 {
        self.hour
    }

    /// The minute, from 0 to 59.
    pub fn minute(self) -> u8 {
        self.minute
    }

    /// The time as a `CLOCK:` line writes it: `2026-12-03 Thu 15:20:11`, or
    /// `2026-12-03 Thu 15:20` without seconds.
    pub(super) fn stamp(self, seconds: bool) -> String {
        let date = self.date;
        let day = WEEKDAYS[usize::from(date.weekday())];
        let mut stamp = format!(
            "{:04}-{:02}-{:02} {day} {:02}:{:02}",
            date.year(),
            date.month(),
            date.day(),
            self.hour,
            self.minute
        );
        if seconds {
            stamp.push_str(&format!(":{:02}", self.second));
        }
        stamp
    }

    /// Read a stamp with or without seconds. The weekday is not checked.
    fn parse(stamp: &str) -> Option<Self> {
        let mut parts = stamp.split(' ');
        let (date, _day, time) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }
        let number = |text: &str, len: usize| {
            (text.len() == len && text.bytes().all(|b| b.is_ascii_digit()))
                .then(|| text.parse::<u32>().ok())
                .flatten()
        };
        let mut ymd = date.split('-');
        let year = number(ymd.next()?, 4)?;
        let month = number(ymd.next()?, 2)?;
        let day = number(ymd.next()?, 2)?;
        let mut hms = time.split(':');
        let hour = number(hms.next()?, 2)?;
        let minute = number(hms.next()?, 2)?;
        let second = hms.next().map_or(Some(0), |s| number(s, 2))?;
        if ymd.next().is_some() || hms.next().is_some() {
            return None;
        }
        let date = JournalDate::new(year as i32, month as u8, day as u8)?;
        Self::new(date, hour as u8, minute as u8, second as u8)
    }

    /// Seconds since 1970-01-01 at the same time of day.
    pub(super) fn seconds(self) -> i64 {
        self.date.unix_days() * 86_400
            + i64::from(self.hour) * 3_600
            + i64::from(self.minute) * 60
            + i64::from(self.second)
    }
}

/// What a task step records in the logbook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Clock {
    /// The task starts: a new open `CLOCK:` line.
    In,
    /// The task ends: the open `CLOCK:` line gets its end and duration.
    Out,
}

/// What Logseq records in the logbook when a block's task marker changes from `from` to
/// `to`, as [`with-marker-time` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256-L284)
/// does: a block without a marker that gets `DOING` or `NOW`, `TODO` to `DOING` and `LATER`
/// to `NOW` start the clock; `DOING` to `TODO`, `NOW` to `LATER`, and `DOING` or `NOW` to
/// `DONE` stop it.
pub(super) fn marker_clock(from: Option<&str>, to: Option<&str>) -> Option<Clock> {
    match (from, to) {
        (None, Some("DOING" | "NOW"))
        | (Some("TODO"), Some("DOING"))
        | (Some("LATER"), Some("NOW")) => Some(Clock::In),
        (Some("DOING"), Some("TODO"))
        | (Some("NOW"), Some("LATER"))
        | (Some("DOING" | "NOW"), Some("DONE")) => Some(Clock::Out),
        _ => None,
    }
}

/// One line of a document: where it starts, where its text ends, and the text.
struct Line<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

/// The lines of `block` before its first nested block.
fn own_lines<'a>(source: &'a str, block: &TreeBlock) -> Vec<Line<'a>> {
    let own_end = block
        .children
        .first()
        .map_or(block.range.end, |child| child.range.start)
        .min(source.len());
    let mut lines = Vec::new();
    let mut start = block.range.start;
    while start < own_end {
        let end = source[start..]
            .find('\n')
            .map_or(source.len(), |n| start + n);
        lines.push(Line {
            start,
            end,
            text: source[start..end].trim_end_matches('\r'),
        });
        start = end + 1;
    }
    lines
}

/// The white space a line starts with.
fn indent_of(text: &str) -> &str {
    &text[..text.len() - text.trim_start_matches([' ', '\t']).len()]
}

/// The place of the `:LOGBOOK:` and `:END:` lines among `lines`, a block's own lines.
fn drawer_lines(lines: &[Line<'_>]) -> (Option<usize>, Option<usize>) {
    let opening = lines
        .iter()
        .skip(1)
        .position(|line| line.text.trim() == ":LOGBOOK:")
        .map(|at| at + 1);
    let closing = opening.and_then(|opening| {
        lines[opening + 1..]
            .iter()
            .position(|line| line.text.trim().eq_ignore_ascii_case(":END:"))
            .map(|at| opening + 1 + at)
    });
    (opening, closing)
}

/// The edit that adds `entry` as the last line of the logbook of `block`.
///
/// A new logbook goes after the block's first line, its properties and its `SCHEDULED:`
/// and `DEADLINE:` lines, indented two spaces past the bullet, as Logseq's
/// [`insert-drawer`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/drawer.cljs#L30-L87)
/// puts it.
pub(super) fn logbook_entry_edit(
    source: &str,
    block: &TreeBlock,
    entry: &str,
) -> Option<Replacement> {
    let lines = own_lines(source, block);
    let first = lines.first()?;
    if let (Some(_), Some(closing)) = drawer_lines(&lines) {
        // A new line at the end of the logbook.
        let end = &lines[closing];
        let at = end.start;
        return Some(Replacement {
            range: SourceRange::new(at, at),
            text: format!("{}{entry}\n", indent_of(end.text)),
        });
    }
    // A new logbook after the first line, the properties and the planning lines.
    let indent = format!("{}  ", indent_of(first.text));
    let last = lines
        .iter()
        .skip(1)
        .take_while(|line| {
            let text = line.text.trim_start();
            !text.starts_with('-')
                && (is_property_line(text)
                    || text.starts_with("SCHEDULED:")
                    || text.starts_with("DEADLINE:"))
        })
        .last()
        .unwrap_or(first);
    let drawer = format!("{indent}:LOGBOOK:\n{indent}{entry}\n{indent}:END:");
    Some(if last.end < source.len() {
        let at = last.end + 1;
        Replacement {
            range: SourceRange::new(at, at),
            text: format!("{drawer}\n"),
        }
    } else {
        Replacement {
            range: SourceRange::new(last.end, last.end),
            text: format!("\n{drawer}"),
        }
    })
}

/// The edit that records `clock` in the logbook of `block`, at `now`, or `None` when the
/// task ends and its logbook holds no open `CLOCK:` line to close.
///
/// A new logbook goes where [`logbook_entry_edit`] puts it.
pub(super) fn logbook_edit(
    source: &str,
    block: &TreeBlock,
    clock: Clock,
    now: ClockTime,
    seconds: bool,
) -> Option<Replacement> {
    let stamp = now.stamp(seconds);
    if clock == Clock::In {
        return logbook_entry_edit(source, block, &format!("CLOCK: [{stamp}]"));
    }
    let lines = own_lines(source, block);
    let (opening, closing) = drawer_lines(&lines);
    match (opening, closing) {
        // The last line of the logbook, when it is an open `CLOCK:` line.
        (Some(opening), Some(closing)) => {
            let line = lines[opening + 1..closing]
                .iter()
                .rfind(|line| !line.text.trim().is_empty())?;
            let text = line.text.trim();
            let start = ClockTime::parse(text.strip_prefix("CLOCK: [")?.strip_suffix(']')?)?;
            let span = now.seconds() - start.seconds();
            if span < 0 {
                return None;
            }
            let span = if seconds {
                format!(
                    "{:02}:{:02}:{:02}",
                    span / 3_600,
                    span % 3_600 / 60,
                    span % 60
                )
            } else {
                format!("{:02}:{:02}", span / 3_600, span % 3_600 / 60)
            };
            let at = line.start + indent_of(line.text).len();
            Some(Replacement {
                range: SourceRange::new(at, at + text.len()),
                text: format!("{text}--[{stamp}] =>  {span}"),
            })
        }
        _ => None,
    }
}

/// How many `CLOCK:` lines a summary's tooltip lists.
pub const SUMMARY_CLOCK_LINES: usize = 10;

/// The time a block's logbook records, as Logseq shows it after the block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockSummary {
    /// The offset at the end of the block's first line.
    pub offset: usize,
    /// The total of the finished `CLOCK:` lines: `45s` under a minute, otherwise days,
    /// hours and minutes such as `1h20m` or `2d3m`.
    pub text: String,
    /// The finished `CLOCK:` lines, newest first, at most [`SUMMARY_CLOCK_LINES`].
    pub lines: Vec<String>,
}

/// The seconds a finished `CLOCK:` line records after `=>`: `01:25:09`, or `01:25` when
/// the garden writes no seconds. An open line, or a duration that is not two or three
/// numbers, records none.
fn clock_seconds(line: &str) -> Option<u64> {
    let (_, span) = line.strip_prefix("CLOCK:")?.rsplit_once("=>")?;
    let parts: Vec<u64> = span
        .trim()
        .split(':')
        .map(|part| {
            (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse().ok())
                .flatten()
        })
        .collect::<Option<_>>()?;
    match parts.as_slice() {
        [hours, minutes] => Some(hours * 3_600 + minutes * 60),
        [hours, minutes, seconds] => Some(hours * 3_600 + minutes * 60 + seconds),
        _ => None,
    }
}

/// A total of seconds as a summary shows it, or `None` for no time.
fn summary_text(seconds: u64) -> Option<String> {
    if seconds == 0 {
        return None;
    }
    if seconds < 60 {
        return Some(format!("{seconds}s"));
    }
    let minutes = seconds / 60;
    let mut text = String::new();
    for (amount, unit) in [
        (minutes / 1_440, "d"),
        (minutes % 1_440 / 60, "h"),
        (minutes % 60, "m"),
    ] {
        if amount > 0 {
            text.push_str(&format!("{amount}{unit}"));
        }
    }
    Some(text)
}

/// The summary of `block`, when its marker is `TODO`, `LATER` or `DONE` and its
/// `:LOGBOOK:` drawer holds finished `CLOCK:` lines that add up to some time.
fn clock_summary(source: &str, block: &TreeBlock) -> Option<ClockSummary> {
    let (_, title) = title_of(source, block).ok()?;
    if !matches!(marker_of(title), Some("TODO" | "LATER" | "DONE")) {
        return None;
    }
    let lines = own_lines(source, block);
    let first = lines.first()?;
    let opening = lines
        .iter()
        .skip(1)
        .position(|line| line.text.trim() == ":LOGBOOK:")?
        + 1;
    let mut total = 0;
    let mut clocks = Vec::new();
    for line in &lines[opening + 1..] {
        let text = line.text.trim();
        if text.eq_ignore_ascii_case(":END:") {
            break;
        }
        if let Some(seconds) = clock_seconds(text) {
            total += seconds;
            clocks.push(text.to_owned());
        }
    }
    clocks.reverse();
    clocks.truncate(SUMMARY_CLOCK_LINES);
    Some(ClockSummary {
        offset: first.end,
        text: summary_text(total)?,
        lines: clocks,
    })
}

/// Add the summary of each block of `blocks` and its children whose first line ends inside
/// `range`, in the order of the document.
fn summaries_of(
    source: &str,
    blocks: &[TreeBlock],
    range: SourceRange,
    found: &mut Vec<ClockSummary>,
) {
    for block in blocks {
        if block.range.end < range.start || range.end < block.range.start {
            continue;
        }
        if let Some(summary) = clock_summary(source, block)
            && range.start <= summary.offset
            && summary.offset <= range.end
        {
            found.push(summary);
        }
        summaries_of(source, &block.children, range, found);
    }
}

impl GardenIndex {
    /// The time each `TODO`, `LATER` or `DONE` block of a document records in its logbook,
    /// for the blocks whose first line ends inside `range`, in source order, as Logseq 0.10.15
    /// shows it after the block. The total adds the durations of the finished `CLOCK:`
    /// lines; a block whose lines add up to no time gets none. A garden that sets
    /// `:feature/enable-timetracking? false` gets none.
    pub fn clock_summaries(&self, path: &Path, range: SourceRange) -> Vec<ClockSummary> {
        let Some(document) = self.documents.get(path) else {
            return Vec::new();
        };
        if !self.settings.timetracking {
            return Vec::new();
        }
        let source = document.source();
        if !source.contains(":LOGBOOK:") {
            return Vec::new();
        }
        let tree = block_tree(source);
        let mut found = Vec::new();
        summaries_of(source, &tree.blocks, range, &mut found);
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u8, minute: u8, second: u8) -> ClockTime {
        ClockTime::new(JournalDate::new(2026, 12, 3).unwrap(), hour, minute, second).unwrap()
    }

    /// `source` after the edit that records `clock` in the logbook of its first block.
    fn applied(source: &str, clock: Clock, now: ClockTime, seconds: bool) -> Option<String> {
        let tree = block_tree(source);
        let edit = logbook_edit(source, &tree.blocks[0], clock, now, seconds)?;
        let mut text = source.to_owned();
        text.replace_range(edit.range.start..edit.range.end, &edit.text);
        Some(text)
    }

    #[test]
    fn a_stamp_reads_as_logseq_writes_it() {
        assert_eq!(at(15, 20, 11).stamp(true), "2026-12-03 Thu 15:20:11");
        assert_eq!(at(9, 5, 0).stamp(false), "2026-12-03 Thu 09:05");
        assert_eq!(
            ClockTime::parse("2026-12-03 Thu 15:20:11"),
            Some(at(15, 20, 11))
        );
        assert_eq!(
            ClockTime::parse("2026-12-03 Thu 15:20"),
            Some(at(15, 20, 0))
        );
        assert_eq!(ClockTime::parse("2026-12-03 Thu 25:20"), None);
        assert_eq!(ClockTime::parse("2026-12-03 15:20"), None);
    }

    #[test]
    fn a_task_that_starts_gets_a_logbook_after_its_properties() {
        let now = at(15, 20, 11);
        assert_eq!(
            applied("- DOING Sow\n- Next\n", Clock::In, now, true).unwrap(),
            "- DOING Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 15:20:11]\n  :END:\n- Next\n"
        );
        assert_eq!(
            applied(
                "\t- NOW Sow\n\t  id:: 1\n\t  SCHEDULED: <2026-12-04 Fri>\n\t  Some text\n\t\t- child\n",
                Clock::In,
                now,
                false
            )
            .unwrap(),
            "\t- NOW Sow\n\t  id:: 1\n\t  SCHEDULED: <2026-12-04 Fri>\n\t  :LOGBOOK:\n\t  CLOCK: [2026-12-03 Thu 15:20]\n\t  :END:\n\t  Some text\n\t\t- child\n"
        );
        // A file that ends without a line break.
        assert_eq!(
            applied("- DOING Sow", Clock::In, now, true).unwrap(),
            "- DOING Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 15:20:11]\n  :END:"
        );
    }

    #[test]
    fn a_task_that_starts_again_adds_a_line_to_its_logbook() {
        let source = "- DOING Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00\n  :END:\n";
        assert_eq!(
            applied(source, Clock::In, at(8, 0, 0), true).unwrap(),
            "- DOING Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00\n  CLOCK: [2026-12-03 Thu 08:00:00]\n  :END:\n"
        );
    }

    #[test]
    fn a_task_that_ends_closes_its_open_line() {
        let source = "- DONE Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 23:50:00]\n  :END:\n";
        assert_eq!(
            applied(source, Clock::Out, at(1, 15, 9), true).unwrap(),
            "- DONE Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 23:50:00]--[2026-12-03 Thu 01:15:09] =>  01:25:09\n  :END:\n"
        );
        assert_eq!(
            applied(source, Clock::Out, at(1, 15, 9), false).unwrap(),
            "- DONE Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 23:50:00]--[2026-12-03 Thu 01:15] =>  01:25\n  :END:\n"
        );
        // A closed line, no logbook, and an end before the start change nothing.
        let closed = applied(source, Clock::Out, at(1, 15, 9), true).unwrap();
        assert_eq!(applied(&closed, Clock::Out, at(2, 0, 0), true), None);
        assert_eq!(applied("- DONE Sow\n", Clock::Out, at(2, 0, 0), true), None);
        let later = "- DONE Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-04 Fri 10:00:00]\n  :END:\n";
        assert_eq!(applied(later, Clock::Out, at(2, 0, 0), true), None);
    }

    fn summaries(source: &str) -> Vec<(String, String, Vec<String>)> {
        let tree = block_tree(source);
        let mut found = Vec::new();
        summaries_of(
            source,
            &tree.blocks,
            SourceRange::new(0, source.len()),
            &mut found,
        );
        found
            .into_iter()
            .map(|summary| {
                let line_start = source[..summary.offset].rfind('\n').map_or(0, |n| n + 1);
                (
                    source[line_start..summary.offset].to_owned(),
                    summary.text,
                    summary.lines,
                )
            })
            .collect()
    }

    #[test]
    fn a_summary_adds_the_finished_clock_lines() {
        let source = "- DONE Sow\n  id:: 1\n  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00\n  CLOCK: [2026-12-03 Thu 08:00]--[2026-12-03 Thu 08:50] =>  00:50\n  :END:\n\t- LATER Water\n\t  :LOGBOOK:\n\t  CLOCK: [2026-12-03 Thu 08:00:00]--[2026-12-03 Thu 08:00:45] =>  00:00:45\n\t  CLOCK: [2026-12-03 Thu 09:00:00]\n\t  :END:\n";
        assert_eq!(
            summaries(source),
            [
                (
                    "- DONE Sow".to_owned(),
                    "1h20m".to_owned(),
                    vec![
                        "CLOCK: [2026-12-03 Thu 08:00]--[2026-12-03 Thu 08:50] =>  00:50"
                            .to_owned(),
                        "CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00"
                            .to_owned(),
                    ]
                ),
                (
                    "\t- LATER Water".to_owned(),
                    "45s".to_owned(),
                    vec![
                        "CLOCK: [2026-12-03 Thu 08:00:00]--[2026-12-03 Thu 08:00:45] =>  00:00:45"
                            .to_owned()
                    ]
                ),
            ]
        );
    }

    #[test]
    fn a_summary_needs_a_marker_and_some_time() {
        let logbook = "  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00\n  :END:\n";
        for first in [
            "- DOING Sow\n",
            "- NOW Sow\n",
            "- Sow\n",
            "- CANCELED Sow\n",
        ] {
            assert!(
                summaries(&format!("{first}{logbook}")).is_empty(),
                "{first}"
            );
        }
        assert_eq!(summaries(&format!("- TODO Sow\n{logbook}"))[0].1, "30m");
        assert_eq!(summaries(&format!("- ## DONE Sow\n{logbook}"))[0].1, "30m");
        // Only an open line, a zero duration, and no logbook.
        assert!(
            summaries("- DONE Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 10:00:00]\n  :END:\n")
                .is_empty()
        );
        assert!(summaries("- DONE Sow\n  :LOGBOOK:\n  CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:00:00] =>  00:00:00\n  :END:\n").is_empty());
        assert!(summaries("- DONE Sow\n").is_empty());
        // A line after `:END:` is not in the logbook.
        assert!(summaries("- DONE Sow\n  :LOGBOOK:\n  :END:\n  CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00\n").is_empty());
    }

    #[test]
    fn a_summary_writes_days_hours_minutes_or_seconds() {
        assert_eq!(summary_text(0), None);
        assert_eq!(summary_text(59).as_deref(), Some("59s"));
        assert_eq!(summary_text(60).as_deref(), Some("1m"));
        assert_eq!(summary_text(3_659).as_deref(), Some("1h"));
        assert_eq!(summary_text(90_180).as_deref(), Some("1d1h3m"));
        assert_eq!(
            clock_seconds("CLOCK: [a]--[b] =>  101:02:03"),
            Some(363_723)
        );
        assert_eq!(clock_seconds("CLOCK: [a]--[b] =>  01:x"), None);
        assert_eq!(clock_seconds("CLOCK: [a]"), None);
        assert_eq!(clock_seconds("CLOCK: [a]--[b] =>  1"), None);
    }
}
