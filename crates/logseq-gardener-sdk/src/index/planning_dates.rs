//! Dates after `SCHEDULED: <` and `DEADLINE: <`, as Logseq's date picker writes them.
//!
//! Logseq writes a planning date as `yyyy-MM-dd EEE`, such as `2026-12-04 Fri`, and adds a
//! time and a repeater after it when they are set: `<2026-12-04 Fri 10:00 .+1d>`.

use super::completion::{Candidate, CandidateKind, RelativeDay};
use crate::journals::{DateFormat, JournalDate};

/// How many days, from today on, a planning date offers before more is typed.
pub const PLANNING_DAYS: i64 = 14;

/// The keywords that start a planning line, each with the `<` that opens its date.
pub(super) const PLANNING_OPENERS: [&str; 2] = ["SCHEDULED: <", "DEADLINE: <"];

/// The date and weekday of a planning date.
fn written(date: JournalDate) -> String {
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
}
