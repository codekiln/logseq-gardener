//! The `:LOGBOOK:` drawer, where Logseq records when a task ran.
//!
//! While a garden tracks time, Logseq 0.10.15 writes `CLOCK: [2026-12-03 Thu 15:20:11]` into
//! a block's logbook when the task starts, and turns that line into
//! `CLOCK: [2026-12-03 Thu 15:20:11]--[2026-12-03 Thu 15:25:00] =>  00:04:49` when the task
//! is done. [`logbook_edit`] plans that edit for one block.

use super::completion::is_property_line;
use super::{Replacement, SourceRange, TreeBlock};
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

    /// The time as a `CLOCK:` line writes it: `2026-12-03 Thu 15:20:11`, or
    /// `2026-12-03 Thu 15:20` without seconds.
    fn stamp(self, seconds: bool) -> String {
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
    fn seconds(self) -> i64 {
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

/// The edit that records `clock` in the logbook of `block`, at `now`, or `None` when the
/// task ends and its logbook holds no open `CLOCK:` line to close.
///
/// A new logbook goes after the block's first line, its properties and its `SCHEDULED:`
/// and `DEADLINE:` lines, indented two spaces past the bullet.
pub(super) fn logbook_edit(
    source: &str,
    block: &TreeBlock,
    clock: Clock,
    now: ClockTime,
    seconds: bool,
) -> Option<Replacement> {
    let lines = own_lines(source, block);
    let first = lines.first()?;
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
    let stamp = now.stamp(seconds);
    match (clock, opening, closing) {
        // A new line at the end of the logbook.
        (Clock::In, Some(_), Some(closing)) => {
            let end = &lines[closing];
            let at = end.start;
            Some(Replacement {
                range: SourceRange::new(at, at),
                text: format!("{}CLOCK: [{stamp}]\n", indent_of(end.text)),
            })
        }
        // A new logbook after the first line, the properties and the planning lines.
        (Clock::In, _, _) => {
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
            let drawer = format!("{indent}:LOGBOOK:\n{indent}CLOCK: [{stamp}]\n{indent}:END:");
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
        // The last line of the logbook, when it is an open `CLOCK:` line.
        (Clock::Out, Some(opening), Some(closing)) => {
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
        (Clock::Out, _, _) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::block_tree;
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
}
