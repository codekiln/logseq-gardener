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
    /// no block's own text.
    touched: Option<(usize, usize)>,
    /// The first line the change moves.
    from: usize,
    /// How far it moves that line and each line after it.
    by: isize,
}

/// The step from `old` to `new`, the texts before and after `change`, or `None` for a change
/// that replaced the whole text or whose texts don't match it.
///
/// Neovim can report a change as more than it changed, such as a property line added after a
/// block's first line as a new line that replaces the next block's first line, so the step
/// compares the lines the change's range covers before and after it, one by one. Comparing
/// only inside the range keeps a block that was removed from taking the name of a block with
/// the same text elsewhere.
pub(crate) fn step(old: &str, new: &str, change: &TextDocumentContentChangeEvent) -> Option<Step> {
    let range = change.range?;
    let (start, end) = (range.start, range.end);
    // The range's last line keeps its text, only moved, when the change ends at its start and
    // what comes before it still ends a line.
    let end_kept = end.character == 0
        && (change.text.ends_with('\n') || (change.text.is_empty() && start.character == 0));
    let first_line = start.line as usize;
    let past = (end.line as usize + usize::from(!end_kept)).max(first_line);
    let old_starts = line_starts(old);
    let new_starts = line_starts(new);
    let grown = new_starts.len().cast_signed() - old_starts.len().cast_signed();
    let at =
        |starts: &[usize], text: &str, line: usize| starts.get(line).copied().unwrap_or(text.len());
    let old_end = at(&old_starts, old, past);
    let new_past = past.checked_add_signed(grown)?;
    let new_end = at(&new_starts, new, new_past);
    let head = at(&old_starts, old, first_line);
    // Outside the range's lines the texts must agree, or the range isn't this change's.
    if head > new.len()
        || old[..head] != new[..head]
        || old[old_end..] != new[new_end..]
        || new_end < head
    {
        return None;
    }
    let inside = blocks::change(&old[head..old_end], &new[head..new_end]);
    let start = first_line + inside.line;
    let replaced = old[head + inside.start..head + inside.end]
        .split_inclusive('\n')
        .count();
    let written = inside.text.split_inclusive('\n').count();
    // Lines added or removed right after a block can end it differently, as a continuation
    // line does, so that block counts as touched unless its own text stayed the same.
    let first = if start > 0 && !keeps_block_above(old, new, start) {
        start - 1
    } else {
        start
    };
    let touched = (replaced > 0 || first < start).then(|| {
        (
            block_holding(old, first),
            (start + replaced).saturating_sub(1).max(first),
        )
    });
    Some(Step {
        touched,
        from: start + replaced,
        by: written.cast_signed() - replaced.cast_signed(),
    })
}

/// The byte offset where each line of `text` starts, one for each line it has.
fn line_starts(text: &str) -> Vec<usize> {
    text.split_inclusive('\n')
        .scan(0, |at, line| {
            let start = *at;
            *at += line.len();
            Some(start)
        })
        .collect()
}

/// Whether a block starts on `line`, counted from 0, of `text`: a bullet line outside the code
/// fence of a block above it.
pub(crate) fn starts_block(text: &str, line: usize) -> bool {
    blocks::own_lines(text, line + 1).is_some() && block_holding(text, line) == line
}

/// Whether the block on the line above `line`, counted from 0, has the same own text in
/// `old` and `new`, which share every line before `line`.
fn keeps_block_above(old: &str, new: &str, line: usize) -> bool {
    let above = block_holding(old, line - 1);
    let own = |text: &str| blocks::own_lines(text, above + 1).map(|own| own.text);
    own(old).is_some_and(|before| Some(before) == own(new))
}

/// The first line of the block whose own lines hold `line`, both counted from 0, or `line`
/// itself when no block holds it, such as a page property line.
fn block_holding(text: &str, line: usize) -> usize {
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    let Some(&offset) = starts.get(line) else {
        return line;
    };
    // Walk the blocks from the top, so a line inside a code fence that looks like a bullet
    // stays with the block that holds the fence.
    let mut at = 0;
    while at <= line {
        match blocks::own_lines(text, at + 1) {
            Some(own) if offset < own.end => return at,
            Some(own) => at = starts.partition_point(|&start| start < own.end),
            None => at += 1,
        }
    }
    line
}

/// `line`, a block's first line counted from 0, after `step`, or `None` when the step touched
/// the block.
pub(crate) fn follow(line: usize, step: &Step) -> Option<usize> {
    if let Some((first, last)) = step.touched
        && (first..=last).contains(&line)
    {
        return None;
    }
    if line < step.from {
        return Some(line);
    }
    line.checked_add_signed(step.by)
}

#[cfg(test)]
mod tests {
    use lsp_types::{Position, Range};

    use super::*;

    const PAGE: &str = "- a\n- b\n  more of b\n\t- child of b\n- c\n";

    /// `text` with the characters from `start` to `end`, each a line and a column counted from
    /// 0, replaced by `new`.
    fn replaced(text: &str, start: (usize, usize), end: (usize, usize), new: &str) -> String {
        let offset = |(line, column): (usize, usize)| {
            text.split_inclusive('\n')
                .take(line)
                .map(str::len)
                .sum::<usize>()
                + column
        };
        [&text[..offset(start)], new, &text[offset(end)..]].concat()
    }

    /// The step of replacing the characters from `start` to `end` of `text` by `new`.
    fn stepped(text: &str, start: (usize, usize), end: (usize, usize), new: &str) -> Step {
        let position = |(line, column): (usize, usize)| {
            Position::new(u32::try_from(line).unwrap(), u32::try_from(column).unwrap())
        };
        let change = TextDocumentContentChangeEvent {
            range: Some(Range::new(position(start), position(end))),
            range_length: None,
            text: new.to_owned(),
        };
        step(text, &replaced(text, start, end, new), &change).expect("a step")
    }

    /// Where each of the page's blocks, `a` on 0, `b` on 1, the child on 3 and `c` on 4, goes.
    fn moved(start: (usize, usize), end: (usize, usize), new: &str) -> Vec<Option<usize>> {
        let step = stepped(PAGE, start, end, new);
        [0, 1, 3, 4]
            .iter()
            .map(|&line| follow(line, &step))
            .collect()
    }

    #[test]
    fn a_property_added_to_the_first_block_moves_the_others() {
        // `type:: book` goes in as a new line after `- a`.
        assert_eq!(
            moved((1, 0), (1, 0), "  type:: book\n"),
            [None, Some(2), Some(4), Some(5)]
        );
        // Neovim reports the same edit as replacing `- b` with the property line and `- b`.
        assert_eq!(
            moved((1, 0), (1, 3), "  type:: book\n- b"),
            [None, Some(2), Some(4), Some(5)]
        );
    }

    #[test]
    fn typing_in_a_block_makes_only_it_stale() {
        assert_eq!(
            moved((2, 4), (2, 6), "the rest"),
            [Some(0), None, Some(3), Some(4)]
        );
        assert_eq!(
            moved((1, 3), (1, 3), "x"),
            [Some(0), None, Some(3), Some(4)]
        );
    }

    #[test]
    fn a_line_appended_to_a_block_makes_it_stale() {
        // A continuation line typed at the start of the child's line belongs to `b`.
        assert_eq!(
            moved((3, 0), (3, 0), "  even more\n"),
            [Some(0), None, Some(4), Some(5)]
        );
    }

    #[test]
    fn a_child_added_leaves_its_parent_usable() {
        // A second child of `b`, after the first.
        assert_eq!(
            moved((4, 0), (4, 0), "\t- another child\n"),
            [Some(0), Some(1), Some(3), Some(5)]
        );
        // A first child of `a`.
        assert_eq!(
            moved((1, 0), (1, 0), "\t- child of a\n"),
            [Some(0), Some(2), Some(4), Some(5)]
        );
    }

    #[test]
    fn a_child_changed_leaves_its_parent_usable() {
        assert_eq!(
            moved((3, 5), (3, 10), "kid"),
            [Some(0), Some(1), None, Some(4)]
        );
    }

    #[test]
    fn a_block_removed_moves_the_rest_up() {
        // Removing `c`'s line leaves the child above it as it was.
        assert_eq!(moved((4, 0), (5, 0), ""), [Some(0), Some(1), Some(3), None]);
        // Removing `a`'s line moves every block up one.
        assert_eq!(moved((0, 0), (1, 0), ""), [None, Some(0), Some(2), Some(3)]);
    }

    #[test]
    fn a_block_added_at_the_top_or_the_end_moves_only_what_follows() {
        assert_eq!(
            moved((0, 0), (0, 0), "- new\n"),
            [Some(1), Some(2), Some(4), Some(5)]
        );
        assert_eq!(
            moved((5, 0), (5, 0), "- new\n"),
            [Some(0), Some(1), Some(3), Some(4)]
        );
    }

    #[test]
    fn a_change_joining_lines_touches_both_blocks() {
        // Backspace at the start of `c` joins it to the child's line.
        assert_eq!(moved((3, 14), (4, 2), ""), [Some(0), Some(1), None, None]);
    }

    #[test]
    fn a_whole_text_change_follows_nothing() {
        let change = TextDocumentContentChangeEvent {
            range: None,
            range_length: None,
            text: PAGE.to_owned(),
        };
        assert_eq!(step(PAGE, PAGE, &change), None);
    }

    #[test]
    fn a_removed_block_keeps_its_name_from_a_block_with_the_same_text() {
        let page = "- a\n\t- c1\n- a\n\t- c2\n";
        let step = stepped(page, (0, 0), (2, 0), "");
        assert_eq!(follow(0, &step), None);
        assert_eq!(follow(2, &step), Some(0));
        let step = stepped("-\n-\n", (0, 0), (1, 0), "");
        assert_eq!(follow(0, &step), None);
        assert_eq!(follow(1, &step), Some(0));
    }

    #[test]
    fn a_page_without_a_final_newline() {
        let step = stepped("- a\n- b", (1, 3), (1, 3), "\n  type:: book");
        assert_eq!(follow(0, &step), Some(0));
        assert_eq!(follow(1, &step), None);
    }

    #[test]
    fn a_fenced_line_that_looks_like_a_bullet_belongs_to_its_block() {
        let page = "- code\n  ```\n  - not a block\n  ```\n- next\n";
        let step = stepped(page, (2, 4), (2, 7), "really");
        assert_eq!(follow(0, &step), None);
        assert_eq!(follow(4, &step), Some(4));
    }

    #[test]
    fn a_bullet_inside_a_fence_starts_no_block() {
        let page = "- x ```\n- b\n  ```\n";
        assert!(starts_block("- a\n- b\n", 1));
        assert!(!starts_block("- code\n  ```\n  - inside\n", 2));
        assert!(starts_block(page, 0));
    }

    #[test]
    fn a_bullet_added_inside_an_open_fence_changes_the_fenced_block() {
        let page = "- code\n  ```\n- next\n";
        let step = stepped(page, (2, 0), (2, 0), "- inside\n");
        assert_eq!(follow(0, &step), None);
    }
}
