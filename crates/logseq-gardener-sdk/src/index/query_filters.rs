//! Completion inside a simple query: the filter names after `(` in `{{query`, and each
//! filter's values after its name.
//!
//! Logseq 0.10.15 draws a query builder under a simple query. Its `+` button lists the
//! filters and the operators ([`builder.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/query/builder.cljs#L11-L25)),
//! and choosing one lists its values ([`query-filter-picker`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/builder.cljs#L120-L215)).
//! Here the same lists are the completion menu, and each name is spelled as the query text
//! writes it, as the query parser reads it ([`query_dsl.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L377-L450)).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::block_commands::ranked;
use super::completion::{
    Candidate, CandidateKind, CompletionContext, CompletionKind, counted, list_entries,
};
use super::{GardenIndex, SourceRange};
use crate::journals::JournalDate;
use crate::query::leading_properties;

/// Each filter's name, an example of it and what it matches: the builder's block filters,
/// its page filters and its operators, in its order, then `sort-by`, which the parser reads.
/// The builder's "page reference" and "full text search" are written `[[name]]` and
/// `"words"`, with no name to complete.
const FILTERS: [(&str, &str, &str); 14] = [
    (
        "property",
        "(property type book)",
        "Blocks with this property, or with this property and value.",
    ),
    (
        "task",
        "(task TODO DOING)",
        "Blocks whose task marker is one of these.",
    ),
    (
        "priority",
        "(priority A)",
        "Blocks whose priority is one of these.",
    ),
    ("page", "(page [[Garden]])", "Blocks on this page."),
    (
        "between",
        "(between -7d today)",
        "Blocks on journals between these days.",
    ),
    (
        "sample",
        "(sample 10)",
        "This many results, picked at random.",
    ),
    (
        "all-page-tags",
        "(all-page-tags)",
        "Every page used as a tag.",
    ),
    (
        "namespace",
        "(namespace [[Fruit]])",
        "Pages in this namespace.",
    ),
    (
        "page-tags",
        "(page-tags [[book]])",
        "Pages tagged with these.",
    ),
    (
        "page-property",
        "(page-property type book)",
        "Pages with this property, or with this property and value.",
    ),
    (
        "and",
        "(and (task TODO) [[Garden]])",
        "Results that match every clause.",
    ),
    (
        "or",
        "(or [[Garden]] [[Farm]])",
        "Results that match any clause.",
    ),
    (
        "not",
        "(not (task DONE))",
        "Results that match none of the clauses.",
    ),
    (
        "sort-by",
        "(sort-by rating desc)",
        "Results sorted by this property, `asc` or `desc`.",
    ),
];

/// Logseq's built-in task markers, in its order ([`built-in-markers`](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/default.cljs#L6-L7)).
const MARKERS: [&str; 10] = [
    "NOW",
    "LATER",
    "DOING",
    "DONE",
    "CANCELED",
    "CANCELLED",
    "IN-PROGRESS",
    "TODO",
    "WAIT",
    "WAITING",
];

const PRIORITIES: [&str; 3] = ["A", "B", "C"];

/// The day words `between` reads: a day by its name, or a distance from today such as
/// `-7d` ([`->journal-day-int`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L52-L79)).
const DAYS: [&str; 7] = [
    "today",
    "yesterday",
    "tomorrow",
    "-7d",
    "-30d",
    "-1y",
    "+7d",
];

/// The block properties `between` compares as times, as its first value
/// ([`build-between-three-arg`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L214-L229)).
const TIMESTAMPS: [&str; 2] = ["created-at", "last-modified-at"];

/// Whether a character belongs to a word of a query: a filter name, a key, a marker, a
/// number, a day such as `-7d` or a namespaced name such as `Fruit/Apple`.
pub(super) fn word_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '-' | '+' | '_' | '.' | '/')
}

/// What is being typed at the end of `before`, the text of a line up to the cursor: a filter
/// name right after a `(`, or a filter's value after its name, inside a `{{query` that
/// `before` opens and does not close. `None` inside double quotes or `[[`, outside any
/// parentheses, and when the typed text is not a word. The context's `close` is left
/// `false` for the caller to set.
pub(super) fn read_query(before: &str) -> Option<(CompletionKind, &str)> {
    let open = before.rfind("{{query")?;
    let inside = &before[open + "{{query".len()..];
    if inside.contains("}}") || !inside.starts_with([' ', '\t', '(']) {
        return None;
    }
    // The words of each open clause, the outermost first.
    let mut clauses: Vec<Vec<String>> = Vec::new();
    let mut word = String::new();
    let mut rest = inside;
    let finish = |clauses: &mut Vec<Vec<String>>, word: &mut String| {
        if !word.is_empty() {
            if let Some(clause) = clauses.last_mut() {
                clause.push(std::mem::take(word));
            }
            word.clear();
        }
    };
    while let Some(c) = rest.chars().next() {
        if let Some(link) = rest.strip_prefix("[[") {
            finish(&mut clauses, &mut word);
            let end = link.find("]]")?;
            if let Some(clause) = clauses.last_mut() {
                clause.push(format!("[[{}]]", &link[..end]));
            }
            rest = &link[end + 2..];
            continue;
        }
        rest = &rest[c.len_utf8()..];
        match c {
            '"' => {
                finish(&mut clauses, &mut word);
                // A `\"` inside the string is a quote it holds, not its end.
                let end = rest
                    .char_indices()
                    .scan(false, |escaped, (at, c)| {
                        let found = (c == '"' && !*escaped).then_some(at);
                        *escaped = c == '\\' && !*escaped;
                        Some(found)
                    })
                    .flatten()
                    .next()?;
                if let Some(clause) = clauses.last_mut() {
                    clause.push(format!("\"{}\"", &rest[..end]));
                }
                rest = &rest[end + 1..];
            }
            '(' => {
                finish(&mut clauses, &mut word);
                clauses.push(Vec::new());
            }
            ')' => {
                finish(&mut clauses, &mut word);
                clauses.pop();
            }
            c if c.is_whitespace() => finish(&mut clauses, &mut word),
            c => word.push(c),
        }
    }
    let typed = &inside[inside.len() - word.len()..];
    if !typed.chars().all(word_char) {
        return None;
    }
    let clause = clauses.pop()?;
    let kind = match clause.split_first() {
        None => CompletionKind::QueryFilter { close: false },
        Some((filter, args)) => CompletionKind::QueryValue {
            filter: filter.to_lowercase(),
            args: args.to_vec(),
        },
    };
    Some((kind, typed))
}

/// The filter names that match `typed`, best first, and every name in order when nothing
/// is typed. Each writes the name and a space, where its value goes, and with `close` the
/// `)` that ends the clause, with the cursor before it.
pub(super) fn filter_candidates(typed: &str, close: bool) -> Vec<Candidate> {
    let paren = if close { ")" } else { "" };
    ranked(FILTERS.iter().map(|(name, ..)| *name), typed)
        .into_iter()
        .map(|at| {
            let (name, example, meaning) = FILTERS[at];
            let (insert, cursor) = if name == "all-page-tags" {
                (format!("{name}{paren}"), None)
            } else {
                (format!("{name} {paren}"), close.then_some(name.len() + 1))
            };
            Candidate {
                kind: CandidateKind::QueryFilter,
                label: name.to_owned(),
                insert,
                filter: name.to_owned(),
                day: None,
                page: None,
                uses: None,
                write_id: None,
                cursor,
                block_edits: Vec::new(),
                block_text: Some(format!("`{example}`\n\n{meaning}")),
                second_stop: None,
            }
        })
        .collect()
}

/// A value candidate that writes `insert` and shows `label`.
fn value(kind: CandidateKind, label: &str, insert: String, uses: Option<usize>) -> Candidate {
    Candidate {
        kind,
        label: label.to_owned(),
        insert,
        filter: label.to_owned(),
        day: None,
        page: None,
        uses,
        write_id: None,
        cursor: None,
        block_edits: Vec::new(),
        block_text: None,
        second_stop: None,
    }
}

/// The fixed `words` that match `typed`, best first, without those `written` already holds
/// in any letter case.
fn words(words: &[&str], typed: &str, written: &[String]) -> Vec<Candidate> {
    let left: Vec<&str> = words
        .iter()
        .copied()
        .filter(|word| !written.iter().any(|w| w.eq_ignore_ascii_case(word)))
        .collect();
    ranked(left.iter().copied(), typed)
        .into_iter()
        .map(|at| {
            value(
                CandidateKind::QueryValue,
                left[at],
                left[at].to_owned(),
                None,
            )
        })
        .collect()
}

/// A property value as the query text writes it: in double quotes when it holds white
/// space, a parenthesis or a double quote, as the builder writes a string.
fn quoted(text: &str) -> String {
    if text.contains(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '"')) {
        format!("\"{}\"", text.replace('"', "\\\""))
    } else {
        text.to_owned()
    }
}

/// A page name inside `[[` and `]]`, or after `#`, without them.
fn bare_name(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix("[[")
        .and_then(|name| name.strip_suffix("]]"))
        .or_else(|| text.strip_prefix('#'))
        .unwrap_or(text)
}

impl GardenIndex {
    /// The values of the filter `filter` for the next word of its clause, after the values
    /// `args`, and whether more typing can bring values the list does not hold.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn query_value_candidates(
        &self,
        open: &BTreeSet<PathBuf>,
        typed_at: Option<(&Path, &SourceRange)>,
        today: Option<JournalDate>,
        context: &CompletionContext,
        filter: &str,
        args: &[String],
        limit: usize,
    ) -> (Vec<Candidate>, bool) {
        let typed = context.typed.as_str();
        let candidates = match (filter, args) {
            ("task" | "todo", _) => words(&MARKERS, typed, args),
            ("priority", _) => words(&PRIORITIES, typed, args),
            ("property" | "page-property" | "sort-by", []) => self
                .key_candidates(typed)
                .into_iter()
                .map(|mut key| {
                    key.insert = key.label.clone();
                    key
                })
                .collect(),
            ("property" | "page-property", [key]) => counted(
                self.listed_values(key)
                    .iter()
                    .map(|(value, count)| (value.as_str(), *count)),
                typed,
                CandidateKind::PropertyValue,
                quoted,
            )
            .into_iter()
            .map(|mut value| {
                value.label = value.insert.clone();
                value
            })
            .collect(),
            ("sort-by", [_]) => words(&["asc", "desc"], typed, &[]),
            ("page", []) => {
                let page_link = CompletionContext {
                    kind: CompletionKind::PageLink,
                    ..context.clone()
                };
                let pages = self
                    .page_candidates(open, typed_at, &page_link, today, limit)
                    .into_iter()
                    .map(|mut page| {
                        page.insert = format!("[[{}]]", page.label);
                        page
                    })
                    .collect();
                return (pages, true);
            }
            ("namespace", []) => self.namespace_candidates(open, typed),
            ("page-tags", _) => self.tag_candidates(typed, args),
            ("between", _) => {
                let timestamps = args.first().is_some_and(|first| {
                    TIMESTAMPS
                        .iter()
                        .any(|key| key.replace('-', "_") == first.to_lowercase().replace('-', "_"))
                });
                match (timestamps, args.len()) {
                    (_, 0) => {
                        let all: Vec<&str> = DAYS.iter().chain(&TIMESTAMPS).copied().collect();
                        words(&all, typed, &[])
                    }
                    (false, 1) => words(&DAYS, typed, &[]),
                    (true, 1 | 2) => {
                        let mut all = DAYS[..3].to_vec();
                        all.push("now");
                        all.extend(&DAYS[3..]);
                        words(&all, typed, &[])
                    }
                    _ => Vec::new(),
                }
            }
            ("sample", []) => (1..=100)
                .map(|n| n.to_string())
                .filter(|n| n.starts_with(typed))
                .map(|n| value(CandidateKind::QueryValue, &n, n.clone(), None))
                .collect(),
            _ => Vec::new(),
        };
        (candidates, false)
    }

    /// The values the garden writes for a key, as Logseq's `get-property-values` lists them:
    /// each page a value names on its own, without `[[`, `]]` or `#`, and the other values
    /// whole, with the number of lines that write each.
    fn listed_values(&self, key: &str) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for (text, count) in self.property_values(key) {
            for entry in list_entries(text) {
                let name = bare_name(&entry);
                if !name.is_empty() {
                    *counts.entry(name.to_owned()).or_default() += count;
                }
            }
        }
        counts
    }

    /// The namespace parents of the garden's page names, as Logseq's
    /// `get-all-namespace-parents` lists every page that is the namespace of another, each
    /// written `[[parent]]` and spelled as its page is when one has that name.
    fn namespace_candidates(&self, open: &BTreeSet<PathBuf>, typed: &str) -> Vec<Candidate> {
        let cached = self.page_names_without(open);
        let added = self.buffer_names(open, &cached, &BTreeSet::new());
        let names: Vec<&super::completion::Name> = added.with(&cached).collect();
        let spelled: BTreeMap<&str, &str> = names
            .iter()
            .map(|name| (name.lower.as_str(), name.name.as_str()))
            .collect();
        let mut parents: BTreeMap<String, String> = BTreeMap::new();
        for name in &names {
            for (at, _) in name.name.match_indices('/') {
                let parent = &name.name[..at];
                let lower = parent.to_lowercase();
                let spelling = spelled.get(lower.as_str()).copied().unwrap_or(parent);
                parents.entry(lower).or_insert_with(|| spelling.to_owned());
            }
        }
        let parents: Vec<&str> = parents.values().map(String::as_str).collect();
        ranked(parents.iter().copied(), typed)
            .into_iter()
            .map(|at| {
                let parent = parents[at];
                value(
                    CandidateKind::Namespace,
                    parent,
                    format!("[[{parent}]]"),
                    None,
                )
            })
            .collect()
    }

    /// The names pages write in their own `tags::`, the property that opens a page, as
    /// Logseq's `get-all-tagged-pages` lists them, without those `written` already holds,
    /// each written `[[name]]` with the number of pages that write it.
    fn tag_candidates(&self, typed: &str, written: &[String]) -> Vec<Candidate> {
        let written: BTreeSet<String> = written
            .iter()
            .map(|tag| bare_name(tag).to_lowercase())
            .collect();
        let mut counts: BTreeMap<String, (String, usize)> = BTreeMap::new();
        let page_tags: Vec<String> = self
            .documents()
            .filter_map(|document| {
                leading_properties(&document.document)
                    .into_iter()
                    .find(|(key, _)| key == "tags")
                    .map(|(_, value)| value)
            })
            .collect();
        for text in &page_tags {
            let count = 1;
            for entry in list_entries(text) {
                for name in entry.split([',', '，']) {
                    let name = bare_name(name);
                    if name.is_empty() || written.contains(&name.to_lowercase()) {
                        continue;
                    }
                    counts
                        .entry(name.to_lowercase())
                        .or_insert_with(|| (name.to_owned(), 0))
                        .1 += count;
                }
            }
        }
        counted(
            counts.values().map(|(name, count)| (name.as_str(), *count)),
            typed,
            CandidateKind::QueryValue,
            |name| format!("[[{name}]]"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(before: &str) -> Option<(CompletionKind, String)> {
        read_query(before).map(|(kind, typed)| (kind, typed.to_owned()))
    }

    fn value_of(filter: &str, args: &[&str]) -> CompletionKind {
        CompletionKind::QueryValue {
            filter: filter.to_owned(),
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        }
    }

    #[test]
    fn reads_a_filter_name_after_a_parenthesis() {
        let filter = CompletionKind::QueryFilter { close: false };
        assert_eq!(read("- {{query ("), Some((filter.clone(), String::new())));
        assert_eq!(read("- {{query (ta"), Some((filter.clone(), "ta".into())));
        assert_eq!(
            read("- {{query (and (task TODO) (pa"),
            Some((filter, "pa".into()))
        );
    }

    #[test]
    fn reads_a_value_after_a_filter_name() {
        assert_eq!(
            read("- {{query (task TODO d"),
            Some((value_of("task", &["TODO"]), "d".into()))
        );
        assert_eq!(
            read("- {{query (and (page-tags [[my book]] "),
            Some((value_of("page-tags", &["[[my book]]"]), String::new()))
        );
        assert_eq!(
            read("- {{query (property type \"book club\" "),
            Some((
                value_of("property", &["type", "\"book club\""]),
                String::new()
            ))
        );
        assert_eq!(
            read("- {{query (and ta"),
            Some((value_of("and", &[]), "ta".into()))
        );
    }

    #[test]
    fn reads_nothing_outside_an_open_query() {
        assert_eq!(read("- See (ta"), None);
        assert_eq!(read("- {{query (task TODO)}} (ta"), None);
        assert_eq!(read("- {{query ta"), None);
        assert_eq!(read("- {{queryx (ta"), None);
        assert_eq!(read("- {{query (page [[Gar"), None);
        assert_eq!(read("- {{query \"full te"), None);
        assert_eq!(read("- {{query (page-tags #bo"), None);
        assert_eq!(
            read("- {{query (property title \"say \\\"hi\\\"\" "),
            Some((
                value_of("property", &["title", "\"say \\\"hi\\\"\""]),
                String::new()
            ))
        );
        assert_eq!(
            read("- {{query (namespace Fruit/Ap"),
            Some((value_of("namespace", &[]), "Fruit/Ap".into()))
        );
    }

    fn labels(candidates: &[Candidate]) -> Vec<&str> {
        candidates.iter().map(|c| c.label.as_str()).collect()
    }

    #[test]
    fn offers_every_filter_in_the_builders_order() {
        let all = filter_candidates("", true);
        assert_eq!(all.len(), FILTERS.len());
        assert_eq!(labels(&all)[..3], ["property", "task", "priority"]);
        assert_eq!(labels(&all).last(), Some(&"sort-by"));
        let task = &all[1];
        assert_eq!(task.insert, "task )");
        assert_eq!(task.cursor, Some(5));
        assert_eq!(
            task.block_text.as_deref(),
            Some("`(task TODO DOING)`\n\nBlocks whose task marker is one of these.")
        );
        let all_tags = all.iter().find(|c| c.label == "all-page-tags").unwrap();
        assert_eq!(
            (all_tags.insert.as_str(), all_tags.cursor),
            ("all-page-tags)", None)
        );
    }

    #[test]
    fn writes_no_parenthesis_when_one_follows() {
        let task = filter_candidates("ta", false).remove(0);
        assert_eq!(
            (task.label.as_str(), task.insert.as_str()),
            ("task", "task ")
        );
        assert_eq!(task.cursor, None);
    }

    #[test]
    fn leaves_out_the_markers_the_clause_writes() {
        let found = words(&MARKERS, "d", &["todo".to_owned()]);
        assert_eq!(labels(&found)[..2], ["DONE", "DOING"]);
        assert!(!labels(&found).contains(&"TODO"));
        assert_eq!(words(&MARKERS, "", &[]).len(), MARKERS.len());
    }

    #[test]
    fn quotes_a_value_with_white_space() {
        assert_eq!(quoted("novel"), "novel");
        assert_eq!(quoted("book club"), "\"book club\"");
        assert_eq!(quoted("say \"hi\""), "\"say \\\"hi\\\"\"");
    }

    #[test]
    fn reads_a_bare_name() {
        assert_eq!(bare_name("[[my book]]"), "my book");
        assert_eq!(bare_name("#book"), "book");
        assert_eq!(bare_name(" book "), "book");
    }
}
