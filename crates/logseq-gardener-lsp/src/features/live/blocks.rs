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
    let mut fenced = body.trim_start().starts_with("```");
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
        if content.trim_start().starts_with("```") {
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
    pub(crate) fn replacement(&self, source: &str, content: &str) -> String {
        let mut out = String::new();
        for (number, line) in content.lines().enumerate() {
            if number == 0 {
                out.push_str(&self.indent);
                out.push_str(if line.is_empty() { "-" } else { "- " });
            } else {
                out.push('\n');
                if !line.is_empty() {
                    out.push_str(&self.indent);
                    out.push_str("  ");
                }
            }
            out.push_str(line);
        }
        if content.is_empty() {
            out.push_str(&self.indent);
            out.push('-');
        }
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
}
