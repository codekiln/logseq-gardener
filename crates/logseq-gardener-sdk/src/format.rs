//! Format a Logseq page: today, align the columns of its Markdown tables.
//!
//! Each formatter returns [`Change`]s, and each change replaces whole lines of the page and
//! nothing else, so tabs, bullets, properties and code stay as written. The language server and
//! `lsg fmt` both call [`changes`], so a formatter added here reaches both.
//!
//! ```
//! use logseq_gardener_sdk::format::format;
//!
//! let page = "- Fruit\n\t- | Name | Colour |\n\t  |---|---|\n\t  | Apple | red |\n";
//! assert_eq!(
//!     format(page),
//!     "- Fruit\n\t- | Name  | Colour |\n\t  | ----- | ------ |\n\t  | Apple | red    |\n",
//! );
//! ```
use std::ops::Range;

use unicode_width::UnicodeWidthStr;

use crate::ast::Block;

/// A replacement of one line's text, without its line ending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    /// The bytes of the page the edit replaces.
    pub range: Range<usize>,
    /// The text that takes their place.
    pub text: String,
}

/// The edits that format one part of the page, such as one table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The 0-based lines of the part, end exclusive.
    pub lines: Range<usize>,
    /// The edits, in page order. Each replaces the text of one line in `lines`.
    pub edits: Vec<Edit>,
}

/// Every change that formatting makes to `source`, in page order. Empty when the page is
/// formatted already.
pub fn changes(source: &str) -> Vec<Change> {
    table_changes(source)
}

/// `source` with every change applied.
pub fn format(source: &str) -> String {
    let edits: Vec<Edit> = changes(source).into_iter().flat_map(|c| c.edits).collect();
    apply(source, &edits)
}

/// Apply edits that are in page order and do not overlap.
pub fn apply(source: &str, edits: &[Edit]) -> String {
    let mut out = String::with_capacity(source.len());
    let mut at = 0;
    for edit in edits {
        out.push_str(&source[at..edit.range.start]);
        out.push_str(&edit.text);
        at = edit.range.end;
    }
    out.push_str(&source[at..]);
    out
}

/// One line of the page: its 0-based number and the bytes of its text, without the line ending.
#[derive(Clone, Copy)]
struct Line {
    number: usize,
    start: usize,
    end: usize,
}

fn lines(source: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut start = 0;
    for (number, piece) in source.split('\n').enumerate() {
        let text_end = start + piece.strip_suffix('\r').unwrap_or(piece).len();
        out.push(Line {
            number,
            start,
            end: text_end,
        });
        start += piece.len() + 1;
    }
    out
}

/// The changes that align each table in `source`.
fn table_changes(source: &str) -> Vec<Change> {
    let parsed = lsdoc::parse_to_projection(source);
    let mut spans = Vec::new();
    collect_table_spans(&parsed.blocks, &mut spans);
    spans.sort_unstable();
    let lines = lines(source);
    let mut out = Vec::new();
    let mut done_through = 0;
    for (start, end) in spans {
        let first = lines.partition_point(|l| l.end < start);
        let last = lines.partition_point(|l| l.start < end);
        if first >= last || first < done_through {
            continue;
        }
        done_through = last;
        if let Some(change) = align_table(source, &lines[first..last]) {
            out.push(change);
        }
    }
    out
}

fn collect_table_spans(blocks: &[Block], out: &mut Vec<(usize, usize)>) {
    for block in blocks {
        match block {
            Block::Table {
                span: Some(span), ..
            } => out.push((span.0, span.1)),
            Block::Quote { children, .. } | Block::Custom { children, .. } => {
                collect_table_spans(children, out);
            }
            Block::List { items, .. } => collect_list(items, out),
            _ => {}
        }
    }
}

fn collect_list(items: &[lsdoc::ast::ListItem], out: &mut Vec<(usize, usize)>) {
    for item in items {
        collect_table_spans(&item.content, out);
        collect_list(&item.items, out);
    }
}

/// A table row: the text before its first `|`, and its cells.
struct Row<'a> {
    line: Line,
    prefix: &'a str,
    cells: Vec<&'a str>,
    separator: bool,
}

/// The change that aligns the table on `table`, or `None` when it is aligned already or
/// aligning it would change its text.
fn align_table(source: &str, table: &[Line]) -> Option<Change> {
    let mut rows = Vec::new();
    for line in table {
        let text = &source[line.start..line.end];
        if text.trim_start().starts_with("#+TBLFM:") {
            continue;
        }
        rows.push(read_row(text, *line)?);
    }
    // A lone row, such as a table row written as a bullet of its own, has nothing to line
    // up with.
    if rows.len() < 2 {
        return None;
    }
    let columns = rows.iter().map(|r| r.cells.len()).max()?;
    let mut widths = vec![3; columns];
    for row in rows.iter().filter(|r| !r.separator) {
        for (k, cell) in row.cells.iter().enumerate() {
            widths[k] = widths[k].max(cell.width());
        }
    }
    let mut edits = Vec::new();
    for row in &rows {
        let mut text = String::from(row.prefix);
        text.push('|');
        for (k, width) in widths.iter().enumerate() {
            let cell = row.cells.get(k).copied().unwrap_or("");
            text.push(' ');
            if row.separator {
                let left = cell.starts_with(':');
                let right = cell.len() > 1 && cell.ends_with(':');
                let dashes = width - usize::from(left) - usize::from(right);
                if left {
                    text.push(':');
                }
                text.push_str(&"-".repeat(dashes));
                if right {
                    text.push(':');
                }
            } else {
                text.push_str(cell);
                text.push_str(&" ".repeat(width - cell.width()));
            }
            text.push_str(" |");
        }
        if text != source[row.line.start..row.line.end] {
            edits.push(Edit {
                range: row.line.start..row.line.end,
                text,
            });
        }
    }
    let first = table.first()?.number;
    let last = table.last()?.number;
    (!edits.is_empty()).then_some(Change {
        lines: first..last + 1,
        edits,
    })
}

/// Read one table row, or `None` when the formatter must leave its table as written.
fn read_row(text: &str, line: Line) -> Option<Row<'_>> {
    let open = text.find('|')?;
    let prefix = &text[..open];
    // A row inside a bullet, a quote or an indented block; anything else means the parse
    // and this line disagree, so leave the table alone.
    if !prefix.chars().all(|c| matches!(c, ' ' | '\t' | '-' | '>')) {
        return None;
    }
    let body = text[open..].trim_end_matches([' ', '\t']);
    let inner = body.strip_prefix('|')?.strip_suffix('|')?;
    if splits_inside_text(inner) {
        return None;
    }
    let cells: Vec<&str> = inner
        .split('|')
        .map(|c| c.trim_matches([' ', '\t']))
        .collect();
    let separator = inner.contains('-')
        && inner
            .chars()
            .all(|c| matches!(c, '-' | '+' | '|' | ':' | ' ' | '\t'));
    if separator && inner.contains('+') {
        return None;
    }
    if separator
        && !cells.iter().all(|c| {
            let c = c.strip_prefix(':').unwrap_or(c);
            let c = c.strip_suffix(':').unwrap_or(c);
            !c.is_empty() && c.chars().all(|ch| ch == '-')
        })
    {
        return None;
    }
    Some(Row {
        line,
        prefix,
        cells,
        separator,
    })
}

/// Whether a `|` in the row sits inside `[[...]]`, inside inline code or after a backslash,
/// where Logseq splits the cell but the writer meant one.
fn splits_inside_text(inner: &str) -> bool {
    let bytes = inner.as_bytes();
    let mut i = 0;
    let mut link = 0usize;
    let mut code: Option<usize> = None;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if code.is_none() => {
                if bytes.get(i + 1) == Some(&b'|') {
                    return true;
                }
                i += 2;
                continue;
            }
            b'`' => {
                let run = bytes[i..].iter().take_while(|&&b| b == b'`').count();
                code = match code {
                    None if inner[i + run..].contains(&"`".repeat(run)) => Some(run),
                    Some(open) if open == run => None,
                    other => other,
                };
                i += run;
                continue;
            }
            b'[' if code.is_none() && bytes.get(i + 1) == Some(&b'[') => {
                link += 1;
                i += 2;
                continue;
            }
            b']' if code.is_none() && link > 0 && bytes.get(i + 1) == Some(&b']') => {
                link -= 1;
                i += 2;
                continue;
            }
            b'|' if code.is_some() || link > 0 => return true,
            _ => {}
        }
        i += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_formatted(source: &str, expected: &str) {
        let once = format(source);
        assert_eq!(once, expected);
        assert!(
            changes(&once).is_empty(),
            "formatting twice changed:\n{once}"
        );
    }

    #[test]
    fn aligns_a_ragged_table_inside_a_nested_bullet() {
        assert_formatted(
            "- Fruit\n\t- | Name | Colour |\n\t  |---|:-:|\n\t  | Apple | red |\n",
            "- Fruit\n\t- | Name  | Colour |\n\t  | ----- | :----: |\n\t  | Apple | red    |\n",
        );
    }

    #[test]
    fn keeps_alignment_colons() {
        assert_formatted(
            "| a | b | c |\n|:--|--:|---|\n| 1 | 2 | 3 |\n",
            "| a   | b   | c   |\n| :-- | --: | --- |\n| 1   | 2   | 3   |\n",
        );
    }

    #[test]
    fn leaves_tables_inside_code_fences() {
        let page = "- ~~~\n  | a | b |\n  |--|--|\n  ~~~\n- ```\n  |x|y|\n  ```\n";
        assert!(changes(page).is_empty());
    }

    #[test]
    fn measures_wide_characters_and_fills_a_missing_cell() {
        assert_formatted("| 名前 | x |\n| 🍎 |\n", "| 名前 | x   |\n| 🍎   |     |\n");
    }

    #[test]
    fn changes_only_the_table_lines() {
        let page = "tags:: fruit\n\n- Basket  \n\t- | a | bb |\n\t  | ccc | d |\n\t- after\t\n";
        let out = format(page);
        let before: Vec<&str> = page.lines().collect();
        let after: Vec<&str> = out.lines().collect();
        assert_eq!(before.len(), after.len());
        for (k, (b, a)) in before.iter().zip(&after).enumerate() {
            if k == 3 || k == 4 {
                continue;
            }
            assert_eq!(b, a);
        }
        assert_eq!(after[3], "\t- | a   | bb  |");
        assert_eq!(after[4], "\t  | ccc | d   |");
    }

    #[test]
    fn leaves_a_table_with_a_pipe_inside_a_link_and_aligns_the_next() {
        let page = "- | [[Fruit|Apple]] | x |\n  | y | zz |\n- | a | bb |\n  | ccc | d |\n";
        let changes = changes(page);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].lines, 2..4);
    }

    #[test]
    fn leaves_tables_with_a_pipe_in_code_or_after_a_backslash() {
        assert!(changes("| `a|b` | x |\n| y | zz |\n").is_empty());
        assert!(changes("| a\\|b | x |\n| y | zz |\n").is_empty());
    }

    #[test]
    fn aligns_a_table_with_inline_code_that_holds_no_pipe() {
        assert_formatted(
            "| `a` | x |\n| y | zz |\n",
            "| `a` | x   |\n| y   | zz  |\n",
        );
    }

    #[test]
    fn leaves_a_separator_with_a_plus() {
        assert!(changes("| a | b |\n|---+---|\n| c | dd |\n").is_empty());
    }

    #[test]
    fn keeps_a_tblfm_line_and_crlf_endings() {
        assert_formatted(
            "| a | bb |\r\n| ccc | d |\r\n#+TBLFM: $2=$1\r\n",
            "| a   | bb  |\r\n| ccc | d   |\r\n#+TBLFM: $2=$1\r\n",
        );
    }

    #[test]
    fn leaves_a_table_of_one_row() {
        assert!(changes("- | a | b |\n- | ---- | ---- | ---- |\n").is_empty());
    }

    #[test]
    fn an_aligned_table_has_no_change() {
        assert!(changes("- | a   | b   |\n  | --- | --- |\n").is_empty());
    }
}
