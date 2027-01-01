//! Following a plugin's block name through the page's later changes.
//!
//! A block name is a block's first line in one page version. The server records, for each
//! change Neovim sends, the lines the change touched and how it moved the lines after it, so a
//! name from an older version can be moved to the current one. A name goes stale when a change
//! touched its block's own lines, so an edit with it never overwrites someone's typing.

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

/// The step from `old` to `new`, the texts before and after one change.
///
/// Neovim can report a change as more than it changed, such as a property line added after a
/// block's first line as a new line that replaces the next block's first line, so the step
/// compares the two texts line by line instead of reading the change's range.
pub(crate) fn step(old: &str, new: &str) -> Step {
    let change = blocks::change(old, new);
    let start = change.line;
    let replaced = old[change.start..change.end].split_inclusive('\n').count();
    let written = change.text.split_inclusive('\n').count();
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
    Step {
        touched,
        from: start + replaced,
        by: written.cast_signed() - replaced.cast_signed(),
    }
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

    /// Where each of the page's blocks, `a` on 0, `b` on 1, the child on 3 and `c` on 4, goes.
    fn moved(start: (usize, usize), end: (usize, usize), new: &str) -> Vec<Option<usize>> {
        let step = step(PAGE, &replaced(PAGE, start, end, new));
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
    fn a_whole_text_change_follows_the_unchanged_blocks() {
        let step = step(PAGE, &PAGE.replace("- c\n", "- c, typed\n"));
        assert_eq!(follow(1, &step), Some(1));
        assert_eq!(follow(4, &step), None);
    }

    #[test]
    fn a_page_without_a_final_newline() {
        let step = step("- a\n- b", "- a\n- b\n  type:: book");
        assert_eq!(follow(0, &step), Some(0));
        assert_eq!(follow(1, &step), None);
    }

    #[test]
    fn a_fenced_line_that_looks_like_a_bullet_belongs_to_its_block() {
        let page = "- code\n  ```\n  - not a block\n  ```\n- next\n";
        let step = step(page, &replaced(page, (2, 4), (2, 7), "really"));
        assert_eq!(follow(0, &step), None);
        assert_eq!(follow(4, &step), Some(4));
    }

    #[test]
    fn a_bullet_added_inside_an_open_fence_changes_the_fenced_block() {
        let page = "- code\n  ```\n- next\n";
        let step = step(page, &replaced(page, (2, 0), (2, 0), "- inside\n"));
        assert_eq!(follow(0, &step), None);
    }
}
