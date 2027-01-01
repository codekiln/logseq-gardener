//! Following a plugin's block name through the page's later changes.
//!
//! A block name is a block's first line in one page version. The server records, for each
//! change Neovim sends, the lines the change touched and how it moved the lines after it, so a
//! name from an older version can be moved to the current one. A name goes stale when a change
//! touched its block's own lines, so an edit with it never overwrites someone's typing.

use lsp_types::TextDocumentContentChangeEvent;

use super::blocks;

/// What one change did to the lines of the text before it, counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Step {
    /// The first and last lines of the blocks the change touched, or `None` when it touched
    /// no line's text.
    touched: Option<(u32, u32)>,
    /// The first line the change moves.
    from: u32,
    /// How far it moves that line and each line after it.
    by: i64,
}

/// The step of `change`, in the form [`blocks::line_start_form`] gives it, against `text`,
/// the text before the change, or `None` for a change that replaces the whole text.
pub(crate) fn step(text: &str, change: &TextDocumentContentChangeEvent) -> Option<Step> {
    let range = change.range?;
    let (start, end) = (range.start, range.end);
    let added = i64::try_from(change.text.matches('\n').count()).unwrap_or(i64::MAX);
    // The change's last line keeps its text, only moved, when the change ends at its start
    // and what comes before it still ends a line.
    let end_kept = end.character == 0
        && (end.line > start.line || start == end)
        && (change.text.ends_with('\n') || (change.text.is_empty() && start.character == 0));
    let last = if end_kept {
        i64::from(end.line) - 1
    } else {
        i64::from(end.line)
    };
    // A change at the start of a line can also end or extend the block on the line above.
    let first = if start.character == 0 && !keeps_block_above(text, change) {
        i64::from(start.line) - 1
    } else {
        i64::from(start.line)
    };
    let touched = (first.max(0) <= last).then(|| {
        let first = u32::try_from(first.max(0)).unwrap_or(0);
        let last = u32::try_from(last).unwrap_or(u32::MAX);
        (block_holding(text, first), last)
    });
    Some(Step {
        touched,
        from: if end_kept { end.line } else { end.line + 1 },
        by: added - i64::from(end.line - start.line),
    })
}

/// Whether a change that starts at the start of a line leaves the own text of the block on the
/// line above as it was, such as one that adds a child under it. Only a change of whole lines
/// is checked; any other change may have changed that block.
fn keeps_block_above(text: &str, change: &TextDocumentContentChangeEvent) -> bool {
    let Some(range) = change.range else {
        return false;
    };
    if range.start.line == 0 || range.start.character != 0 || range.end.character != 0 {
        return false;
    }
    let above = block_holding(text, range.start.line - 1) as usize;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let (start, end) = (range.start.line as usize, range.end.line as usize);
    if start > lines.len() {
        return false;
    }
    let after = [
        lines[..start].concat(),
        change.text.clone(),
        lines[end.min(lines.len())..].concat(),
    ]
    .concat();
    let own = |text: &str| blocks::own_lines(text, above + 1).map(|own| own.text);
    own(text).is_some_and(|before| Some(before) == own(&after))
}

/// The first line of the block whose own lines hold `line`, both counted from 0, or `line`
/// itself when no block holds it, such as a page property line.
fn block_holding(text: &str, line: u32) -> u32 {
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    let Some(&offset) = starts.get(line as usize) else {
        return line;
    };
    // Walk the blocks from the top, so a line inside a code fence that looks like a bullet
    // stays with the block that holds the fence.
    let mut at = 0;
    while at <= line as usize {
        match blocks::own_lines(text, at + 1) {
            Some(own) if offset < own.end => return u32::try_from(at).unwrap_or(line),
            Some(own) => at = starts.partition_point(|&start| start < own.end),
            None => at += 1,
        }
    }
    line
}

/// `line`, a block's first line counted from 0, after `step`, or `None` when the step touched
/// the block.
pub(crate) fn follow(line: u32, step: &Step) -> Option<u32> {
    if let Some((first, last)) = step.touched
        && (first..=last).contains(&line)
    {
        return None;
    }
    if line < step.from {
        return Some(line);
    }
    u32::try_from(i64::from(line) + step.by).ok()
}

#[cfg(test)]
mod tests {
    use lsp_types::{Position, Range};

    use super::*;

    const PAGE: &str = "- a\n- b\n  more of b\n\t- child of b\n- c\n";

    fn change(start: (u32, u32), end: (u32, u32), text: &str) -> TextDocumentContentChangeEvent {
        TextDocumentContentChangeEvent {
            range: Some(Range::new(
                Position::new(start.0, start.1),
                Position::new(end.0, end.1),
            )),
            range_length: None,
            text: text.to_owned(),
        }
    }

    /// Where each of the page's blocks, `a` on 0, `b` on 1, the child on 3 and `c` on 4, goes.
    fn moved(change: &TextDocumentContentChangeEvent) -> Vec<Option<u32>> {
        let step = step(PAGE, change).expect("a range");
        [0, 1, 3, 4].iter().map(|&line| follow(line, &step)).collect()
    }

    #[test]
    fn a_property_added_to_the_first_block_moves_the_others() {
        // `type:: book` goes in as a new line after `- a`.
        assert_eq!(
            moved(&change((1, 0), (1, 0), "  type:: book\n")),
            [None, Some(2), Some(4), Some(5)]
        );
    }

    #[test]
    fn typing_in_a_block_makes_only_it_stale() {
        assert_eq!(
            moved(&change((2, 4), (2, 6), "the rest")),
            [Some(0), None, Some(3), Some(4)]
        );
        assert_eq!(
            moved(&change((1, 3), (1, 3), "x")),
            [Some(0), None, Some(3), Some(4)]
        );
    }

    #[test]
    fn a_line_appended_to_a_block_makes_it_stale() {
        // A continuation line typed at the start of the child's line belongs to `b`.
        assert_eq!(
            moved(&change((3, 0), (3, 0), "  even more\n")),
            [Some(0), None, Some(4), Some(5)]
        );
    }

    #[test]
    fn a_child_added_leaves_its_parent_usable() {
        // A second child of `b`, after the first.
        assert_eq!(
            moved(&change((4, 0), (4, 0), "\t- another child\n")),
            [Some(0), Some(1), Some(3), Some(5)]
        );
        // A first child of `a`.
        assert_eq!(
            moved(&change((1, 0), (1, 0), "\t- child of a\n")),
            [Some(0), Some(2), Some(4), Some(5)]
        );
    }

    #[test]
    fn a_bullet_added_inside_an_open_fence_changes_the_fenced_block() {
        let page = "- code\n  ```\n- next\n";
        let step = step(page, &change((2, 0), (2, 0), "- inside\n")).expect("a range");
        assert_eq!(follow(0, &step), None);
    }

    #[test]
    fn a_child_changed_leaves_its_parent_usable() {
        assert_eq!(
            moved(&change((3, 5), (3, 10), "kid")),
            [Some(0), Some(1), None, Some(4)]
        );
    }

    #[test]
    fn a_block_removed_above_moves_the_rest_up() {
        // Removing `c`'s line leaves the child above it as it was.
        assert_eq!(
            moved(&change((4, 0), (5, 0), "")),
            [Some(0), Some(1), Some(3), None]
        );
        // Removing `a`'s line moves every block up one.
        assert_eq!(
            moved(&change((0, 0), (1, 0), "")),
            [None, Some(0), Some(2), Some(3)]
        );
    }

    #[test]
    fn a_block_added_at_the_top_moves_every_block() {
        assert_eq!(
            moved(&change((0, 0), (0, 0), "- new\n")),
            [Some(1), Some(2), Some(4), Some(5)]
        );
    }

    #[test]
    fn a_change_joining_lines_touches_both_blocks() {
        // Backspace at the start of `c` joins it to the child's line.
        assert_eq!(
            moved(&change((3, 14), (4, 2), "")),
            [Some(0), Some(1), None, None]
        );
    }

    #[test]
    fn a_whole_text_change_follows_nothing() {
        let whole = TextDocumentContentChangeEvent {
            range: None,
            range_length: None,
            text: String::new(),
        };
        assert_eq!(step(PAGE, &whole), None);
    }

    #[test]
    fn a_fenced_line_that_looks_like_a_bullet_belongs_to_its_block() {
        let page = "- code\n  ```\n  - not a block\n  ```\n- next\n";
        let step = step(page, &change((2, 4), (2, 7), "really")).expect("a range");
        assert_eq!(follow(0, &step), None);
        assert_eq!(follow(4, &step), Some(4));
    }
}
