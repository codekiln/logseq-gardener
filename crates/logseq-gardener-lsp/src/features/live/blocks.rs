//! A block's own lines in a page's text: what the browser's editor shows, and what an edit
//! from the browser replaces.

use lsp_types::TextDocumentContentChangeEvent;

/// The lines a block owns: its bullet line and its continuation lines, without its children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OwnLines {
    /// Byte offsets of the bullet line's start and of the start of the line after the block's
    /// last line, or the end of the text.
    pub(crate) start: usize,
    pub(crate) end: usize,
    /// The whitespace before the bullet.
    indent: String,
    /// The block's text without its bullet and indentation, one line per line.
    pub(crate) text: String,
}

/// Whether a line starts a block: optional whitespace, then `-` alone or followed by a space.
fn bullet(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let indent = &line[..line.len() - trimmed.len()];
    let body = trimmed.trim_end_matches(['\n', '\r']);
    if body == "-" {
        Some((indent, ""))
    } else {
        body.strip_prefix("- ").map(|rest| (indent, rest))
    }
}

/// Whether a line, without its bullet, opens or closes a code fence.
fn fence(body: &str) -> bool {
    let body = body.trim_start();
    body.starts_with("```") || body.starts_with("~~~")
}

/// The own lines of the block whose bullet is on `line`, counted from 1, or `None` when that
/// line starts no block.
pub(crate) fn own_lines(text: &str, line: usize) -> Option<OwnLines> {
    let mut lines = text.split_inclusive('\n');
    let start: usize = lines
        .by_ref()
        .take(line.checked_sub(1)?)
        .map(str::len)
        .sum();
    let first = text[start..].split_inclusive('\n').next()?;
    let (indent, body) = bullet(first)?;
    let mut own = vec![body.to_owned()];
    let mut end = start + first.len();
    let mut fenced = fence(body);
    // Continuation lines are written indented two spaces past the bullet.
    let continuation = format!("{indent}  ");
    for next in text[end..].split_inclusive('\n') {
        if !fenced && bullet(next).is_some() {
            break;
        }
        let content = next.trim_end_matches(['\n', '\r']);
        let content = content
            .strip_prefix(continuation.as_str())
            .or_else(|| content.strip_prefix(indent))
            .unwrap_or(content);
        if fence(content) {
            fenced = !fenced;
        }
        own.push(content.to_owned());
        end += next.len();
    }
    Some(OwnLines {
        start,
        end,
        indent: indent.to_owned(),
        text: own.join("\n"),
    })
}

impl OwnLines {
    /// The text that replaces the block's own lines so that the block holds `content`, with
    /// the block's bullet and indentation and each continuation line indented as Logseq
    /// writes it.
    #[cfg(test)]
    pub(crate) fn replacement(&self, source: &str, content: &str) -> String {
        let mut out = write_block(&self.indent, content);
        if source[..self.end].ends_with('\n') {
            out.push('\n');
        }
        out
    }
}

/// Whether a line of a block's own text is a property line, `key:: value` or `key::`.
fn property(line: &str) -> bool {
    line.split_once("::").is_some_and(|(key, value)| {
        !key.is_empty()
            && !key.contains(char::is_whitespace)
            && !key.contains(':')
            && (value.is_empty() || value.starts_with(' '))
    })
}

/// A block's own text, as [`own_lines`] gives it, with its fold set as Logseq writes it:
/// `collapsed:: true` after the block's last property line when `collapsed`, and no
/// `collapsed::` line otherwise.
pub(crate) fn with_collapsed(text: &str, collapsed: bool) -> String {
    let mut lines: Vec<&str> = text.split('\n').collect();
    let properties = 1 + lines[1..].iter().take_while(|line| property(line)).count();
    let found = (1..properties).find(|&at| lines[at].starts_with("collapsed::"));
    match (found, collapsed) {
        (Some(at), true) => lines[at] = "collapsed:: true",
        (None, true) => lines.insert(properties, "collapsed:: true"),
        (Some(at), false) => {
            lines.remove(at);
        }
        (None, false) => {}
    }
    lines.join("\n")
}

/// A block that holds `content`, with `indent` before its bullet and each continuation line
/// indented two spaces past the bullet, as Logseq writes it, without a final newline.
fn write_block(indent: &str, content: &str) -> String {
    let mut out = String::new();
    // Split on newlines, not `lines`, so blank lines at the end of the block stay.
    for (number, line) in content.split('\n').enumerate() {
        if number == 0 {
            out.push_str(indent);
            out.push_str(if line.is_empty() { "-" } else { "- " });
        } else {
            out.push('\n');
            if !line.is_empty() {
                out.push_str(indent);
                out.push_str("  ");
            }
        }
        out.push_str(line);
    }
    out
}

/// The lines of `write_block`.
fn block_lines(indent: &str, content: &str) -> Vec<String> {
    write_block(indent, content)
        .split('\n')
        .map(str::to_owned)
        .collect()
}

/// What an edit from the browser's block editor does besides setting the block's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Action {
    /// Only set the text.
    Text,
    /// Enter: the block keeps the text before the cursor and a new block holds `rest`, the
    /// text after it.
    Split { rest: String },
    /// Tab: move the block with its children under the block above it.
    Indent,
    /// Shift+Tab: move the block with its children out of its parent; with `logical`, after
    /// the parent's other children.
    Outdent { logical: bool },
    /// `Mod+Shift+Up` or `Mod+Shift+Down`: move the block with its children above the block
    /// before it, or below the block after it.
    Move { up: bool },
}

/// A page's lines without their newlines, and whether the last one ended with a newline.
fn split_lines(text: &str) -> (Vec<String>, bool) {
    let trailing = text.ends_with('\n');
    let body = text.strip_suffix('\n').unwrap_or(text);
    if text.is_empty() {
        return (Vec::new(), false);
    }
    (body.split('\n').map(str::to_owned).collect(), trailing)
}

/// The first line of each block, counted from 0, and the width of its indentation. A `- `
/// line inside a code fence starts no block. As `outline` in `lua/lsg/outline.lua`.
fn outline(lines: &[String]) -> Vec<(usize, usize)> {
    let mut starts = Vec::new();
    let mut fenced = false;
    for (index, line) in lines.iter().enumerate() {
        if !fenced && let Some((indent, _)) = bullet(line) {
            starts.push((index, indent.len()));
        }
        let body = line.trim_start();
        if fence(body.strip_prefix("- ").unwrap_or(body)) {
            fenced = !fenced;
        }
    }
    starts
}

/// The leading whitespace of a line.
fn leading(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// Whether a line is a property Logseq's editor keeps out of sight, so Enter leaves it on the
/// block: `id::` and `collapsed::`.
fn hidden_property(line: &str) -> bool {
    line.trim()
        .split_once("::")
        .is_some_and(|(key, _)| key == "id" || key == "collapsed")
}

/// Whether a line is the property `collapsed:: true`.
fn collapsed_line(line: &str) -> bool {
    line.trim()
        .split_once("::")
        .is_some_and(|(key, value)| key == "collapsed" && value.trim() == "true")
}

/// The page `text` after the block whose bullet is on `line`, counted from 1, takes `content`
/// as its own text and then `action`, and the line, counted from 1, of the block the
/// browser's editor opens on next. `None` when that line starts no block. The outline edits
/// follow `indent_outdent_block` in `lua/lsg/outline.lua`, so Tab in the browser does what
/// Tab in Neovim does.
pub(crate) fn plan(
    text: &str,
    line: usize,
    content: &str,
    action: &Action,
) -> Option<(String, usize)> {
    let own = own_lines(text, line)?;
    let (mut lines, trailing) = split_lines(text);
    let at = line - 1;
    let own_count = text[own.start..own.end].split_inclusive('\n').count();
    let starts = outline(&lines);
    let k = starts.iter().position(|(index, _)| *index == at)?;
    let width = starts[k].1;
    // The line after the block's children.
    let subtree_end = |starts: &[(usize, usize)], k: usize, count: usize| {
        starts[k + 1..]
            .iter()
            .find(|(_, w)| *w <= starts[k].1)
            .map_or(count, |(index, _)| *index)
    };
    let focus = match action {
        Action::Text => {
            lines.splice(at..at + own_count, block_lines(&own.indent, content));
            at
        }
        Action::Split { rest } => {
            // The block keeps its `id::` and `collapsed::`, which Logseq's editor doesn't show,
            // and the blank lines after it stay after the new block.
            let whole = rest.trim_start();
            let at_start = content.trim().is_empty() && !whole.trim().is_empty();
            let (kept, rest): (Vec<&str>, Vec<&str>) =
                rest.split('\n').partition(|line| hidden_property(line));
            let rest = rest.join("\n");
            let blank = rest.len() - rest.trim_end_matches('\n').len();
            let rest = rest.trim_start().trim_end_matches('\n');
            let mut content = content.trim_end_matches('\n').to_owned();
            for line in kept {
                content.push('\n');
                content.push_str(line);
            }
            let content = content.as_str();
            let tail = vec![String::new(); blank];
            if at_start {
                // Logseq puts an empty block above, so the block keeps its properties.
                let mut new = vec![format!("{}-", own.indent)];
                new.extend(block_lines(&own.indent, whole));
                lines.splice(at..at + own_count, new);
                at
            } else {
                let before = block_lines(&own.indent, content);
                let before_count = before.len();
                let child = starts.get(k + 1).filter(|(_, w)| *w > width);
                let collapsed = own.text.lines().any(collapsed_line);
                match child {
                    Some((child, _)) if !collapsed => {
                        // The new block becomes the first child.
                        let child_indent = leading(&lines[*child]).to_owned();
                        let mut new = before;
                        new.extend(block_lines(&child_indent, rest));
                        new.extend(tail);
                        lines.splice(at..at + own_count, new);
                        at + before_count
                    }
                    _ => {
                        // The new block follows the block's children, before any blank lines.
                        let mut end = subtree_end(&starts, k, lines.len()).max(at + own_count);
                        while end > at + own_count && lines[end - 1].trim().is_empty() {
                            end -= 1;
                        }
                        let insert = end + before_count - own_count;
                        lines.splice(at..at + own_count, before);
                        let mut new = block_lines(&own.indent, rest);
                        new.extend(tail);
                        lines.splice(insert..insert, new);
                        insert
                    }
                }
            }
        }
        Action::Move { up } => {
            lines.splice(at..at + own_count, block_lines(&own.indent, content));
            move_block(&mut lines, at, *up)
        }
        Action::Indent | Action::Outdent { .. } => {
            lines.splice(at..at + own_count, block_lines(&own.indent, content));
            let starts = outline(&lines);
            let k = starts.iter().position(|(index, _)| *index == at)?;
            let last = subtree_end(&starts, k, lines.len());
            // Logseq indents with tabs, and so do the Neovim keys.
            let unit = "\t";
            // The block above at the same level, and the parent block.
            let mut sibling = None;
            let mut parent = None;
            for i in (0..k).rev() {
                if sibling.is_none() && starts[i].1 == width {
                    sibling = Some(i);
                }
                if starts[i].1 < width {
                    parent = Some(i);
                    break;
                }
            }
            if *action == Action::Indent {
                match sibling {
                    // Logseq indents a block only under the block above it at the same level.
                    None => at,
                    Some(sibling) => {
                        let moved: Vec<String> = lines[at..last]
                            .iter()
                            .map(|line| {
                                if line.is_empty() {
                                    line.clone()
                                } else {
                                    format!("{unit}{line}")
                                }
                            })
                            .collect();
                        // Logseq expands the block it indents under.
                        let collapsed = (starts[sibling].0 + 1..starts[sibling + 1].0)
                            .find(|index| collapsed_line(&lines[*index]));
                        match collapsed {
                            Some(collapsed) => {
                                let mut new = lines[collapsed + 1..at].to_vec();
                                new.extend(moved);
                                lines.splice(collapsed..last, new);
                                at - 1
                            }
                            None => {
                                lines.splice(at..last, moved);
                                at
                            }
                        }
                    }
                }
            } else {
                match parent {
                    // Logseq outdents only a block that has a parent block.
                    None => at,
                    Some(parent) => {
                        let moved: Vec<String> = lines[at..last]
                            .iter()
                            .map(|line| match line.strip_prefix(unit) {
                                Some(rest) => rest.to_owned(),
                                None => line.strip_prefix('\t').unwrap_or(line).to_owned(),
                            })
                            .collect();
                        if *action == (Action::Outdent { logical: true }) {
                            // The block moves after its parent's other children.
                            let parent_last = subtree_end(&starts, parent, lines.len());
                            let mut new = lines[last..parent_last].to_vec();
                            new.extend(moved);
                            lines.splice(at..parent_last, new);
                            at + (parent_last - last)
                        } else {
                            // The block keeps its place, so the blocks after it under the same
                            // parent become its children.
                            lines.splice(at..last, moved);
                            at
                        }
                    }
                }
            }
        }
    };
    let mut out = lines.join("\n");
    if trailing {
        out.push('\n');
    }
    Some((out, focus + 1))
}

/// Move the block whose bullet is on line `at`, counted from 0, with its children above the
/// block before it or below the block after it, as Logseq 0.10.15's `move-blocks-up-down`
/// does and as `move_block` in `lua/lsg/outline.lua` does for Neovim's `Alt+k` and `Alt+j`.
/// The block keeps its indentation: a first child moving up goes to the end of its parent's
/// previous sibling's children, and a last child moving down goes to the start of its parent's
/// next sibling's children. Returns the block's new first line; a block with nowhere to go
/// stays.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L799
fn move_block(lines: &mut Vec<String>, at: usize, up: bool) -> usize {
    let starts = outline(lines);
    let Some(k) = starts.iter().position(|(index, _)| *index == at) else {
        return at;
    };
    let width = starts[k].1;
    // The first line of block `i` and the line after its last child, without the blank lines
    // after it.
    let range = |i: usize| {
        let mut end = starts[i + 1..]
            .iter()
            .find(|(_, w)| *w <= starts[i].1)
            .map_or(lines.len(), |(index, _)| *index);
        while end > starts[i].0 + 1 && lines[end - 1].is_empty() {
            end -= 1;
        }
        (starts[i].0, end)
    };
    let (first, last) = range(k);
    // The block before it at the same level, its parent, and the first block after it at the
    // same or a smaller indent.
    let mut prev = None;
    let mut parent = None;
    for i in (0..k).rev() {
        if starts[i].1 < width {
            parent = Some(i);
            break;
        }
        if starts[i].1 == width && prev.is_none() {
            prev = Some(i);
        }
    }
    let after = (k + 1..starts.len()).find(|&i| starts[i].1 <= width);
    let block = lines[first..last].to_vec();
    if up {
        if let Some(prev) = prev {
            let (pf, pl) = range(prev);
            let mut new = block;
            new.extend_from_slice(&lines[pl..first]);
            new.extend_from_slice(&lines[pf..pl]);
            lines.splice(pf..last, new);
            return pf;
        }
        // A first child goes after the last line of its parent's previous sibling.
        let Some(parent) = parent else {
            return at;
        };
        let parent_width = starts[parent].1;
        let uncle = (0..parent)
            .rev()
            .take_while(|&i| starts[i].1 >= parent_width)
            .find(|&i| starts[i].1 == parent_width);
        let Some(uncle) = uncle else {
            return at;
        };
        let (_, ul) = range(uncle);
        let mut new = block;
        new.extend_from_slice(&lines[ul..first]);
        lines.splice(ul..last, new);
        return ul;
    }
    if let Some(after) = after.filter(|&i| starts[i].1 == width) {
        let (nf, nl) = range(after);
        let mut new = lines[nf..nl].to_vec();
        new.extend_from_slice(&lines[last..nf]);
        new.extend(block);
        lines.splice(first..nl, new);
        return first + (nl - last);
    }
    // A last child goes before the first child of its parent's next sibling.
    let Some(after) = after.filter(|&i| parent.is_some_and(|p| starts[i].1 == starts[p].1)) else {
        return at;
    };
    let mut head_end = starts
        .get(after + 1)
        .map_or(lines.len(), |(index, _)| *index);
    while head_end > starts[after].0 + 1 && lines[head_end - 1].is_empty() {
        head_end -= 1;
    }
    let mut new = lines[last..head_end].to_vec();
    new.extend(block);
    lines.splice(first..head_end, new);
    first + (head_end - last)
}

/// The smallest run of whole lines that turns `old` into `new`: the first line it replaces,
/// counted from 0, the byte range it replaces in `old` and the text it writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) line: usize,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) text: String,
}

pub(crate) fn change(old: &str, new: &str) -> Change {
    let a: Vec<&str> = old.split_inclusive('\n').collect();
    let b: Vec<&str> = new.split_inclusive('\n').collect();
    let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let start: usize = a[..prefix].iter().map(|line| line.len()).sum();
    let end = old.len()
        - a[a.len() - suffix..]
            .iter()
            .map(|line| line.len())
            .sum::<usize>();
    Change {
        line: prefix,
        start,
        end,
        text: b[prefix..b.len() - suffix].concat(),
    }
}

/// Whether `text` holds `written` from the start of `line`, counted from 0.
pub(crate) fn holds(text: &str, line: usize, written: &str) -> bool {
    let start: usize = text.split_inclusive('\n').take(line).map(str::len).sum();
    text.split_inclusive('\n').count() >= line && text[start..].starts_with(written)
}

/// `line`, a block's first line counted from 0, after `change`: a change that ends above the
/// line moves it by the lines it adds or removes, and any other change leaves it.
pub(crate) fn follow(line: u32, change: &TextDocumentContentChangeEvent) -> u32 {
    let Some(range) = change.range else {
        return line;
    };
    let above = range.end.line < line
        || (range.end.line == line && range.end.character == 0 && range.start.line < line);
    if !above {
        return line;
    }
    let added = u32::try_from(change.text.matches('\n').count()).unwrap_or(u32::MAX);
    let removed = range.end.line - range.start.line;
    (line + added).saturating_sub(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lsp_types::{Position, Range};

    const TEXT: &str = "- first\n\t- child\n- second\n  continued\n- third";

    #[test]
    fn the_own_lines_of_a_block() {
        let second = own_lines(TEXT, 3).unwrap();
        assert_eq!(second.text, "second\ncontinued");
        assert_eq!(&TEXT[second.start..second.end], "- second\n  continued\n");
        let first = own_lines(TEXT, 1).unwrap();
        assert_eq!(
            first.text, "first",
            "children are not the block's own lines"
        );
        assert_eq!(own_lines(TEXT, 2).unwrap().text, "child");
        assert_eq!(
            own_lines(TEXT, 4),
            None,
            "a continuation line starts no block"
        );
        assert_eq!(own_lines(TEXT, 9), None);
        assert_eq!(own_lines(TEXT, 0), None);
    }

    #[test]
    fn a_fenced_line_that_looks_like_a_bullet_stays_in_the_block() {
        let text = "- code\n  ```\n  - not a block\n  ```\n- next\n";
        assert_eq!(
            own_lines(text, 1).unwrap().text,
            "code\n```\n- not a block\n```"
        );
    }

    #[test]
    fn replaces_with_the_bullet_and_indentation() {
        let child = own_lines(TEXT, 2).unwrap();
        assert_eq!(child.replacement(TEXT, "kid\nmore"), "\t- kid\n\t  more\n");
        let last = own_lines(TEXT, 5).unwrap();
        assert_eq!(
            last.replacement(TEXT, "end"),
            "- end",
            "no newline the text did not have"
        );
        let second = own_lines(TEXT, 3).unwrap();
        let mut edited = TEXT.to_owned();
        edited.replace_range(
            second.start..second.end,
            &second.replacement(TEXT, "second, edited"),
        );
        assert_eq!(edited, "- first\n\t- child\n- second, edited\n- third");
        assert_eq!(own_lines(&edited, 3).unwrap().text, "second, edited");
    }

    #[test]
    fn sets_a_block_s_fold_after_its_properties() {
        assert_eq!(with_collapsed("first", true), "first\ncollapsed:: true");
        assert_eq!(
            with_collapsed("first\nid:: 1234\nmore text", true),
            "first\nid:: 1234\ncollapsed:: true\nmore text"
        );
        assert_eq!(
            with_collapsed("first\ncollapsed:: false", true),
            "first\ncollapsed:: true"
        );
        assert_eq!(
            with_collapsed("first\ncollapsed:: true\nid:: 1234", false),
            "first\nid:: 1234"
        );
        assert_eq!(with_collapsed("first", false), "first");
        assert_eq!(
            with_collapsed("first\nnote: collapsed:: true", false),
            "first\nnote: collapsed:: true",
            "only a property line is the block's fold"
        );
        let text = "- first\n\t- child\n";
        let block = own_lines(text, 1).unwrap();
        let mut edited = text.to_owned();
        edited.replace_range(
            block.start..block.end,
            &block.replacement(text, &with_collapsed(&block.text, true)),
        );
        assert_eq!(edited, "- first\n  collapsed:: true\n\t- child\n");
    }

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

    #[test]
    fn follows_a_line_through_changes_above_it() {
        assert_eq!(follow(5, &change((1, 0), (1, 0), "a\nb\n")), 7);
        assert_eq!(follow(5, &change((1, 0), (3, 0), "")), 3);
        assert_eq!(
            follow(5, &change((5, 2), (5, 4), "x")),
            5,
            "a change on the line"
        );
        assert_eq!(
            follow(5, &change((6, 0), (6, 0), "x\n")),
            5,
            "a change below"
        );
        assert_eq!(
            follow(5, &change((4, 0), (5, 0), "")),
            4,
            "a removed line above"
        );
    }

    fn planned(text: &str, line: usize, content: &str, action: Action) -> (String, usize) {
        plan(text, line, content, &action).unwrap()
    }

    #[test]
    fn enter_splits_the_block_at_the_cursor() {
        let split = |rest: &str| Action::Split {
            rest: rest.to_owned(),
        };
        assert_eq!(
            planned(TEXT, 5, "third", split("")),
            (
                "- first\n\t- child\n- second\n  continued\n- third\n-".to_owned(),
                6
            ),
            "Enter at the end of the last block"
        );
        assert_eq!(
            planned(TEXT, 3, "sec", split("ond\ncontinued")),
            (
                "- first\n\t- child\n- sec\n- ond\n  continued\n- third".to_owned(),
                4
            ),
        );
        assert_eq!(
            planned(TEXT, 1, "first", split("")),
            (
                "- first\n\t-\n\t- child\n- second\n  continued\n- third".to_owned(),
                2
            ),
            "a block with children gets a first child"
        );
        let collapsed = "- a\n  collapsed:: true\n\t- b\n- c\n";
        assert_eq!(
            planned(collapsed, 1, "a\ncollapsed:: true", split("")),
            ("- a\n  collapsed:: true\n\t- b\n-\n- c\n".to_owned(), 4),
            "a collapsed block gets a sibling after its children"
        );
        assert_eq!(
            planned("- a\n  id:: 1234\n", 1, "", split("a\nid:: 1234")),
            ("-\n- a\n  id:: 1234\n".to_owned(), 1),
            "Enter at the start puts an empty block above"
        );
        assert_eq!(
            planned("- a\n\t- b\n\n- c\n", 1, "a", split(" x")).0,
            "- a\n\t- x\n\t- b\n\n- c\n",
            "the text after the cursor loses its leading space"
        );
        assert_eq!(
            planned(
                "- a\n  collapsed:: true\n\t- b\n\n- c\n",
                1,
                "a\ncollapsed:: true",
                split("x")
            )
            .0,
            "- a\n  collapsed:: true\n\t- b\n- x\n\n- c\n",
            "the new block goes before blank lines"
        );
    }

    #[test]
    fn enter_keeps_the_block_s_hidden_properties_and_blank_lines() {
        let split = |rest: &str| Action::Split {
            rest: rest.to_owned(),
        };
        assert_eq!(
            planned("- a\n  id:: 1234\n", 1, "a", split("\nid:: 1234")),
            ("- a\n  id:: 1234\n-\n".to_owned(), 3),
            "the id stays with the block that other pages reference"
        );
        assert_eq!(
            planned(
                "- ab\n  collapsed:: true\n- c\n",
                1,
                "a",
                split("b\ncollapsed:: true")
            ),
            ("- a\n  collapsed:: true\n- b\n- c\n".to_owned(), 3),
        );
        assert_eq!(
            planned("- a\n\n- c\n", 1, "a", split("\n")),
            ("- a\n-\n\n- c\n".to_owned(), 2),
            "a blank line after the block stays"
        );
        assert_eq!(
            planned("- a\n\n- c\n", 1, "a!\n", Action::Text).0,
            "- a!\n\n- c\n",
            "a text edit keeps the blank line the editor shows"
        );
        // The block's own lines and the outline agree on where `~~~` and ``` fences end.
        let text = "- a\n  ~~~\n  ```\n- b\n";
        let own = own_lines(text, 1).unwrap();
        assert_eq!(
            planned(text, 1, &own.text, split("")),
            ("- a\n  ~~~\n  ```\n-\n- b\n".to_owned(), 4),
        );
    }

    #[test]
    fn tab_indents_the_block_with_its_children() {
        assert_eq!(
            planned(TEXT, 3, "second\ncontinued", Action::Indent),
            (
                "- first\n\t- child\n\t- second\n\t  continued\n- third".to_owned(),
                3
            ),
        );
        assert_eq!(
            planned(TEXT, 1, "first", Action::Indent),
            (TEXT.to_owned(), 1),
            "the first block has nothing to indent under"
        );
        assert_eq!(
            planned("- a\n- b\n  - c\n", 2, "b!", Action::Indent).0,
            "- a\n\t- b!\n\t  - c\n",
            "a tab, as the Neovim key writes, with the new text"
        );
        assert_eq!(
            planned(
                "- a\n  collapsed:: true\n\t- x\n- b\n",
                4,
                "b",
                Action::Indent
            ),
            ("- a\n\t- x\n\t- b\n".to_owned(), 3),
            "the block above expands"
        );
        assert_eq!(
            planned(
                "- a\n- b\n  ```\n  - not a block\n  ```\n",
                2,
                "b\n```\n- not a block\n```",
                Action::Indent
            )
            .0,
            "- a\n\t- b\n\t  ```\n\t  - not a block\n\t  ```\n",
        );
    }

    #[test]
    fn shift_tab_outdents_the_block() {
        let text = "- a\n\t- b\n\t\t- b1\n\t- c\n";
        assert_eq!(
            planned(text, 2, "b", Action::Outdent { logical: false }),
            ("- a\n- b\n\t- b1\n\t- c\n".to_owned(), 2),
            "the blocks after it become its children"
        );
        assert_eq!(
            planned(text, 2, "b", Action::Outdent { logical: true }),
            ("- a\n\t- c\n- b\n\t- b1\n".to_owned(), 3),
            "logical outdenting moves it after its parent's children"
        );
        assert_eq!(
            planned(text, 1, "a", Action::Outdent { logical: false }),
            (text.to_owned(), 1),
            "a top-level block stays"
        );
    }

    #[test]
    fn mod_shift_up_and_down_move_the_block_with_its_children() {
        let up = Action::Move { up: true };
        let down = Action::Move { up: false };
        let text = "- a\n- b\n\t- b1\n- c\n";
        assert_eq!(
            planned(text, 2, "b", up.clone()),
            ("- b\n\t- b1\n- a\n- c\n".to_owned(), 1)
        );
        assert_eq!(
            planned(text, 2, "b", down.clone()),
            ("- a\n- c\n- b\n\t- b1\n".to_owned(), 3)
        );
        assert_eq!(
            planned(text, 2, "b!", up.clone()).0,
            "- b!\n\t- b1\n- a\n- c\n",
            "with the new text"
        );
        let nested = "- a\n\t- a1\n- b\n\t- b1\n";
        assert_eq!(
            planned(nested, 4, "b1", up.clone()),
            ("- a\n\t- a1\n\t- b1\n- b\n".to_owned(), 3),
            "a first child goes to the end of the previous parent's children"
        );
        assert_eq!(
            planned(nested, 2, "a1", down.clone()),
            ("- a\n- b\n\t- a1\n\t- b1\n".to_owned(), 3),
            "a last child goes to the start of the next parent's children"
        );
        assert_eq!(
            planned(nested, 1, "a", up.clone()),
            (nested.to_owned(), 1),
            "the first block stays"
        );
        assert_eq!(
            planned(nested, 3, "b", down.clone()),
            (nested.to_owned(), 3),
            "the last block stays"
        );
        assert_eq!(
            planned(nested, 2, "a1", up.clone()),
            (nested.to_owned(), 2),
            "no block before the parent"
        );
        assert_eq!(
            planned("- a\n\n- b\n", 3, "b", up.clone()).0,
            "- b\n\n- a\n",
            "the blank lines between them stay between them"
        );
        assert_eq!(
            planned(
                "- a\n- b\n  ```\n  - not a block\n  ```\n",
                2,
                "b\n```\n- not a block\n```",
                up
            )
            .0,
            "- b\n  ```\n  - not a block\n  ```\n- a\n",
        );
    }

    #[test]
    fn the_change_is_the_lines_that_differ() {
        let new = "- first\n\t- child\n- second, edited\n- third";
        let change = super::change(TEXT, new);
        assert_eq!(change.line, 2);
        assert_eq!(&TEXT[change.start..change.end], "- second\n  continued\n");
        assert_eq!(change.text, "- second, edited\n");
        assert!(holds(new, 2, &change.text));
        assert!(!holds(TEXT, 2, &change.text));
        let same = super::change(TEXT, TEXT);
        assert_eq!(
            (same.start, same.end, same.text.as_str()),
            (TEXT.len(), TEXT.len(), "")
        );
    }
}
