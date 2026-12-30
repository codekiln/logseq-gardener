//! The edit that writes a scored card's `card-*` properties into its block, as Logseq
//! 0.10.15's `insert-properties` writes them: a key the block has keeps its line and gets the
//! new value, and a missing key follows the block's last property line, or the title line
//! when the block has no properties. No other text of the block changes.
//!
//! ```
//! use logseq_gardener_sdk::index::card_property_edit;
//!
//! let text = "- Open a fold? #card\n  id:: 1\n\t- zo\n";
//! let values = [("card-repeats", "1".to_owned()), ("card-last-score", "5".to_owned())];
//! let edit = card_property_edit(text, 0, "Open a fold? #card", &values).unwrap();
//! assert_eq!(
//!     edit.apply(text),
//!     "- Open a fold? #card\n  id:: 1\n  card-repeats:: 1\n  card-last-score:: 5\n\t- zo\n"
//! );
//! ```

use std::fmt;

use super::completion::{block_text, is_property_line};
use super::outline::TreeBlock;
use super::{Replacement, SourceRange, block_tree};

/// The replacements that write a card's properties, and where the card's block starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardEdit {
    /// The start of the bullet's line, which moves when the card was found by its first line.
    pub block_start: usize,
    /// Replacements in document order, none overlapping.
    pub replacements: Vec<Replacement>,
}

impl CardEdit {
    /// The text after the replacements.
    pub fn apply(&self, text: &str) -> String {
        let mut out = text.to_owned();
        for replacement in self.replacements.iter().rev() {
            out.replace_range(
                replacement.range.start..replacement.range.end,
                &replacement.text,
            );
        }
        out
    }
}

/// Why a card's properties cannot be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardRefusal {
    /// No block of the file has the card's first line.
    Gone { first_line: String },
    /// The block at the offset changed and more than one block has the card's first line.
    Ambiguous { first_line: String },
}

impl fmt::Display for CardRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gone { first_line } => {
                write!(f, "the card \"{first_line}\" is no longer in the file")
            }
            Self::Ambiguous { first_line } => write!(
                f,
                "the card \"{first_line}\" moved, and more than one block now reads that way"
            ),
        }
    }
}

/// The start of each bullet line in `text`.
fn bullet_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    let mut at = 0;
    text.split_inclusive('\n').filter_map(move |line| {
        let start = at;
        at += line.len();
        let content = line
            .trim_start_matches([' ', '\t'])
            .trim_end_matches(['\n', '\r']);
        (content == "-" || content.starts_with("- ")).then_some(start)
    })
}

/// Find the card: the bullet at `block_start` when its first line is `first_line`, or else
/// the one bullet of the file with that first line.
fn find_card(text: &str, block_start: usize, first_line: &str) -> Result<usize, CardRefusal> {
    let is_bullet = bullet_starts(text).any(|start| start == block_start);
    if is_bullet && block_text(text, block_start) == first_line {
        return Ok(block_start);
    }
    let mut found = bullet_starts(text).filter(|&start| block_text(text, start) == first_line);
    match (found.next(), found.next()) {
        (Some(start), None) => Ok(start),
        (None, _) => Err(CardRefusal::Gone {
            first_line: first_line.to_owned(),
        }),
        (Some(_), Some(_)) => Err(CardRefusal::Ambiguous {
            first_line: first_line.to_owned(),
        }),
    }
}

/// The property key of a block content line, as Logseq's `insert-property` compares it: the
/// text before `::`.
fn key_of(content: &str) -> Option<&str> {
    is_property_line(content)
        .then(|| content.split_once("::").map(|(key, _)| key))
        .flatten()
}

/// A card block's property group as `card_property_edit` reads it.
struct Group<'t> {
    block_start: usize,
    indent: &'t str,
    content_start: usize,
    first_end: usize,
    first_content: &'t str,
    titled: bool,
    /// Each property line: (start of content, end of line, key).
    lines: Vec<(usize, usize, &'t str)>,
}

fn read_group<'t>(
    text: &'t str,
    block_start: usize,
    first_line: &str,
) -> Result<Group<'t>, CardRefusal> {
    let block_start = find_card(text, block_start, first_line)?;
    let rest = &text[block_start..];
    let indent = &rest[..rest.len() - rest.trim_start_matches([' ', '\t']).len()];
    let dash_end = block_start + indent.len() + 1;
    let content_start =
        dash_end + text[dash_end..].len() - text[dash_end..].trim_start_matches(' ').len();
    let first_end = text[block_start..]
        .find('\n')
        .map_or(text.len(), |end| block_start + end);
    let first_content = text[content_start..first_end].trim_end_matches('\r');

    // The lines of the block's property group: (start of content, end of line, key).
    let mut group: Vec<(usize, usize, &str)> = Vec::new();
    let titled = key_of(first_content).is_none();
    if !titled {
        group.push((
            content_start,
            first_end,
            key_of(first_content).expect("checked"),
        ));
    }
    let mut at = if first_end < text.len() {
        first_end + 1
    } else {
        text.len()
    };
    while at < text.len() {
        let line_end = text[at..].find('\n').map_or(text.len(), |end| at + end);
        let line = text[at..line_end].trim_end_matches('\r');
        let content = line.trim_start_matches([' ', '\t']);
        if content == "-" || content.starts_with("- ") {
            break;
        }
        let Some(key) = key_of(content) else { break };
        group.push((at + (line.len() - content.len()), at + line.len(), key));
        at = if line_end < text.len() {
            line_end + 1
        } else {
            text.len()
        };
    }

    Ok(Group {
        block_start,
        indent,
        content_start,
        first_end,
        first_content,
        titled,
        lines: group,
    })
}

/// The card's bullet start and its property lines as (key, value), after finding the card as
/// [`card_property_edit`] does.
pub fn card_properties(
    text: &str,
    block_start: usize,
    first_line: &str,
) -> Result<(usize, Vec<(String, String)>), CardRefusal> {
    let group = read_group(text, block_start, first_line)?;
    let properties = group
        .lines
        .iter()
        .filter_map(|&(start, end, _)| {
            let (key, value) = text[start..end].split_once("::")?;
            Some((key.trim().to_owned(), value.trim().to_owned()))
        })
        .collect();
    Ok((group.block_start, properties))
}

/// The replacements that write `values` (key, value) into the card whose bullet starts at
/// `block_start` and whose first line, without its dash, is `first_line`.
pub fn card_property_edit(
    text: &str,
    block_start: usize,
    first_line: &str,
    values: &[(&str, String)],
) -> Result<CardEdit, CardRefusal> {
    let Group {
        block_start,
        indent,
        content_start,
        first_end,
        first_content,
        titled,
        lines: group,
    } = read_group(text, block_start, first_line)?;
    let continuation = format!("{indent}  ");

    let mut replacements = Vec::new();
    let mut missing = Vec::new();
    for (key, value) in values {
        match group.iter().find(|(_, _, written)| written == key) {
            Some(&(start, end, written)) => replacements.push(Replacement {
                range: SourceRange::new(start, end),
                text: format!("{written}:: {value}"),
            }),
            None => missing.push(format!("{key}:: {value}")),
        }
    }
    if !missing.is_empty() {
        let opens_without_title = ["```", ">", "|", "#+"]
            .iter()
            .any(|opening| first_content.starts_with(opening));
        if titled && group.is_empty() && opens_without_title {
            // Logseq writes the properties before the text of a block with no title line.
            let lines: Vec<String> = missing;
            let text = format!(
                "{}\n{continuation}",
                lines.join(&format!("\n{continuation}"))
            );
            replacements.push(Replacement {
                range: SourceRange::new(content_start, content_start),
                text,
            });
        } else {
            let title_end = first_end - usize::from(text[..first_end].ends_with('\r'));
            let after = group.last().map_or(title_end, |&(_, end, _)| end);
            let eol = if text[after..].starts_with("\r\n") {
                "\r\n"
            } else {
                "\n"
            };
            let lines: String = missing
                .iter()
                .map(|line| format!("{eol}{continuation}{line}"))
                .collect();
            replacements.push(Replacement {
                range: SourceRange::new(after, after),
                text: lines,
            });
        }
    }
    replacements.sort_by_key(|replacement| replacement.range.start);
    Ok(CardEdit {
        block_start,
        replacements,
    })
}

/// The tree block that starts at `start`, at any depth.
fn tree_block_at(blocks: &[TreeBlock], start: usize) -> Option<&TreeBlock> {
    blocks.iter().find_map(|block| {
        if block.range.start == start {
            Some(block)
        } else if block.range.start < start && start < block.range.end {
            tree_block_at(&block.children, start)
        } else {
            None
        }
    })
}

/// The white space before a bullet's dash.
fn indent_at(text: &str, start: usize) -> &str {
    let rest = &text[start..];
    &rest[..rest.len() - rest.trim_start_matches([' ', '\t']).len()]
}

/// The edit that inserts a review summary, `lines` as [`crate::card_schedule::ReviewCounts`]
/// gives them, as the first child of the `{{cards}}` block whose bullet starts at
/// `block_start` and whose first line is `first_line`, before any children it has, as
/// Logseq 0.10.15's `insert-block-tree-after-target` with `sibling?` false inserts it
/// ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2115-L2123)).
/// The summary takes the indentation of the block's first child, or the block's own and a
/// tab, and its two children go one more level deeper, the step the first child takes. The block is found as a card is.
///
/// ```
/// use logseq_gardener_sdk::index::review_summary_edit;
///
/// let text = "- {{cards [[vim]]}}\n- After\n";
/// let lines = ["Summary: 1".to_owned(), "Remembered".to_owned(), "Forgotten".to_owned()];
/// let edit = review_summary_edit(text, 0, "{{cards [[vim]]}}", &lines).unwrap();
/// assert_eq!(
///     edit.apply(text),
///     "- {{cards [[vim]]}}\n\t- Summary: 1\n\t\t- Remembered\n\t\t- Forgotten\n- After\n"
/// );
/// ```
pub fn review_summary_edit(
    text: &str,
    block_start: usize,
    first_line: &str,
    lines: &[String; 3],
) -> Result<CardEdit, CardRefusal> {
    let block_start = find_card(text, block_start, first_line)?;
    let tree = block_tree(text);
    let block = tree_block_at(&tree.blocks, block_start).ok_or_else(|| CardRefusal::Gone {
        first_line: first_line.to_owned(),
    })?;
    let first_end = text[block_start..]
        .find('\n')
        .map_or(text.len(), |end| block_start + end);
    let eol = if text[..first_end].ends_with('\r') {
        "\r\n"
    } else {
        "\n"
    };
    let own = indent_at(text, block_start);
    // One level of the outline: what the first child adds to the block's indentation, or a
    // tab, Logseq's default, when the block has no children.
    let (at, step, before, after) = match block.children.first() {
        Some(child) => {
            let child_indent = indent_at(text, child.range.start);
            let step = child_indent
                .strip_prefix(own)
                .filter(|step| !step.is_empty())
                .unwrap_or("\t");
            (child.range.start, step, "", eol)
        }
        None => (block.range.end, "\t", eol, ""),
    };
    let indent = format!("{own}{step}");
    let [summary, remembered, forgotten] = lines;
    let inserted = format!(
        "{before}{indent}- {summary}{eol}{indent}{step}- {remembered}{eol}{indent}{step}- {forgotten}{after}"
    );
    Ok(CardEdit {
        block_start,
        replacements: vec![Replacement {
            range: SourceRange::new(at, at),
            text: inserted,
        }],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(pairs: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
        pairs.iter().map(|(k, v)| (*k, (*v).to_owned())).collect()
    }

    const SIX: [(&str, &str); 6] = [
        ("card-last-interval", "4"),
        ("card-repeats", "1"),
        ("card-ease-factor", "2.6"),
        ("card-next-schedule", "2026-12-25T15:00:00.000Z"),
        ("card-last-reviewed", "2026-12-21T15:00:00.000Z"),
        ("card-last-score", "5"),
    ];

    #[test]
    fn first_score_follows_the_id() {
        let text = "- Intro\n- What does zo do? #card\n  id:: 6763\n\t- Opens a fold\n- After\n";
        let edit = card_property_edit(text, 8, "What does zo do? #card", &values(&SIX)).unwrap();
        assert_eq!(
            edit.apply(text),
            "- Intro\n- What does zo do? #card\n  id:: 6763\n  card-last-interval:: 4\n  card-repeats:: 1\n  card-ease-factor:: 2.6\n  card-next-schedule:: 2026-12-25T15:00:00.000Z\n  card-last-reviewed:: 2026-12-21T15:00:00.000Z\n  card-last-score:: 5\n\t- Opens a fold\n- After\n"
        );
    }

    #[test]
    fn no_properties_go_after_the_title() {
        let text = "\t- Nested? #card\n\t\t- Yes";
        let edit = card_property_edit(text, 0, "Nested? #card", &values(&SIX[..2])).unwrap();
        assert_eq!(
            edit.apply(text),
            "\t- Nested? #card\n\t  card-last-interval:: 4\n\t  card-repeats:: 1\n\t\t- Yes"
        );
    }

    #[test]
    fn scored_again_keeps_positions() {
        let text = "- Q #card\n  card-last-interval:: -1\n  card-repeats:: 1\n  id:: x\n  card-ease-factor:: 2.5\n  card-next-schedule:: 2026-04-13T04:00:00.000Z\n  card-last-reviewed:: 2026-04-12T08:33:28.864Z\n  card-last-score:: 1\n\t- A\n";
        let edit = card_property_edit(text, 0, "Q #card", &values(&SIX)).unwrap();
        assert_eq!(
            edit.apply(text),
            "- Q #card\n  card-last-interval:: 4\n  card-repeats:: 1\n  id:: x\n  card-ease-factor:: 2.6\n  card-next-schedule:: 2026-12-25T15:00:00.000Z\n  card-last-reviewed:: 2026-12-21T15:00:00.000Z\n  card-last-score:: 5\n\t- A\n"
        );
        assert_eq!(edit.replacements.len(), 6);
    }

    #[test]
    fn reset_keeps_positions_and_due() {
        let text = "- Q #card\n  card-last-interval:: 4\n  card-repeats:: 1\n  card-ease-factor:: 2.6\n  card-next-schedule:: 2099-01-01T00:00:00.000Z\n  card-last-reviewed:: 2026-12-21T15:00:00.000Z\n  card-last-score:: 5\n";
        let reset = crate::card_schedule::reset_properties();
        let edit = card_property_edit(text, 0, "Q #card", &reset).unwrap();
        let after = edit.apply(text);
        assert_eq!(
            after,
            "- Q #card\n  card-last-interval:: -1\n  card-repeats:: 0\n  card-ease-factor:: 2.5\n  card-next-schedule:: nil\n  card-last-reviewed:: nil\n  card-last-score:: nil\n"
        );
        let (_, properties) = card_properties(&after, 0, "Q #card").unwrap();
        assert!(crate::cards::Schedule::from_properties(&properties).is_due(0));
    }

    #[test]
    fn reset_adds_lines_in_logseq_order() {
        let text = "- Q #card\n";
        let reset = crate::card_schedule::reset_properties();
        let edit = card_property_edit(text, 0, "Q #card", &reset).unwrap();
        assert_eq!(
            edit.apply(text),
            "- Q #card\n  card-last-interval:: -1\n  card-repeats:: 0\n  card-ease-factor:: 2.5\n  card-last-reviewed:: nil\n  card-next-schedule:: nil\n  card-last-score:: nil\n"
        );
    }

    #[test]
    fn finds_a_moved_card() {
        let text = "- New block\n- Q #card\n";
        let edit = card_property_edit(text, 0, "Q #card", &values(&SIX[5..])).unwrap();
        assert_eq!(edit.block_start, 12);
        assert_eq!(
            edit.apply(text),
            "- New block\n- Q #card\n  card-last-score:: 5\n"
        );
    }

    #[test]
    fn refuses_a_duplicate_or_missing_card() {
        let text = "- Other\n- Q #card\n- Q #card\n";
        assert!(matches!(
            card_property_edit(text, 0, "Q #card", &values(&SIX)),
            Err(CardRefusal::Ambiguous { .. })
        ));
        assert!(matches!(
            card_property_edit(text, 0, "Gone #card", &values(&SIX)),
            Err(CardRefusal::Gone { .. })
        ));
    }

    #[test]
    fn titleless_block_gets_properties_first() {
        let text = "- ```\n  code\n  ```\n";
        let first = block_text(text, 0);
        let edit = card_property_edit(text, 0, &first, &values(&SIX[..1])).unwrap();
        assert_eq!(
            edit.apply(text),
            "- card-last-interval:: 4\n  ```\n  code\n  ```\n"
        );
    }

    #[test]
    fn keeps_crlf_lines() {
        let text = "- Q #card\r\n  id:: 1\r\n- Next\r\n";
        let edit = card_property_edit(text, 0, "Q #card", &values(&SIX[5..])).unwrap();
        assert_eq!(
            edit.apply(text),
            "- Q #card\r\n  id:: 1\r\n  card-last-score:: 5\r\n- Next\r\n"
        );
    }

    #[test]
    fn summary_goes_before_the_children() {
        let text = "- Intro\n- {{cards [[vim]]}}\n\t- Summary: old\n\t\t- R\n- After\n";
        let lines = ["S".to_owned(), "R".to_owned(), "F".to_owned()];
        let edit = review_summary_edit(text, 8, "{{cards [[vim]]}}", &lines).unwrap();
        assert_eq!(
            edit.apply(text),
            "- Intro\n- {{cards [[vim]]}}\n\t- S\n\t\t- R\n\t\t- F\n\t- Summary: old\n\t\t- R\n- After\n"
        );
    }

    #[test]
    fn summary_under_a_nested_deck_at_the_end() {
        let text = "- Decks\n\t- {{cards}}";
        let lines = ["S".to_owned(), "R".to_owned(), "F".to_owned()];
        let edit = review_summary_edit(text, 8, "{{cards}}", &lines).unwrap();
        assert_eq!(
            edit.apply(text),
            "- Decks\n\t- {{cards}}\n\t\t- S\n\t\t\t- R\n\t\t\t- F"
        );
    }

    #[test]
    fn summary_refuses_a_deck_edited_away() {
        let lines = ["S".to_owned(), "R".to_owned(), "F".to_owned()];
        assert_eq!(
            review_summary_edit("- Other\n", 0, "{{cards [[vim]]}}", &lines),
            Err(CardRefusal::Gone {
                first_line: "{{cards [[vim]]}}".to_owned()
            })
        );
    }

    #[test]
    fn summary_indents_with_the_childrens_spaces() {
        let text = "- {{cards}}\n  - old\n";
        let lines = ["S".to_owned(), "R".to_owned(), "F".to_owned()];
        let edit = review_summary_edit(text, 0, "{{cards}}", &lines).unwrap();
        assert_eq!(
            edit.apply(text),
            "- {{cards}}\n  - S\n    - R\n    - F\n  - old\n"
        );
    }
}
