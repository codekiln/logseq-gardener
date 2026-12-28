//! A task whose planning date repeats, such as `SCHEDULED: <2026-12-04 Fri .+1d>`.
//!
//! When a click on the checkbox of such a task marks it done, Logseq 0.10.15 keeps the task
//! open and moves its dates forward instead, in
//! [`update-timestamps-content!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L676-L706).
//! [`repeat_step`] plans that edit; [`next_date`] follows
//! [`next-timestamp-text`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repeated.cljs#L84-L108)
//! for each kind of repeater.

use super::logbook::{Clock, ClockTime, logbook_edit, logbook_entry_edit};
use super::planning_dates::{planning_dates, written};
use super::task_markers::marker_edit;
use super::{Replacement, SourceRange, TreeBlock};
use crate::journals::{DateFormat, JournalDate};

/// How a repeater moves a date, by the mark before its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// `+`: one step after the date.
    Plus,
    /// `.+`: the first step after now.
    Dotted,
    /// `++`: one step after the date, unless the date is still ahead.
    DoublePlus,
}

impl Kind {
    fn mark(self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Dotted => ".+",
            Self::DoublePlus => "++",
        }
    }
}

/// The unit of a repeater: `h`, `d`, `w`, `m` or `y`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl Unit {
    fn letter(self) -> char {
        match self {
            Self::Hour => 'h',
            Self::Day => 'd',
            Self::Week => 'w',
            Self::Month => 'm',
            Self::Year => 'y',
        }
    }
}

/// A repeater such as `.+1d`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Repeater {
    kind: Kind,
    count: u32,
    unit: Unit,
}

impl Repeater {
    /// Read `+2w`, `.+1d` or `++3m`. A count of zero repeats nothing.
    fn parse(text: &str) -> Option<Self> {
        let (kind, rest) = if let Some(rest) = text.strip_prefix("++") {
            (Kind::DoublePlus, rest)
        } else if let Some(rest) = text.strip_prefix(".+") {
            (Kind::Dotted, rest)
        } else {
            (Kind::Plus, text.strip_prefix('+')?)
        };
        let unit = match rest.chars().last()? {
            'h' => Unit::Hour,
            'd' => Unit::Day,
            'w' => Unit::Week,
            'm' => Unit::Month,
            'y' => Unit::Year,
            _ => return None,
        };
        let digits = &rest[..rest.len() - 1];
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let count: u32 = digits.parse().ok()?;
        (count > 0).then_some(Self { kind, count, unit })
    }
}

/// A local date and time to the minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Moment {
    date: JournalDate,
    /// Minutes since midnight.
    minutes: u32,
}

impl Moment {
    fn seconds(self) -> i64 {
        self.date.unix_days() * 86_400 + i64::from(self.minutes) * 60
    }

    fn plus_minutes(self, minutes: i64) -> Self {
        let total = self.date.unix_days() * 1_440 + i64::from(self.minutes) + minutes;
        Self {
            date: JournalDate::from_unix_days(total.div_euclid(1_440)),
            minutes: total.rem_euclid(1_440) as u32,
        }
    }

    /// The same day of the month `months` later, or the month's last day when it is
    /// shorter, as `cljs-time`'s `plus` with `months` gives it.
    fn plus_months(self, months: u32) -> Self {
        let date = self.date;
        let index = i64::from(date.year()) * 12 + i64::from(date.month()) - 1 + i64::from(months);
        let (year, month) = (
            index.div_euclid(12) as i32,
            (index.rem_euclid(12) + 1) as u8,
        );
        let day = (1..=date.day())
            .rev()
            .find_map(|day| JournalDate::new(year, month, day))
            .expect("every month has a first day");
        Self { date: day, ..self }
    }

    fn plus(self, repeater: Repeater) -> Self {
        let count = i64::from(repeater.count);
        match repeater.unit {
            Unit::Hour => self.plus_minutes(count * 60),
            Unit::Day => self.plus_minutes(count * 1_440),
            Unit::Week => self.plus_minutes(count * 7 * 1_440),
            Unit::Month => self.plus_months(repeater.count),
            Unit::Year => self.plus_months(repeater.count.saturating_mul(12)),
        }
    }
}

/// A planning date that repeats: its date, its time when it has one, and its repeater.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Repeating {
    at: Moment,
    time: bool,
    repeater: Repeater,
}

impl Repeating {
    /// Read the text between `<` and `>` of a planning date: a `yyyy-MM-dd` date, then
    /// optionally its weekday and a time `HH:MM`, then a repeater. Any other text, such as a
    /// time range, makes no repeating date.
    fn parse(inside: &str) -> Option<Self> {
        let mut words = inside.split_whitespace().peekable();
        let date = DateFormat::parse("yyyy-MM-dd")
            .expect("a supported pattern")
            .read(words.next()?)?;
        if words
            .peek()
            .is_some_and(|word| word.chars().all(char::is_alphabetic))
        {
            words.next();
        }
        let mut minutes = 0;
        let mut time = false;
        if let Some((hour, minute)) = words.peek().and_then(|word| word.split_once(':')) {
            let number = |text: &str, len: std::ops::RangeInclusive<usize>, max: u32| {
                (len.contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| text.parse::<u32>().ok())
                    .flatten()
                    .filter(|value| *value < max)
            };
            minutes = number(hour, 1..=2, 24)? * 60 + number(minute, 2..=2, 60)?;
            time = true;
            words.next();
        }
        let repeater = Repeater::parse(words.next()?)?;
        if words.next().is_some() {
            return None;
        }
        Some(Self {
            at: Moment { date, minutes },
            time,
            repeater,
        })
    }

    /// The text Logseq writes between `<` and `>`: `2026-12-05 Sat 10:00 .+1d`.
    fn text(&self) -> String {
        let mut text = written(self.at.date);
        if self.time {
            text.push_str(&format!(
                " {:02}:{:02}",
                self.at.minutes / 60,
                self.at.minutes % 60
            ));
        }
        let Repeater { kind, count, unit } = self.repeater;
        text.push_str(&format!(" {}{count}{}", kind.mark(), unit.letter()));
        text
    }
}

/// The date that comes after `repeating` once the task is done at `now`, as Logseq's
/// `next-timestamp-text` moves it: `+` adds one step; `.+` adds steps until the date is
/// after now; `++` adds one step unless the date is still after now.
fn next_date(repeating: Repeating, now: ClockTime) -> Repeating {
    let now = now.seconds();
    let after_now = |moment: Moment| moment.seconds() > now;
    let start = repeating.at;
    let at = match repeating.repeater.kind {
        Kind::Plus => start.plus(repeating.repeater),
        Kind::Dotted => {
            let mut at = start.plus(repeating.repeater);
            while !after_now(at) {
                at = at.plus(repeating.repeater);
            }
            at
        }
        Kind::DoublePlus if after_now(start) => start,
        Kind::DoublePlus => start.plus(repeating.repeater),
    };
    Repeating { at, ..repeating }
}

/// What a click on the checkbox of a repeating task writes in place of `DONE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Repeat {
    /// The marker the task keeps: `TODO` for `DOING`, `LATER` for `NOW`, and otherwise the
    /// one it has.
    pub marker: &'static str,
    /// The edits, in the order of the document.
    pub edits: Vec<Replacement>,
    /// The date and weekday of the first repeating date, as it reads after the edit, such
    /// as `2026-12-05 Sat`.
    pub next: String,
}

/// The edit that a click on the checkbox of `block`, a task marked `from` whose first line's
/// text starts at `start`, writes when the block's `SCHEDULED:` or `DEADLINE:` date repeats.
/// `None` when neither date repeats.
///
/// Each repeating date moves to [`next_date`]. `DOING` goes back to `TODO` and `NOW` to
/// `LATER`, and any other marker stays. The block's open `CLOCK:` line closes, and its
/// logbook records `* State "DONE" from "<from>" [<now>]`, as Logseq does.
pub(super) fn repeat_step(
    source: &str,
    block: &TreeBlock,
    (start, rest): (usize, &str),
    from: &'static str,
    now: ClockTime,
    seconds: bool,
) -> Option<Repeat> {
    let own_end = block
        .children
        .first()
        .map_or(block.range.end, |child| child.range.start)
        .min(source.len());
    let own = &source[block.range.start..own_end];
    let mut dates = Vec::new();
    // Logseq reads one `SCHEDULED:` and one `DEADLINE:` date for a block.
    for opener in ["SCHEDULED: ", "DEADLINE: "] {
        let found = planning_dates(own)
            .into_iter()
            .find(|planning| own[..planning.range.start].ends_with(opener));
        if let Some(planning) = found
            && let Some(repeating) = Repeating::parse(planning.inside)
        {
            let at = block.range.start + planning.inside_start;
            dates.push((
                SourceRange::new(at, at + planning.inside.len()),
                next_date(repeating, now).text(),
            ));
        }
    }
    dates.sort_by_key(|(range, _)| range.start);
    let next = dates.first()?.1.clone();
    let marker = match from {
        "DOING" => "TODO",
        "NOW" => "LATER",
        other => other,
    };
    let mut edits = Vec::new();
    if marker != from {
        edits.push(marker_edit(start, rest, Some(marker)));
    }
    edits.extend(
        dates
            .into_iter()
            .map(|(range, text)| Replacement { range, text }),
    );
    edits.extend(logbook_edit(source, block, Clock::Out, now, seconds));
    let entry = format!("* State \"DONE\" from \"{from}\" [{}]", now.stamp(false));
    edits.extend(logbook_entry_edit(source, block, &entry));
    edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
    Some(Repeat {
        marker,
        edits,
        next: next.split(' ').take(2).collect::<Vec<_>>().join(" "),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::block_tree;
    use crate::index::task_markers::{marker_of, title_of};

    fn at(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> ClockTime {
        ClockTime::new(JournalDate::new(year, month, day).unwrap(), hour, minute, 0).unwrap()
    }

    /// 2026-12-28, a Monday, at 10:30.
    fn now() -> ClockTime {
        at(2026, 12, 28, 10, 30)
    }

    /// The text between `<` and `>` after the task is done at `now`.
    fn next(inside: &str, now: ClockTime) -> String {
        next_date(Repeating::parse(inside).unwrap(), now).text()
    }

    #[test]
    fn a_repeater_reads_as_logseq_writes_it() {
        assert_eq!(
            Repeater::parse(".+1d"),
            Some(Repeater {
                kind: Kind::Dotted,
                count: 1,
                unit: Unit::Day
            })
        );
        assert_eq!(Repeater::parse("++12m").unwrap().kind, Kind::DoublePlus);
        assert_eq!(Repeater::parse("+2w").unwrap().unit, Unit::Week);
        for wrong in ["1d", "+d", "+0d", "+1x", ".+1", "+-1d"] {
            assert_eq!(Repeater::parse(wrong), None, "{wrong}");
        }
        assert!(Repeating::parse("2026-12-04 Fri").is_none());
        assert!(Repeating::parse("2026-12-04 Fri 10:00-11:00 +1d").is_none());
        assert!(Repeating::parse("2026-12-04 Fri +1d -2d").is_none());
        assert!(Repeating::parse("2026-12-04 +1d").is_some());
    }

    #[test]
    fn plus_adds_one_step() {
        assert_eq!(next("2026-12-04 Fri +1d", now()), "2026-12-05 Sat +1d");
        assert_eq!(next("2026-12-04 Fri +2w", now()), "2026-12-18 Fri +2w");
        assert_eq!(
            next("2026-12-04 Fri 9:05 +3h", now()),
            "2026-12-04 Fri 12:05 +3h"
        );
        assert_eq!(
            next("2026-12-31 Thu 23:00 +2h", now()),
            "2027-01-01 Fri 01:00 +2h"
        );
    }

    #[test]
    fn a_month_keeps_its_day_or_takes_the_last_one() {
        assert_eq!(next("2026-01-31 Sat +1m", now()), "2026-02-28 Sat +1m");
        assert_eq!(next("2026-11-15 Sun +3m", now()), "2027-02-15 Mon +3m");
        assert_eq!(next("2028-02-29 Tue +1y", now()), "2029-02-28 Wed +1y");
    }

    #[test]
    fn dotted_moves_past_now() {
        assert_eq!(next("2026-12-04 Fri .+1d", now()), "2026-12-29 Tue .+1d");
        // Today at midnight is before now, so the date moves to tomorrow.
        assert_eq!(next("2026-12-28 Mon .+1d", now()), "2026-12-29 Tue .+1d");
        assert_eq!(
            next("2026-12-27 Sun 11:00 .+1d", now()),
            "2026-12-28 Mon 11:00 .+1d"
        );
        assert_eq!(next("2026-12-01 Tue .+1w", now()), "2026-12-29 Tue .+1w");
        assert_eq!(next("2026-01-31 Sat .+1m", now()), "2027-01-28 Thu .+1m");
        // A date ahead of now still moves one step.
        assert_eq!(next("2027-01-10 Sun .+1d", now()), "2027-01-11 Mon .+1d");
    }

    #[test]
    fn double_plus_keeps_a_date_ahead() {
        assert_eq!(next("2027-01-10 Sun ++1w", now()), "2027-01-10 Sun ++1w");
        assert_eq!(next("2026-12-04 Fri ++1w", now()), "2026-12-11 Fri ++1w");
    }

    /// `source` after a click on its first block's checkbox at `now`.
    fn clicked(source: &str, seconds: bool) -> Option<(String, String)> {
        let tree = block_tree(source);
        let block = &tree.blocks[0];
        let title = title_of(source, block).unwrap();
        let from = marker_of(title.1).unwrap();
        let repeat = repeat_step(source, block, title, from, now(), seconds)?;
        let mut text = source.to_owned();
        for edit in repeat.edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        Some((text, repeat.next))
    }

    #[test]
    fn a_repeating_task_stays_open_and_moves_forward() {
        let (text, next) = clicked(
            "- TODO Water plants\n  SCHEDULED: <2026-12-04 Fri .+1d>\n- Next\n",
            true,
        )
        .unwrap();
        assert_eq!(
            text,
            "- TODO Water plants\n  SCHEDULED: <2026-12-29 Tue .+1d>\n  :LOGBOOK:\n  * State \"DONE\" from \"TODO\" [2026-12-28 Mon 10:30]\n  :END:\n- Next\n"
        );
        assert_eq!(next, "2026-12-29 Tue");
    }

    #[test]
    fn a_started_task_goes_back_and_its_clock_closes() {
        let source = "\t- DOING Review\n\t  SCHEDULED: <2026-12-21 Mon 09:00 +1w>\n\t  DEADLINE: <2026-12-25 Fri ++1w>\n\t  :LOGBOOK:\n\t  CLOCK: [2026-12-28 Mon 10:00:00]\n\t  :END:\n\t\t- child\n";
        let (text, next) = clicked(source, true).unwrap();
        assert_eq!(
            text,
            "\t- TODO Review\n\t  SCHEDULED: <2026-12-28 Mon 09:00 +1w>\n\t  DEADLINE: <2027-01-01 Fri ++1w>\n\t  :LOGBOOK:\n\t  CLOCK: [2026-12-28 Mon 10:00:00]--[2026-12-28 Mon 10:30:00] =>  00:30:00\n\t  * State \"DONE\" from \"DOING\" [2026-12-28 Mon 10:30]\n\t  :END:\n\t\t- child\n"
        );
        assert_eq!(next, "2026-12-28 Mon");
        let (text, _) = clicked("- NOW Read\n  DEADLINE: <2026-12-27 Sun +1d>", false).unwrap();
        assert_eq!(
            text,
            "- LATER Read\n  DEADLINE: <2026-12-28 Mon +1d>\n  :LOGBOOK:\n  * State \"DONE\" from \"NOW\" [2026-12-28 Mon 10:30]\n  :END:"
        );
    }

    #[test]
    fn a_task_without_a_repeater_is_not_repeated() {
        assert_eq!(
            clicked("- TODO Pie\n  SCHEDULED: <2026-12-04 Fri>\n", true),
            None
        );
        assert_eq!(clicked("- TODO Pie\n", true), None);
        // A date in a child block is the child's.
        assert_eq!(
            clicked(
                "- TODO Pie\n\t- TODO Crust\n\t  SCHEDULED: <2026-12-04 Fri +1d>\n",
                true
            ),
            None
        );
    }
}
