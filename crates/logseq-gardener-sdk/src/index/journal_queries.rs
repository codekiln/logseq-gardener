//! The queries Logseq shows below today's journal: each map under
//! `:default-queries {:journals [...]}` in the garden's `logseq/config.edn`, in order.
//!
//! Logseq 0.10.15 draws the maps the config holds and adds none of its own
//! (<https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L211-L226>).
//! A garden without a config gets the two queries Logseq writes into a new graph's config,
//! NOW and NEXT. A simple query and a Datalog query run as a `#+BEGIN_QUERY` block's do,
//! with no block of their own; any other query gives the reason `lsg` can't run it.

use std::path::PathBuf;

use super::queries::{QueryFailure, QueryIndex, QueryMatches};
use super::{GardenIndex, SourceRange};
use crate::journals::JournalDate;
use crate::query::{AdvancedBody, QueryErrorKind, QueryTitle, map_value_text, parse_advanced};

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

/// A default query and what it gives for a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalQuery {
    /// The `:title` as the config writes it; for a query without one, the simple query's
    /// text, or `Query`.
    pub title: String,
    /// The blocks or pages the query matches, in its order, or why `lsg` can't run it.
    pub outcome: Result<Vec<QueryItem>, String>,
}

/// A block, a page or a value a default query finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryItem {
    /// The file, relative to the garden root; `None` for a value, which has no place.
    pub path: Option<PathBuf>,
    /// A block's first line from its bullet's `-`, or the start of a page's file.
    pub range: SourceRange,
    /// A block's first line after the bullet, a page's title, or a value's text.
    pub text: String,
}

impl GardenIndex {
    /// Each journal default query of the garden, in config order, with what it gives when
    /// `today` is the day.
    pub fn journal_queries(
        &self,
        queries: &mut QueryIndex,
        today: JournalDate,
    ) -> Vec<JournalQuery> {
        let maps: Vec<String> = match &self.settings.journal_queries {
            Some(maps) => maps.clone(),
            None => SHIPPED_QUERIES.map(str::to_owned).to_vec(),
        };
        maps.iter()
            .map(|map| JournalQuery {
                title: title_of(map, today, self),
                outcome: self.run_journal_query(queries, map, today),
            })
            .collect()
    }

    fn run_journal_query(
        &self,
        queries: &mut QueryIndex,
        map: &str,
        today: JournalDate,
    ) -> Result<Vec<QueryItem>, String> {
        let parsed = parse_advanced(map, today, self.journal_formats())
            .map_err(|error| reason(&QueryFailure::Read(error)))?;
        let matches = match &parsed.query {
            AdvancedBody::Simple(query) => {
                self.evaluate_query(queries, None, query, !parsed.remove_block_children, today)
            }
            AdvancedBody::Datalog(datalog) => {
                if let Err(error) = datalog.as_ref() {
                    return Err(reason(&QueryFailure::Read(error.clone())));
                }
                self.datalog_matches(queries, &parsed, None, today)
                    .map_err(|failure| reason(&failure))?
            }
            AdvancedBody::Missing => return Ok(Vec::new()),
        };
        Ok(match matches {
            QueryMatches::Blocks(blocks) => blocks
                .into_iter()
                .filter_map(|block| {
                    let source = self.documents.get(&block.path)?.source();
                    let line = source.get(block.range.start..block.range.end)?;
                    let text = line.trim_start().strip_prefix('-').unwrap_or(line).trim();
                    Some(QueryItem {
                        text: text.to_owned(),
                        path: Some(block.path),
                        range: block.range,
                    })
                })
                .collect(),
            QueryMatches::Pages(pages) => pages
                .into_iter()
                .filter_map(|page| {
                    let title = self.documents.get(&page.path)?.title.clone()?;
                    Some(QueryItem {
                        text: title,
                        path: Some(page.path),
                        range: page.range,
                    })
                })
                .collect(),
            QueryMatches::Values(values) => values
                .into_iter()
                .map(|text| QueryItem {
                    text,
                    path: None,
                    range: SourceRange::new(0, 0),
                })
                .collect(),
        })
    }
}

/// The title a default query shows under.
fn title_of(map: &str, today: JournalDate, index: &GardenIndex) -> String {
    let parsed = parse_advanced(map, today, index.journal_formats()).ok();
    match parsed.as_ref().and_then(|query| query.title.as_ref()) {
        Some(QueryTitle::Text(text)) => return text.clone(),
        Some(QueryTitle::Element { text, .. }) => return text.clone(),
        None if parsed.is_none() => {
            // A map whose query doesn't read still shows its title.
            if let Some(text) = map_value_text(map, "title")
                .and_then(|text| text.strip_prefix('"')?.strip_suffix('"'))
            {
                return text.to_owned();
            }
        }
        None => {}
    }
    let simple = parsed.is_some_and(|query| matches!(query.query, AdvancedBody::Simple(_)));
    match map_value_text(map, "query") {
        Some(text) if simple => text.trim().trim_matches('"').trim().to_owned(),
        _ => "Query".to_owned(),
    }
}

/// Why a default query can't run, in words for the person who wrote it.
fn reason(failure: &QueryFailure) -> String {
    match failure {
        QueryFailure::Read(error) => match &error.kind {
            QueryErrorKind::Unsupported(form) => format!("it uses {form}"),
            QueryErrorKind::Syntax(message) => format!("it doesn't read: {message}"),
            QueryErrorKind::InvalidMap(message) => format!("its map doesn't read: {message}"),
        },
        QueryFailure::Datalog(message) => message.clone(),
    }
}
