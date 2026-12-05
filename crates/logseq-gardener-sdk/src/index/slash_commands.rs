//! Logseq's `/` commands that write text where the cursor is, such as `/Today`,
//! `/Underline` and `/Query`.
//!
//! Logseq 0.10.15 lists its commands after `/` and filters them with its fuzzy search as
//! letters follow ([`commands-map` in `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L218-L310)).
//! The commands here are the ones that write text and nothing else. Commands that open a
//! picker or change the whole block, such as the headings, task markers and `Date picker`,
//! are left out.

use super::GardenIndex;
use super::block_commands::ranked;
use super::completion::{Candidate, CandidateKind, RelativeDay};
use super::logbook::ClockTime;

/// What a command writes.
#[derive(Clone, Copy)]
enum Writes {
    /// Text, with the cursor at a byte offset in it, as Logseq's `:backward-pos` puts it.
    Text(&'static str, usize),
    /// A link to the journal of a day.
    Day(RelativeDay),
    /// The time of day, `HH:MM`.
    Time,
}

/// Each command's name and what it writes, in Logseq's order.
const SLASH_COMMANDS: [(&str, Writes); 14] = [
    ("Page reference", Writes::Text("[[]]", 2)),
    ("Page embed", Writes::Text("{{embed [[]]}}", 10)),
    ("Block reference", Writes::Text("(())", 2)),
    ("Block embed", Writes::Text("{{embed (())}}", 10)),
    ("Underline", Writes::Text("<ins></ins>", 5)),
    ("Tomorrow", Writes::Day(RelativeDay::Tomorrow)),
    ("Yesterday", Writes::Day(RelativeDay::Yesterday)),
    ("Today", Writes::Day(RelativeDay::Today)),
    ("Current time", Writes::Time),
    ("Query", Writes::Text("{{query }}", 8)),
    ("Query function", Writes::Text("{{function }}", 11)),
    ("Embed HTML", Writes::Text("@@html: @@", 8)),
    ("Embed Video URL", Writes::Text("{{video }}", 8)),
    ("Embed Twitter tweet", Writes::Text("{{tweet }}", 8)),
];

impl GardenIndex {
    /// The `/` commands whose names match `typed`, best first, and every command in
    /// Logseq's order when nothing is typed. Without `now`, the commands that write a day
    /// or the time are left out.
    pub(super) fn slash_command_candidates(
        &self,
        typed: &str,
        now: Option<ClockTime>,
    ) -> Vec<Candidate> {
        let commands: Vec<(&str, Writes)> = SLASH_COMMANDS
            .into_iter()
            .filter(|(_, writes)| now.is_some() || matches!(writes, Writes::Text(..)))
            .collect();
        ranked(commands.iter().map(|(name, _)| *name), typed)
            .into_iter()
            .map(|at| {
                let (name, writes) = commands[at];
                let (insert, cursor) = match (writes, now) {
                    (Writes::Text(text, cursor), _) => (text.to_owned(), Some(cursor)),
                    (Writes::Day(day), Some(now)) => (
                        format!("[[{}]]", self.journal_title(day.date(now.date()))),
                        None,
                    ),
                    (Writes::Time, Some(now)) => {
                        (format!("{:02}:{:02}", now.hour(), now.minute()), None)
                    }
                    _ => unreachable!("the commands without `now` were left out"),
                };
                Candidate {
                    kind: CandidateKind::SlashCommand,
                    label: name.to_owned(),
                    insert,
                    // The replaced text starts with the `/`, and a client matches the filter
                    // text against it.
                    filter: format!("/{name}"),
                    day: None,
                    page: None,
                    uses: None,
                    write_id: None,
                    cursor,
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

    #[test]
    fn offers_every_command_in_logseqs_order_after_a_bare_slash() {
        let index = GardenIndex::empty(std::path::Path::new("garden"));
        let all = index.slash_command_candidates("", now());
        assert_eq!(all.len(), SLASH_COMMANDS.len());
        assert_eq!(labels(&all)[..2], ["Page reference", "Page embed"]);
        // Without the time, the days and the time are left out.
        let text = index.slash_command_candidates("", None);
        assert_eq!(text.len(), SLASH_COMMANDS.len() - 4);
        assert!(!labels(&text).contains(&"Today"));
    }

    #[test]
    fn matches_names_by_fuzzy_search() {
        let index = GardenIndex::empty(std::path::Path::new("garden"));
        let first = |typed: &str| {
            index.slash_command_candidates(typed, now())[0]
                .label
                .clone()
        };
        assert_eq!(first("tod"), "Today");
        assert_eq!(first("under"), "Underline");
        assert_eq!(first("query"), "Query");
        assert_eq!(first("curr"), "Current time");
        assert!(index.slash_command_candidates("zzz", now()).is_empty());
    }

    #[test]
    fn writes_text_with_the_cursor_where_logseq_puts_it() {
        let index = GardenIndex::empty(std::path::Path::new("garden"));
        let written = |typed: &str| {
            let candidate = index.slash_command_candidates(typed, now()).remove(0);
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
}
