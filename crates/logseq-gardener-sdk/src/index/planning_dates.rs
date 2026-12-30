//! Dates after `SCHEDULED: <` and `DEADLINE: <`, as Logseq's date picker writes them.
//!
//! Logseq writes a planning date as `yyyy-MM-dd EEE`, such as `2026-12-04 Fri`, and adds a
//! time and a repeater after it when they are set: `<2026-12-04 Fri 10:00 .+1d>`.

use std::path::Path;

use super::completion::{Candidate, CandidateKind, RelativeDay};
use super::task_markers::{block_at, marker_of};
use super::{GardenIndex, SourceRange, block_tree};
use crate::journals::{DateFormat, JournalDate};

/// How many days, from today on, a planning date offers before more is typed.
pub const PLANNING_DAYS: i64 = 14;

/// The keywords that start a planning line, each with the `<` that opens its date.
pub(super) const PLANNING_OPENERS: [&str; 2] = ["SCHEDULED: <", "DEADLINE: <"];

/// The date and weekday of a planning date.
pub(super) fn written(date: JournalDate) -> String {
    DateFormat::parse("yyyy-MM-dd EEE")
        .expect("a supported pattern")
        .format(date)
}

/// The candidates for a planning date. With a `today`, the days from today on come in
/// order, and the typed text keeps those whose date or weekday starts with it; a typed
/// `tod`, `tom` or `yes` keeps that day alone. A typed `yyyy-MM-dd` offers that date with
/// its weekday first. `close` adds the `>` that ends the date.
pub(super) fn date_candidates(
    typed: &str,
    today: Option<JournalDate>,
    close: bool,
) -> Vec<Candidate> {
    let candidate = |date: JournalDate, filter: Option<&str>, day: Option<RelativeDay>| {
        let label = written(date);
        Candidate {
            kind: CandidateKind::Date,
            insert: if close {
                format!("{label}>")
            } else {
                label.clone()
            },
            filter: filter.map_or_else(|| label.clone(), str::to_owned),
            label,
            day,
            page: None,
            uses: None,
            write_id: None,
            cursor: None,
            block_edits: Vec::new(),
            block_text: None,
            second_stop: None,
        }
    };
    let mut candidates = Vec::new();
    let typed_date = DateFormat::parse("yyyy-MM-dd")
        .expect("a supported pattern")
        .read(typed);
    if let Some(date) = typed_date {
        candidates.push(candidate(date, Some(typed), None));
    }
    let Some(today) = today else {
        return candidates;
    };
    let day_of = |date: JournalDate| {
        RelativeDay::ALL
            .into_iter()
            .find(|day| day.date(today) == date)
    };
    if let Some(day) = RelativeDay::typed(typed) {
        let date = day.date(today);
        if typed_date != Some(date) {
            candidates.push(candidate(date, Some(typed), Some(day)));
        }
        return candidates;
    }
    let lower = typed.to_lowercase();
    for ahead in 0..PLANNING_DAYS {
        let date = JournalDate::from_unix_days(today.unix_days() + ahead);
        if typed_date == Some(date) {
            continue;
        }
        let label = written(date);
        let weekday = label.rsplit(' ').next().unwrap_or_default().to_lowercase();
        if label.starts_with(&lower) {
            candidates.push(candidate(date, None, day_of(date)));
        } else if !lower.is_empty() && weekday.starts_with(&lower) {
            candidates.push(candidate(date, Some(typed), day_of(date)));
        }
    }
    candidates
}

/// A planning date whose weekday names another day than its date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct WrongWeekday {
    /// The date, `yyyy-MM-dd`.
    pub date: String,
    /// The weekday as written.
    pub written: String,
    /// The date's weekday, as Logseq writes it.
    pub right: String,
    /// The written weekday's place in the text.
    pub range: SourceRange,
}

/// A planning date as written: the `<…>` after `SCHEDULED: ` or `DEADLINE: `.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PlanningDate<'a> {
    /// The text between `<` and `>`.
    pub inside: &'a str,
    /// The place of `inside` in the text.
    pub inside_start: usize,
    /// The place of the date in the text, from `<` through `>`.
    pub range: SourceRange,
}

/// The planning dates in `text`, in source order. A planning date is the `<…>` after
/// `SCHEDULED: ` or `DEADLINE: ` at the start of a line that is not a bullet, outside a
/// fenced code block.
pub(super) fn planning_dates(text: &str) -> Vec<PlanningDate<'_>> {
    let mut found = Vec::new();
    let mut fenced = false;
    for line in text.split('\n') {
        let body = line.trim_start();
        // A fence opens on a bullet's first line as well as on a line of its own.
        let fence = body.strip_prefix("- ").unwrap_or(body).trim_start();
        if fence.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let Some(after) = PLANNING_OPENERS
            .iter()
            .find_map(|opener| body.strip_prefix(opener))
        else {
            continue;
        };
        let Some(end) = after.find('>') else {
            continue;
        };
        // `after` is a slice of `text`, so its address gives its offset.
        let inside_start = after.as_ptr() as usize - text.as_ptr() as usize;
        found.push(PlanningDate {
            inside: &after[..end],
            inside_start,
            range: SourceRange::new(inside_start - 1, inside_start + end + 1),
        });
    }
    found
}

/// A block in the list of blocks scheduled or due in the coming days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedBlock<'a> {
    /// The block's file, relative to the garden root.
    pub path: &'a Path,
    /// The place of the bullet's `-`.
    pub start: usize,
    /// The end of the bullet's line.
    pub line_end: usize,
    /// The first line's text after the bullet.
    pub title: &'a str,
    /// Each planning date of the block as written, such as `SCHEDULED: <2026-12-04 Fri>`.
    pub dates: Vec<&'a str>,
}

/// A planning date of a block: as written, its day, and whether it has a repeater.
type BlockDate<'a> = (&'a str, Option<JournalDate>, bool);

/// The markers of a block Logseq leaves out of the list: a finished task.
const FINISHED: [&str; 3] = ["DONE", "CANCELED", "CANCELLED"];

/// Whether the text inside a planning date's brackets holds a repeater, such as `.+1d`,
/// `++2w` or `+1m`, which makes Logseq mark the block repeated.
fn has_repeater(inside: &str) -> bool {
    inside.split_whitespace().skip(1).any(|word| {
        let rest = word
            .strip_prefix(".+")
            .or_else(|| word.strip_prefix("++"))
            .or_else(|| word.strip_prefix('+'));
        // An org-habit repeater, such as `.+2d/3d`, writes its limit after a `/`.
        let rest = rest.map(|rest| rest.split('/').next().unwrap_or(rest));
        rest.and_then(|rest| rest.strip_suffix(['h', 'd', 'w', 'm', 'y']))
            .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
    })
}

impl GardenIndex {
    /// The blocks Logseq 0.10.15 lists under "SCHEDULED AND DEADLINE" on the journal of
    /// `today`: each block with a planning date `d` no later than `today` plus
    /// `:scheduled/future-days`, where `d` is `today` or later or the block repeats, and
    /// whose marker is not `DONE`, `CANCELED` or `CANCELLED`. A block without a marker
    /// counts. The blocks come in path order and then source order.
    pub fn scheduled_and_deadlines(&self, today: JournalDate) -> Vec<PlannedBlock<'_>> {
        let iso = DateFormat::parse("yyyy-MM-dd").expect("a supported pattern");
        let last = today
            .unix_days()
            .saturating_add(self.settings.scheduled_future_days);
        let mut found = Vec::new();
        for document in self.documents.values() {
            if document.planning_dates.is_empty() {
                continue;
            }
            let source = document.source();
            let tree = block_tree(source);
            // Each block's start, with its planning dates.
            let mut blocks: Vec<(usize, Vec<BlockDate<'_>>)> = Vec::new();
            for planning in planning_dates(source) {
                let Some(block) = block_at(&tree.blocks, planning.range.start) else {
                    continue;
                };
                let line_start = source[..planning.range.start]
                    .rfind('\n')
                    .map_or(0, |n| n + 1);
                let written = source[line_start..planning.range.end].trim_start();
                let date = planning
                    .inside
                    .split_whitespace()
                    .next()
                    .and_then(|date| iso.read(date));
                let entry = (written, date, has_repeater(planning.inside));
                match blocks
                    .iter_mut()
                    .find(|(start, _)| *start == block.range.start)
                {
                    // Logseq keeps one date of each kind for a block: the last one written.
                    Some((_, dates)) => {
                        let keyword = |text: &str| text.split(':').next().map(str::to_owned);
                        dates.retain(|(other, ..)| keyword(other) != keyword(written));
                        dates.push(entry);
                    }
                    None => blocks.push((block.range.start, vec![entry])),
                }
            }
            for (start, dates) in blocks {
                let line_end = source[start..]
                    .find('\n')
                    .map_or(source.len(), |n| start + n);
                let line = source[start..line_end].trim_end_matches('\r');
                let title = line.trim_start().strip_prefix('-').unwrap_or(line).trim();
                let marker = title_at_marker(source, start);
                if marker.is_some_and(|marker| FINISHED.contains(&marker)) {
                    continue;
                }
                let repeats = dates.iter().any(|(_, _, repeats)| *repeats);
                let listed = dates.iter().filter_map(|(_, date, _)| *date).any(|date| {
                    let day = date.unix_days();
                    day <= last && (repeats || day >= today.unix_days())
                });
                if listed {
                    found.push(PlannedBlock {
                        path: document.path(),
                        start: start + line.len() - line.trim_start().len(),
                        line_end: start + line.len(),
                        title,
                        dates: dates.into_iter().map(|(written, ..)| written).collect(),
                    });
                }
            }
        }
        found
    }
}

/// The task marker of the block whose bullet's line starts at `start`.
fn title_at_marker(source: &str, start: usize) -> Option<&'static str> {
    super::task_markers::title_at(source, start)
        .ok()
        .and_then(|(_, text)| marker_of(text))
}

/// Each planning date in `text` whose text starts with a `yyyy-MM-dd` date, as
/// [`planning_dates`] finds them, with that date. The range runs from `<` through `>`.
pub(super) fn dated_planning_dates(text: &str) -> Vec<(SourceRange, JournalDate)> {
    let iso = DateFormat::parse("yyyy-MM-dd").expect("a supported pattern");
    planning_dates(text)
        .into_iter()
        .filter_map(|planning| {
            let date = iso.read(planning.inside.split_whitespace().next()?)?;
            Some((planning.range, date))
        })
        .collect()
}

/// The date of the planning date at `offset` of `text`, with the planning date's range. The
/// offset may be anywhere from `<` through `>`, or just after `>`. `None` when no planning
/// date is there, or when its text does not start with a `yyyy-MM-dd` date.
pub(super) fn planning_date_at(text: &str, offset: usize) -> Option<(SourceRange, JournalDate)> {
    let iso = DateFormat::parse("yyyy-MM-dd").expect("a supported pattern");
    let planning = planning_dates(text)
        .into_iter()
        .find(|planning| planning.range.start <= offset && offset <= planning.range.end)?;
    let date = iso.read(planning.inside.split_whitespace().next()?)?;
    Some((planning.range, date))
}

/// The planning dates in `text` whose weekday names another day than the date, in source
/// order, as [`planning_dates`] finds them. A weekday that differs from the right one only
/// in case names the right day.
pub(super) fn wrong_weekdays(text: &str) -> Vec<WrongWeekday> {
    let iso = DateFormat::parse("yyyy-MM-dd").expect("a supported pattern");
    let mut found = Vec::new();
    for planning in planning_dates(text) {
        let mut words = planning.inside.split_whitespace();
        let (Some(date_text), Some(weekday)) = (words.next(), words.next()) else {
            continue;
        };
        if !weekday.chars().all(char::is_alphabetic) {
            continue;
        }
        let Some(date) = iso.read(date_text) else {
            continue;
        };
        let right = written(date)
            .rsplit(' ')
            .next()
            .unwrap_or_default()
            .to_owned();
        if weekday.eq_ignore_ascii_case(&right) {
            continue;
        }
        // `weekday` is a slice of `planning.inside`, so its address gives its offset.
        let at =
            planning.inside_start + (weekday.as_ptr() as usize - planning.inside.as_ptr() as usize);
        found.push(WrongWeekday {
            date: date_text.to_owned(),
            written: weekday.to_owned(),
            right,
            range: SourceRange::new(at, at + weekday.len()),
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::{CompletionKind, completion_context};

    /// Thursday, 2026-12-03.
    fn today() -> JournalDate {
        JournalDate::new(2026, 12, 3).unwrap()
    }

    fn labels(candidates: &[Candidate]) -> Vec<&str> {
        candidates
            .iter()
            .map(|candidate| candidate.label.as_str())
            .collect()
    }

    /// The context at `|` in `text`, its typed text, and the text it replaces.
    fn context(text: &str) -> Option<(CompletionKind, String, String)> {
        let offset = text.find('|').unwrap();
        let text = text.replace('|', "");
        completion_context(&text, offset).map(|context| {
            (
                context.kind,
                context.typed,
                context.replace.text(&text).to_owned(),
            )
        })
    }

    #[test]
    fn reads_the_date_after_scheduled_and_deadline() {
        let open = CompletionKind::PlanningDate { close: true };
        assert_eq!(
            context("- TODO Sow\n  SCHEDULED: <|"),
            Some((open.clone(), String::new(), String::new()))
        );
        assert_eq!(
            context("- TODO Sow\n\tDEADLINE: <2026-1|"),
            Some((open.clone(), "2026-1".into(), "2026-1".into()))
        );
        // A closing `>` after the cursor, as an editor that pairs `<` writes it.
        assert_eq!(
            context("  SCHEDULED: <|>"),
            Some((open.clone(), String::new(), ">".into()))
        );
        assert_eq!(
            context("  SCHEDULED: <2026-12|-04 Fri>"),
            Some((open, "2026-12".into(), "2026-12-04 Fri>".into()))
        );
        // A time and a repeater stay: the date and weekday are replaced without the `>`.
        assert_eq!(
            context("  SCHEDULED: <2026-12|-04 Fri 10:00 .+1d>"),
            Some((
                CompletionKind::PlanningDate { close: false },
                "2026-12".into(),
                "2026-12-04 Fri".into()
            ))
        );
    }

    #[test]
    fn leaves_other_text_alone() {
        assert_eq!(context("- SCHEDULED: <|"), None);
        assert_eq!(context("  scheduled: <|"), None);
        assert_eq!(context("  SCHEDULED: <2026-12-04 F|"), None);
        assert_eq!(context("  SCHEDULED: <2026-12-04 Fri> |"), None);
    }

    #[test]
    fn offers_two_weeks_from_today() {
        let found = date_candidates("", Some(today()), true);
        assert_eq!(found.len(), 14);
        assert_eq!(
            labels(&found[..3]),
            ["2026-12-03 Thu", "2026-12-04 Fri", "2026-12-05 Sat"]
        );
        assert_eq!(found[0].insert, "2026-12-03 Thu>");
        assert_eq!(found[0].day, Some(RelativeDay::Today));
        assert_eq!(found[1].day, Some(RelativeDay::Tomorrow));
        assert_eq!(found[2].day, None);
        assert_eq!(found[13].label, "2026-12-16 Wed");
        assert_eq!(
            date_candidates("", Some(today()), false)[0].insert,
            "2026-12-03 Thu"
        );
    }

    #[test]
    fn keeps_the_days_the_typed_text_starts() {
        assert_eq!(
            labels(&date_candidates("2026-12-1", Some(today()), true)),
            [
                "2026-12-10 Thu",
                "2026-12-11 Fri",
                "2026-12-12 Sat",
                "2026-12-13 Sun",
                "2026-12-14 Mon",
                "2026-12-15 Tue",
                "2026-12-16 Wed"
            ]
        );
        let fridays = date_candidates("fr", Some(today()), true);
        assert_eq!(labels(&fridays), ["2026-12-04 Fri", "2026-12-11 Fri"]);
        assert_eq!(fridays[0].filter, "fr");
        let tomorrow = date_candidates("tom", Some(today()), true);
        assert_eq!(labels(&tomorrow), ["2026-12-04 Fri"]);
        assert_eq!(tomorrow[0].filter, "tom");
        assert_eq!(tomorrow[0].day, Some(RelativeDay::Tomorrow));
    }

    #[test]
    fn writes_the_weekday_of_a_typed_date() {
        let found = date_candidates("2026-12-25", Some(today()), true);
        assert_eq!(labels(&found), ["2026-12-25 Fri"]);
        assert_eq!(found[0].insert, "2026-12-25 Fri>");
        // A date within the two weeks comes once.
        assert_eq!(
            labels(&date_candidates("2026-12-04", Some(today()), true)),
            ["2026-12-04 Fri"]
        );
        // Without a today, only a typed date.
        assert!(date_candidates("", None, true).is_empty());
        assert_eq!(
            labels(&date_candidates("2027-01-01", None, true)),
            ["2027-01-01 Fri"]
        );
    }

    #[test]
    fn finds_a_weekday_that_names_another_day() {
        let text = "- TODO Sow\n  SCHEDULED: <2026-12-04 Mon>\n  DEADLINE: <2026-12-05 Sat 10:00 .+1d>\n- DONE Reap\n\tDEADLINE: <2026-12-06 tue 09:00>\n";
        let found = wrong_weekdays(text);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].date, "2026-12-04");
        assert_eq!(found[0].written, "Mon");
        assert_eq!(found[0].right, "Fri");
        assert_eq!(found[0].range.text(text), "Mon");
        assert_eq!(found[1].written, "tue");
        assert_eq!(found[1].right, "Sun");
        assert_eq!(found[1].range.text(text), "tue");
    }

    #[test]
    fn leaves_right_and_unread_weekdays_alone() {
        let text = "- SCHEDULED: <2026-12-04 Mon>\n  SCHEDULED: <2026-12-04 fri>\n  SCHEDULED: <2026-12-04>\n  SCHEDULED: <2026-13-04 Mon>\n  SCHEDULED: <2026-12-04 Mon\n  ```\n  SCHEDULED: <2026-12-04 Mon>\n  ```\n  Note SCHEDULED: <2026-12-04 Mon>\n";
        assert_eq!(wrong_weekdays(text), []);
    }

    #[test]
    fn a_fence_on_a_bullet_line_opens_a_code_block() {
        let text = "- ```\n  SCHEDULED: <2026-12-04 Mon>\n  ```\n- TODO Sow\n  SCHEDULED: <2026-12-04 Mon>\n";
        let found = wrong_weekdays(text);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].range.start, text.rfind("Mon").unwrap());
    }

    #[test]
    fn reads_the_date_at_an_offset() {
        let text = "- TODO Sow\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>\n  DEADLINE: <soon>\n";
        let open = text.find('<').unwrap();
        let close = text.find('>').unwrap();
        let friday = JournalDate::new(2026, 12, 4).unwrap();
        for offset in [open, open + 5, close, close + 1] {
            let (range, date) = planning_date_at(text, offset).unwrap();
            assert_eq!(range.text(text), "<2026-12-04 Fri 10:00 .+1w>");
            assert_eq!(date, friday);
        }
        assert_eq!(planning_date_at(text, open - 1), None);
        assert_eq!(planning_date_at(text, text.find("soon").unwrap()), None);
        assert_eq!(planning_date_at(text, 3), None);
    }
}
