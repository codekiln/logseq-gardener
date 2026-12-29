//! A query's results as a table, as Logseq 0.10.15 draws them
//! ([`query_table.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query_table.cljs)),
//! and the edits that switch a query between a list and a table, sort its table, and choose
//! its columns.
//!
//! Logseq draws a table when the query's block has `query-table:: true`, when a simple query
//! ends with `table`, when a `#+BEGIN_QUERY` map has `:table-view? true`, and always for a
//! query that matches pages
//! ([`custom-query*` in `query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L160-L162)).
//! The block's `query-properties::` names the columns, such as `[:block :page :type]`;
//! without it, a table of blocks shows `block`, `page` and every property of the results,
//! and a table of pages shows `page`, every property, `created-at` and `updated-at`
//! (`get-keys`). `query-sort-by::` names the column the rows sort by, and
//! `query-sort-desc::` the direction; without them, the rows sort by `updated-at`, newest
//! first, unless the query sorts itself with `(sort-by …)` (`get-sort-state`).
//!
//! A click on a column's title in Logseq writes `query-sort-by::` with the column and
//! `query-sort-desc::` with the other direction (`sortable-title`). The list and table
//! switch writes `query-table::` (`custom-query*`), and the settings dialog adds a column
//! to `query-properties::` or takes one away (`set-block-query-properties!` in
//! `editor.cljs`).

use std::cmp::Ordering;
use std::fmt;
use std::path::Path;
use std::time::UNIX_EPOCH;

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::slash_commands::{BlockProperty, block_property};
use super::{Replacement, SourceRange};
use crate::journals::JournalDate;

/// The widest a cell grows, in terminal columns, before it ends in `…`.
pub const CELL_WIDTH: usize = 40;

/// What the block of a query says about its table, and where the block's own lines are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueryTableBlock {
    /// Where the block's first line starts and where its own lines end, before its first
    /// child.
    pub lines: Option<(usize, usize)>,
    /// `query-table::`, when the block has it.
    pub table: Option<bool>,
    /// `query-properties::`, the columns the block chose.
    pub properties: Option<Vec<String>>,
    /// `query-sort-by::`.
    pub sort_by: Option<String>,
    /// `query-sort-desc::`.
    pub sort_desc: Option<bool>,
}

const QUERY_TABLE: &str = "query-table";
const QUERY_PROPERTIES: &str = "query-properties";
const QUERY_SORT_BY: &str = "query-sort-by";
const QUERY_SORT_DESC: &str = "query-sort-desc";

/// A boolean property as Logseq reads it: `true` or `false`, in any case.
fn flag(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// `query-properties::` as Logseq reads it with `safe-read-string`: an EDN vector of
/// keywords, such as `[:block :page :type]`, each a column in lower case.
fn columns_of(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(|c: char| c.is_whitespace() || c == ',')
        .map(|key| key.trim_start_matches(':').to_lowercase())
        .filter(|key| !key.is_empty())
        .collect()
}

/// A column's name as `query-properties::` and `query-sort-by::` write it.
fn column_name(name: &str) -> String {
    name.trim().trim_start_matches(':').to_lowercase()
}

impl QueryTableBlock {
    /// The table properties of the block whose first line starts at `line_start` in
    /// `source` and whose own lines end at `own_end`.
    pub(super) fn read(source: &str, line_start: usize, own_end: usize) -> Self {
        let get = |key| {
            block_property(source, line_start, own_end, key)
                .value()
                .map(str::to_owned)
        };
        QueryTableBlock {
            lines: Some((line_start, own_end)),
            table: get(QUERY_TABLE).as_deref().and_then(flag),
            properties: get(QUERY_PROPERTIES)
                .map(|value| columns_of(&value))
                .filter(|columns| !columns.is_empty()),
            sort_by: get(QUERY_SORT_BY)
                .map(|value| column_name(&value))
                .filter(|column| !column.is_empty()),
            sort_desc: get(QUERY_SORT_DESC).as_deref().and_then(flag),
        }
    }

    fn property<'a>(&self, source: &'a str, key: &'a str) -> Option<BlockProperty<'a>> {
        let (start, end) = self.lines?;
        Some(block_property(source, start, end, key))
    }
}

/// How a query's table looks: its columns, the columns it can show, and its order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TableSettings {
    /// Whether the results show as a table.
    pub table: bool,
    /// Whether the query can switch between a list and a table: not for a query of pages,
    /// a `{{query … table}}`, a map with `:table-view?`, or a map with `:view`.
    pub switch: bool,
    /// The columns the table shows, in order.
    pub columns: Vec<String>,
    /// Every column the results offer, as Logseq's settings dialog lists them.
    pub keys: Vec<String>,
    /// The column the rows sort by. `None` keeps the order of the query's `(sort-by …)`.
    pub sort_by: Option<String>,
    /// Whether the rows sort from the largest value to the smallest.
    pub descending: bool,
}

/// One result as a row of the table: each column's text, and the value it sorts by.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Row {
    pub block: Option<String>,
    pub page: String,
    /// The page's name in lower case, which Logseq sorts the `page` column by.
    pub page_key: String,
    pub created_at: Option<i64>,
    pub updated_at: Option<i64>,
    /// The result's properties, with lower-case keys, in source order.
    pub properties: Vec<(String, String)>,
}

/// A cell's value for sorting, as Logseq compares them: numbers as numbers, the rest as
/// text with numbers inside it in their numeric order.
#[derive(Debug, Clone, PartialEq)]
enum SortValue {
    Number(f64),
    Text(String),
}

impl Row {
    /// The text of a column, as the table shows it.
    fn cell(&self, column: &str, utc_offset: i64) -> String {
        match column {
            "block" => self.block.clone(),
            "page" => Some(self.page.clone()),
            "created-at" => self.created_at.map(|ms| local_time(ms, utc_offset)),
            "updated-at" => self.updated_at.map(|ms| local_time(ms, utc_offset)),
            _ => self.property(column).map(str::to_owned),
        }
        .unwrap_or_default()
    }

    fn property(&self, key: &str) -> Option<&str> {
        self.properties
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| value.as_str())
    }

    fn sort_value(&self, column: &str) -> SortValue {
        let text = match column {
            "created-at" => {
                return self
                    .created_at
                    .map_or(SortValue::Text(String::new()), |ms| {
                        SortValue::Number(ms as f64)
                    });
            }
            "updated-at" => {
                return self
                    .updated_at
                    .map_or(SortValue::Text(String::new()), |ms| {
                        SortValue::Number(ms as f64)
                    });
            }
            "block" => self.block.clone().unwrap_or_default(),
            "page" => self.page_key.clone(),
            _ => self.property(column).unwrap_or_default().to_owned(),
        };
        match text.trim().parse::<f64>() {
            Ok(number) if number.is_finite() => SortValue::Number(number),
            _ => SortValue::Text(text),
        }
    }
}

/// Unix milliseconds as `yyyy-MM-dd HH:mm` at `utc_offset` seconds east of UTC, as
/// Logseq's `int->local-time-2` writes them.
fn local_time(ms: i64, utc_offset: i64) -> String {
    let seconds = ms.div_euclid(1_000) + utc_offset;
    let date = JournalDate::from_unix_days(seconds.div_euclid(86_400));
    let minutes = seconds.rem_euclid(86_400) / 60;
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        date.year(),
        date.month(),
        date.day(),
        minutes / 60,
        minutes % 60
    )
}

/// When a file was made and last changed, in Unix milliseconds, as the operating system
/// keeps them. Logseq keeps a page's `created-at` and `updated-at` in its database; a
/// garden kept as files has only these.
pub(super) fn file_times(path: &Path) -> (Option<i64>, Option<i64>) {
    let Ok(metadata) = std::fs::metadata(path) else {
        return (None, None);
    };
    let ms = |time: std::io::Result<std::time::SystemTime>| {
        time.ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .and_then(|since| i64::try_from(since.as_millis()).ok())
    };
    (ms(metadata.created()), ms(metadata.modified()))
}

/// Whether a table leaves out a property as a column: the properties Logseq keeps for its
/// own use (`hidden-built-in-properties` in `graph_parser/property.cljs`), the flashcard
/// properties, `template`, and the properties `:block-hidden-properties` hides.
pub(super) fn hides_column(key: &str, hidden: &[String]) -> bool {
    matches!(
        key,
        "id" | "custom-id"
            | "background-color"
            | "background_color"
            | "heading"
            | "collapsed"
            | "created-at"
            | "updated-at"
            | "last-modified-at"
            | "created_at"
            | "last_modified_at"
            | "query-table"
            | "query-properties"
            | "query-sort-by"
            | "query-sort-desc"
            | "ls-type"
            | "hl-type"
            | "hl-page"
            | "hl-stamp"
            | "hl-color"
            | "logseq.macro-name"
            | "logseq.macro-arguments"
            | "logseq.order-list-type"
            | "logseq.tldraw.page"
            | "logseq.tldraw.shape"
            | "todo"
            | "doing"
            | "now"
            | "later"
            | "done"
            | "template"
    ) || crate::cards::is_hidden_property(key)
        || hidden.iter().any(|hidden| hidden.eq_ignore_ascii_case(key))
}

/// The columns the results offer, as Logseq's `get-keys` lists them.
fn keys_of(rows: &[Row], pages: bool, hidden: &[String]) -> Vec<String> {
    let mut keys: Vec<String> = if pages {
        vec!["page".to_owned()]
    } else {
        vec!["block".to_owned(), "page".to_owned()]
    };
    for row in rows {
        for (key, _) in &row.properties {
            if !hides_column(key, hidden) && !keys.contains(key) {
                keys.push(key.clone());
            }
        }
    }
    if pages {
        for key in ["created-at", "updated-at"] {
            if !keys.iter().any(|k| k == key) {
                keys.push(key.to_owned());
            }
        }
    }
    keys
}

/// What a query asks of its table, besides its block's properties.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct QueryShape {
    /// The query matched pages, which Logseq always shows as a table.
    pub pages: bool,
    /// The query asks for a table: `{{query … table}}` or `:table-view? true`.
    pub table: bool,
    /// The map's `:table-view?`.
    pub table_view: Option<bool>,
    /// The map has a `:view`.
    pub custom_view: bool,
    /// The query sorts itself with `(sort-by …)`.
    pub sorts_itself: bool,
}

/// The settings of a query's table, from its block, its shape and its results, leaving out
/// the `hidden` properties.
pub(super) fn settings(
    block: &QueryTableBlock,
    rows: &[Row],
    shape: QueryShape,
    hidden: &[String],
) -> TableSettings {
    let QueryShape {
        pages,
        table: run_table,
        table_view,
        custom_view,
        sorts_itself,
    } = shape;
    let keys = keys_of(rows, pages, hidden);
    let mut columns = match &block.properties {
        Some(chosen) => chosen
            .iter()
            .filter(|column| !(pages && *column == "block"))
            .cloned()
            .collect(),
        None => keys.clone(),
    };
    let mut seen = Vec::new();
    columns.retain(|column| {
        let new = !seen.contains(column);
        seen.push(column.clone());
        new
    });
    TableSettings {
        table: !custom_view && (pages || run_table || block.table == Some(true)),
        // A query that asks for a table itself stays one whatever `query-table::` says, so
        // it gets no switch.
        switch: !custom_view && table_view.is_none() && !pages && !run_table,
        columns,
        keys,
        sort_by: block
            .sort_by
            .clone()
            .or_else(|| (!sorts_itself).then(|| "updated-at".to_owned())),
        descending: block.sort_desc.unwrap_or(true),
    }
}

/// `a` against `b` as JavaScript's `localeCompare` with `numeric: true` orders them: case
/// aside, and a run of digits by its number.
fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let take = |chars: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut digits = String::new();
                    while let Some(c) = chars.peek().copied().filter(char::is_ascii_digit) {
                        digits.push(c);
                        chars.next();
                    }
                    digits
                };
                let (x, y) = (take(&mut a), take(&mut b));
                let (x, y) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                let order = x.len().cmp(&y.len()).then_with(|| x.cmp(y));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                let order = x.to_lowercase().cmp(y.to_lowercase());
                if order != Ordering::Equal {
                    return order;
                }
                a.next();
                b.next();
            }
        }
    }
}

fn compare(a: &SortValue, b: &SortValue) -> Ordering {
    match (a, b) {
        (SortValue::Number(x), SortValue::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (SortValue::Number(x), SortValue::Text(y)) => natural(&x.to_string(), y),
        (SortValue::Text(x), SortValue::Number(y)) => natural(x, &y.to_string()),
        (SortValue::Text(x), SortValue::Text(y)) => natural(x, y),
    }
}

/// The rows in the table's order: by the sort column, keeping the query's order among equal
/// values.
pub(super) fn sort<T>(rows: &mut [(Row, T)], settings: &TableSettings) {
    let Some(column) = &settings.sort_by else {
        return;
    };
    rows.sort_by(|(a, _), (b, _)| {
        let order = compare(&a.sort_value(column), &b.sort_value(column));
        if settings.descending {
            order.reverse()
        } else {
            order
        }
    });
}

/// `text` cut to `width` terminal columns, ending in `…` when cut.
fn fit(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w + 1 > width {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

/// `text` padded with spaces to `width` terminal columns.
fn pad(text: &str, width: usize) -> String {
    format!("{text}{}", " ".repeat(width.saturating_sub(text.width())))
}

/// The table's lines: the titles of the columns, a rule, then one line for each row, the
/// columns lined up. The sort column's title ends in `↓` when the rows sort from the
/// largest value, as Logseq's caret points down, and `↑` otherwise.
pub(super) fn lay_out(
    rows: &[Row],
    settings: &TableSettings,
    utc_offset: i64,
) -> (String, String, Vec<String>) {
    let titles: Vec<String> = settings
        .columns
        .iter()
        .map(|column| match &settings.sort_by {
            Some(sort) if sort == column => {
                format!("{column} {}", if settings.descending { '↓' } else { '↑' })
            }
            _ => column.clone(),
        })
        .collect();
    let cells: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            settings
                .columns
                .iter()
                .map(|column| {
                    let text = row
                        .cell(column, utc_offset)
                        .replace(['\n', '\r', '\t'], " ");
                    fit(text.trim(), CELL_WIDTH)
                })
                .collect()
        })
        .collect();
    let widths: Vec<usize> = (0..settings.columns.len())
        .map(|at| {
            cells
                .iter()
                .map(|row| row[at].width())
                .chain([titles[at].width()])
                .max()
                .unwrap_or(0)
        })
        .collect();
    // A row ends at its last cell with text, so an empty cell leaves no `│` at the end.
    let line = |cells: &[String]| {
        let last = cells.iter().rposition(|cell| !cell.is_empty()).unwrap_or(0);
        cells[..cells.len().min(last + 1)]
            .iter()
            .enumerate()
            .map(|(at, cell)| {
                if at == last {
                    cell.clone()
                } else {
                    pad(cell, widths[at])
                }
            })
            .collect::<Vec<_>>()
            .join(" │ ")
            .trim_end()
            .to_owned()
    };
    let rule = widths
        .iter()
        .map(|width| "─".repeat(*width))
        .collect::<Vec<_>>()
        .join("─┼─");
    (
        line(&titles),
        rule,
        cells.iter().map(|row| line(row)).collect(),
    )
}

/// A change to a query's table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableChange {
    /// Switch between a list and a table, as Logseq's switch beside the count does.
    Switch,
    /// Sort by a column, as a click on the column's title in Logseq does: by that column,
    /// in the other direction from the one the table sorts in now.
    Sort(String),
    /// Show a column or take it away, as Logseq's settings dialog does.
    Column { name: String, shown: bool },
}

/// Why a query's table cannot change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableRefusal {
    /// The index holds no document at the path.
    NoDocument,
    /// No query's block holds the cursor.
    NoQuery,
    /// The query is outside a block, so it has no block to keep the change in.
    NoBlock,
    /// The query always shows as one view: it matches pages, or its map sets `:table-view?`
    /// or `:view`.
    NoSwitch,
    /// The column is none the results offer.
    NoColumn(String),
}

impl fmt::Display for TableRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocument => write!(f, "the file is not in the garden"),
            Self::NoQuery => write!(f, "the cursor is in no block with a query"),
            Self::NoBlock => write!(f, "the query is in no block"),
            Self::NoSwitch => write!(f, "this query always shows as a table or always as a list"),
            Self::NoColumn(column) => write!(f, "the results have no column {column}"),
        }
    }
}

/// The edits that make `change` to the table of the query whose block is `block` in
/// `source`, with the table's present `settings`, and a title for them.
pub(super) fn edits(
    source: &str,
    block: &QueryTableBlock,
    settings: &TableSettings,
    change: &TableChange,
) -> Result<(Vec<Replacement>, String), TableRefusal> {
    if block.lines.is_none() {
        return Err(TableRefusal::NoBlock);
    }
    let property = |key| block.property(source, key).expect("the block has lines");
    match change {
        TableChange::Switch => {
            if !settings.switch {
                return Err(TableRefusal::NoSwitch);
            }
            let table = !settings.table;
            Ok((
                vec![property(QUERY_TABLE).set(if table { "true" } else { "false" })],
                if table {
                    "Switch to table view"
                } else {
                    "Switch to list view"
                }
                .to_owned(),
            ))
        }
        TableChange::Sort(column) => {
            let column = column_name(column);
            if !settings.keys.contains(&column) && !settings.columns.contains(&column) {
                return Err(TableRefusal::NoColumn(column));
            }
            let descending = !settings.descending;
            let mut edits = vec![
                property(QUERY_SORT_BY).set(&column),
                property(QUERY_SORT_DESC).set(if descending { "true" } else { "false" }),
            ];
            // Two edits that insert at the same place: the second goes after the first.
            if edits[0].range == edits[1].range && edits[0].range.start == edits[0].range.end {
                let second = edits.remove(1);
                edits[0].text.push_str(&second.text);
            }
            Ok((
                edits,
                format!(
                    "Sort by {column}, {}",
                    if descending {
                        "descending"
                    } else {
                        "ascending"
                    }
                ),
            ))
        }
        TableChange::Column { name, shown } => {
            let name = column_name(name);
            if !settings.keys.contains(&name) && !settings.columns.contains(&name) {
                return Err(TableRefusal::NoColumn(name));
            }
            // As `set-block-query-properties!`: the chosen columns, or every column when the
            // block chose none, with the column added at the end or taken away.
            let mut columns = match &block.properties {
                Some(chosen) => chosen.clone(),
                None => settings.keys.clone(),
            };
            columns.retain(|column| *column != name);
            if *shown {
                columns.push(name.clone());
            }
            let found = property(QUERY_PROPERTIES);
            let edit = if columns.is_empty() {
                found.removed()
            } else {
                let value = columns
                    .iter()
                    .map(|column| format!(":{column}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                Some(found.set(&format!("[{value}]")))
            };
            Ok((
                edit.into_iter().collect(),
                format!("{} column {name}", if *shown { "Show" } else { "Hide" }),
            ))
        }
    }
}

/// Whether a cursor at `offset` is on the query at `query` or on a line of its block.
pub(super) fn holds(block: &QueryTableBlock, offset: usize, query: SourceRange) -> bool {
    let on_query = query.start <= offset && offset <= query.end;
    on_query
        || block
            .lines
            .is_some_and(|(start, end)| start <= offset && offset < end)
}
#[cfg(test)]
mod tests {
    use super::*;

    fn row(page: &str, properties: &[(&str, &str)]) -> Row {
        Row {
            block: Some(format!("in {page}")),
            page: page.to_owned(),
            page_key: page.to_lowercase(),
            properties: properties
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            ..Row::default()
        }
    }

    fn settings_of(rows: &[Row], shape: QueryShape) -> TableSettings {
        settings(&QueryTableBlock::default(), rows, shape, &[])
    }

    #[test]
    fn a_table_of_blocks_shows_block_page_and_each_property() {
        let rows = [
            row("A", &[("type", "x"), ("id", "1")]),
            row("B", &[("rating", "2")]),
        ];
        let block = QueryTableBlock {
            table: Some(true),
            ..QueryTableBlock::default()
        };
        let settings = settings(&block, &rows, QueryShape::default(), &[]);
        assert_eq!(settings.columns, ["block", "page", "type", "rating"]);
        assert_eq!(settings.sort_by.as_deref(), Some("updated-at"));
        assert!(settings.descending && settings.switch && settings.table);
        // A query that asks for a table itself has no switch.
        let asked = QueryShape {
            table: true,
            ..QueryShape::default()
        };
        let asked = settings_of(&rows, asked);
        assert!(asked.table && !asked.switch);
    }

    #[test]
    fn a_table_of_pages_adds_the_dates_and_cannot_switch() {
        let rows = [row("A", &[("type", "x")])];
        let block = QueryTableBlock {
            properties: Some(vec!["block".into(), "type".into(), "page".into()]),
            ..QueryTableBlock::default()
        };
        let pages = settings(
            &QueryTableBlock::default(),
            &rows,
            QueryShape {
                pages: true,
                ..QueryShape::default()
            },
            &[],
        );
        assert_eq!(pages.keys, ["page", "type", "created-at", "updated-at"]);
        assert!(pages.table && !pages.switch);
        // `query-properties::` keeps its order, without `block` for pages.
        let chosen = settings(
            &block,
            &rows,
            QueryShape {
                pages: true,
                ..QueryShape::default()
            },
            &[],
        );
        assert_eq!(chosen.columns, ["type", "page"]);
    }

    #[test]
    fn a_query_that_sorts_itself_keeps_its_order() {
        let sorted = settings(
            &QueryTableBlock::default(),
            &[],
            QueryShape {
                table: true,
                sorts_itself: true,
                ..QueryShape::default()
            },
            &[],
        );
        assert_eq!(sorted.sort_by, None);
    }

    #[test]
    fn the_block_reads_its_table_properties() {
        let source = "- {{query (task TODO)}}\n  query-table:: true\n  query-properties:: [:block :Type]\n  query-sort-by:: type\n  query-sort-desc:: false\n\t- child\n";
        let own_end = source.find("\t- child").unwrap();
        let block = QueryTableBlock::read(source, 0, own_end);
        assert_eq!(block.table, Some(true));
        assert_eq!(block.properties, Some(vec!["block".into(), "type".into()]));
        assert_eq!(block.sort_by.as_deref(), Some("type"));
        assert_eq!(block.sort_desc, Some(false));
    }

    #[test]
    fn rows_sort_by_number_then_natural_text() {
        let mut rows: Vec<(Row, ())> = [
            row("p10", &[("n", "10")]),
            row("p9", &[("n", "9")]),
            row("P2", &[("n", "")]),
        ]
        .into_iter()
        .map(|row| (row, ()))
        .collect();
        let mut settings = TableSettings {
            sort_by: Some("n".into()),
            descending: false,
            ..TableSettings::default()
        };
        sort(&mut rows, &settings);
        let pages: Vec<&str> = rows.iter().map(|(row, _)| row.page.as_str()).collect();
        assert_eq!(pages, ["P2", "p9", "p10"]);
        settings.sort_by = Some("page".into());
        settings.descending = true;
        sort(&mut rows, &settings);
        let pages: Vec<&str> = rows.iter().map(|(row, _)| row.page.as_str()).collect();
        assert_eq!(pages, ["p10", "p9", "P2"]);
    }

    #[test]
    fn the_columns_line_up_and_a_long_cell_ends_in_an_ellipsis() {
        let long = "x".repeat(60);
        let rows = [
            row("Café 🍎", &[("type", "a")]),
            row("B", &[("type", &long)]),
        ];
        let settings = TableSettings {
            columns: vec!["page".into(), "type".into()],
            sort_by: Some("type".into()),
            descending: true,
            ..TableSettings::default()
        };
        let (head, rule, lines) = lay_out(&rows, &settings, 0);
        assert_eq!(head, "page    │ type ↓");
        assert_eq!(
            rule,
            format!("{}─┼─{}", "─".repeat(7), "─".repeat(CELL_WIDTH))
        );
        assert_eq!(lines[0], "Café 🍎 │ a");
        assert_eq!(
            lines[1],
            format!("B       │ {}…", "x".repeat(CELL_WIDTH - 1))
        );
    }

    #[test]
    fn local_time_writes_the_date_and_minute() {
        // 2026-01-02 03:04 UTC, shown an hour east.
        assert_eq!(local_time(1_767_323_040_000, 3_600), "2026-01-02 04:04");
    }

    fn apply(source: &str, edits: &[Replacement]) -> String {
        let mut text = source.to_owned();
        for edit in edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        text
    }

    #[test]
    fn the_switch_writes_query_table() {
        let source = "- {{query (task TODO)}}\n- next\n";
        let block = QueryTableBlock::read(source, 0, source.find("- next").unwrap());
        let list = TableSettings {
            switch: true,
            ..TableSettings::default()
        };
        let (written, title) = edits(source, &block, &list, &TableChange::Switch).unwrap();
        assert_eq!(
            apply(source, &written),
            "- {{query (task TODO)}}\n  query-table:: true\n- next\n"
        );
        assert_eq!(title, "Switch to table view");
        let table = TableSettings {
            table: true,
            ..list.clone()
        };
        let switched = apply(source, &written);
        let block = QueryTableBlock::read(&switched, 0, switched.find("- next").unwrap());
        let (back, _) = edits(&switched, &block, &table, &TableChange::Switch).unwrap();
        assert_eq!(
            apply(&switched, &back),
            "- {{query (task TODO)}}\n  query-table:: false\n- next\n"
        );
        let pages = TableSettings::default();
        assert_eq!(
            edits(source, &block, &pages, &TableChange::Switch),
            Err(TableRefusal::NoSwitch)
        );
    }

    #[test]
    fn a_query_block_gets_its_property_before_begin_query() {
        let source = "- #+BEGIN_QUERY\n  {:query (task TODO)}\n  #+END_QUERY\n- next\n";
        let block = QueryTableBlock::read(source, 0, source.find("- next").unwrap());
        let list = TableSettings {
            switch: true,
            keys: vec!["block".into()],
            ..TableSettings::default()
        };
        let (written, _) = edits(source, &block, &list, &TableChange::Switch).unwrap();
        let switched = apply(source, &written);
        assert_eq!(
            switched,
            "- query-table:: true\n  #+BEGIN_QUERY\n  {:query (task TODO)}\n  #+END_QUERY\n- next\n"
        );
        // The next property joins it, after the property lines.
        let block = QueryTableBlock::read(&switched, 0, switched.find("- next").unwrap());
        assert_eq!(block.table, Some(true));
        let (sorted, _) =
            edits(&switched, &block, &list, &TableChange::Sort("block".into())).unwrap();
        assert_eq!(
            apply(&switched, &sorted),
            "- query-table:: true\n  query-sort-by:: block\n  query-sort-desc:: true\n  #+BEGIN_QUERY\n  {:query (task TODO)}\n  #+END_QUERY\n- next\n"
        );
        // Both at once on a block with none: one insert before `#+BEGIN_QUERY`.
        let fresh = QueryTableBlock::read(source, 0, source.find("- next").unwrap());
        let (both, _) = edits(source, &fresh, &list, &TableChange::Sort("block".into())).unwrap();
        assert_eq!(
            apply(source, &both),
            "- query-sort-by:: block\n  query-sort-desc:: true\n  #+BEGIN_QUERY\n  {:query (task TODO)}\n  #+END_QUERY\n- next\n"
        );
    }

    #[test]
    fn sorting_writes_the_column_and_the_other_direction() {
        let source = "- {{query (task TODO)}}\n  query-table:: true\n- next\n";
        let block = QueryTableBlock::read(source, 0, source.find("- next").unwrap());
        let settings = TableSettings {
            table: true,
            keys: vec!["block".into(), "page".into()],
            columns: vec!["block".into(), "page".into()],
            sort_by: Some("updated-at".into()),
            descending: true,
            ..TableSettings::default()
        };
        let (written, title) =
            edits(source, &block, &settings, &TableChange::Sort("page".into())).unwrap();
        assert_eq!(
            apply(source, &written),
            "- {{query (task TODO)}}\n  query-table:: true\n  query-sort-by:: page\n  query-sort-desc:: false\n- next\n"
        );
        assert_eq!(title, "Sort by page, ascending");
        assert_eq!(
            edits(source, &block, &settings, &TableChange::Sort("nope".into())),
            Err(TableRefusal::NoColumn("nope".into()))
        );
    }

    #[test]
    fn a_column_goes_into_query_properties_and_out_again() {
        let source = "- {{query (task TODO)}}\n  query-table:: true\n";
        let block = QueryTableBlock::read(source, 0, source.len());
        let settings = TableSettings {
            keys: vec!["block".into(), "page".into(), "type".into()],
            columns: vec!["block".into(), "page".into(), "type".into()],
            ..TableSettings::default()
        };
        let hide = TableChange::Column {
            name: "page".into(),
            shown: false,
        };
        let (written, _) = edits(source, &block, &settings, &hide).unwrap();
        let hidden = apply(source, &written);
        assert_eq!(
            hidden,
            "- {{query (task TODO)}}\n  query-table:: true\n  query-properties:: [:block :type]\n"
        );
        let block = QueryTableBlock::read(&hidden, 0, hidden.len());
        let show = TableChange::Column {
            name: "page".into(),
            shown: true,
        };
        let (written, _) = edits(&hidden, &block, &settings, &show).unwrap();
        assert_eq!(
            apply(&hidden, &written),
            "- {{query (task TODO)}}\n  query-table:: true\n  query-properties:: [:block :type :page]\n"
        );
    }
}
