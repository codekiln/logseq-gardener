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
    pub(crate) indent: String,
    /// The block's text without its bullet and indentation, one line per line.
    pub(crate) text: String,
}

/// The text the live view reads for a page whose buffer is `text`: one empty block, `-`, with
/// the buffer's trailing newline, when `text` holds only whitespace, as Logseq 0.10.15 draws a
/// page with no blocks as one block to click into; otherwise `text` itself. An edit planned on
/// this text is sent as its difference from the buffer's real text.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L167-L184
pub(crate) fn shown_text(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.trim().is_empty() {
        return std::borrow::Cow::Borrowed(text);
    }
    if text.ends_with('\n') {
        std::borrow::Cow::Borrowed("-\n")
    } else {
        std::borrow::Cow::Borrowed("-")
    }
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
pub(crate) fn property(line: &str) -> bool {
    line.split_once("::").is_some_and(|(key, value)| {
        !key.is_empty()
            && !key.contains(char::is_whitespace)
            && !key.contains(':')
            && (value.is_empty() || value.starts_with(' '))
    })
}

/// A block's own text, as [`own_lines`] gives it, with the property `key` set as Logseq's
/// `set-block-property!` writes it in a Markdown page: the key's line replaced, or added after
/// the block's last property line, when `value` is `Some`, and no line for the key otherwise.
/// As Logseq's `insert-property` does, the properties start at the block's first line when
/// that line is a property, and a new line goes before a block whose first line opens a code
/// fence, which has no title.
pub(crate) fn with_property(text: &str, key: &str, value: Option<&str>) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let first = if property(&lines[0]) {
        0
    } else if fence(&lines[0]) {
        if let Some(value) = value {
            lines.insert(0, format!("{key}:: {value}"));
        }
        return lines.join("\n");
    } else {
        1
    };
    let properties = first
        + lines[first..]
            .iter()
            .take_while(|line| property(line))
            .count();
    let found = (first..properties).find(|&at| {
        lines[at]
            .split_once("::")
            .is_some_and(|(name, _)| name.eq_ignore_ascii_case(key))
    });
    match (found, value) {
        (Some(at), Some(value)) => lines[at] = format!("{key}:: {value}"),
        (None, Some(value)) => lines.insert(properties, format!("{key}:: {value}")),
        (Some(at), None) => {
            lines.remove(at);
        }
        (None, None) => {}
    }
    lines.join("\n")
}

/// A block's own text, as [`own_lines`] gives it, with its fold set as Logseq writes it:
/// `collapsed:: true` after the block's last property line when `collapsed`, and no
/// `collapsed::` line otherwise.
pub(crate) fn with_collapsed(text: &str, collapsed: bool) -> String {
    with_property(text, "collapsed", collapsed.then_some("true"))
}

/// The page `text` with the block whose bullet is on `line`, counted from 1, made the
/// template `name`, as Logseq 0.10.15's Make a Template writes it: `template:: name`, and
/// `template-including-parent:: false` when `including_parent` is `false`. Logseq writes the
/// second property only when its switch is off, so a `true` leaves the block's line as it is.
/// `None` when the line starts no block.
pub(crate) fn with_template(
    text: &str,
    line: usize,
    name: &str,
    including_parent: bool,
) -> Option<String> {
    let block = own_lines(text, line)?;
    let mut content = with_property(&block.text, "template", Some(name));
    if !including_parent {
        content = with_property(&content, "template-including-parent", Some("false"));
    }
    Some(plan(text, line, &content, &Action::Text)?.0)
}

/// The page `text` with the fold of each block whose bullet is on one of `starts`, counted
/// from 1, set as [`with_collapsed`] sets it, as Logseq's `set-blocks-collapsed!` folds
/// several blocks at once. The blocks change from the last up, so the lines of the blocks
/// still to change stay where `starts` names them. A block without children stays open, as
/// Logseq's `collapse-block!` folds only a block that `collapsable?` accepts. `None` when a
/// line starts no block.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3395-L3504
pub(crate) fn fold_all(text: &str, starts: &[usize], collapsed: bool) -> Option<String> {
    let mut starts = starts.to_vec();
    starts.sort_unstable();
    starts.dedup();
    let mut new = text.to_owned();
    for &line in starts.iter().rev() {
        let block = own_lines(&new, line)?;
        if collapsed {
            let (_, own_end, end) = subtree(&split_lines(&new).0, line)?;
            if own_end == end {
                continue;
            }
        }
        let content = with_collapsed(&block.text, collapsed);
        new = plan(&new, line, &content, &Action::Text)?.0;
    }
    Some(new)
}

/// A block's own text, as [`own_lines`] gives it, with its `background-color::` set as
/// Logseq's `set-block-property!` writes it: the value replaced in place, or a new line after
/// the block's last property line, and no such line when `color` is `None`.
pub(crate) fn with_background_color(text: &str, color: Option<&str>) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let properties = 1 + lines[1..].iter().take_while(|line| property(line)).count();
    let found = (1..properties).find(|&at| {
        lines[at]
            .split_once("::")
            .is_some_and(|(key, _)| key.eq_ignore_ascii_case("background-color"))
    });
    match (found, color) {
        (Some(at), Some(color)) => {
            let key = lines[at]
                .split_once("::")
                .map_or("", |(key, _)| key)
                .to_owned();
            lines[at] = format!("{key}:: {color}");
        }
        (None, Some(color)) => lines.insert(properties, format!("background-color:: {color}")),
        (Some(at), None) => {
            lines.remove(at);
        }
        (None, None) => {}
    }
    lines.join("\n")
}

/// The page `text` with the background color of each block whose bullet is on one of
/// `starts`, counted from 1, set as [`with_background_color`] sets it, as Logseq's
/// `batch-add-block-property!` colors the selected blocks. `None` when a line starts no block.
pub(crate) fn color_all(text: &str, starts: &[usize], color: Option<&str>) -> Option<String> {
    let mut starts = starts.to_vec();
    starts.sort_unstable();
    starts.dedup();
    let mut new = text.to_owned();
    for &line in starts.iter().rev() {
        let block = own_lines(&new, line)?;
        let content = with_background_color(&block.text, color);
        new = plan(&new, line, &content, &Action::Text)?.0;
    }
    Some(new)
}

/// Whether a block's own text names the `card` page, as Logseq's `card-block?` reads the
/// block's references: by `#card`, `#[[card]]`, `[[card]]` or a `tags::` value, in any letter
/// case.
pub(crate) fn names_card(text: &str) -> bool {
    let lower = text.to_lowercase();
    if lower.contains("[[card]]") {
        return true;
    }
    let tag = lower.match_indices("#card").any(|(at, _)| {
        let before = lower[..at].chars().next_back();
        let after = lower[at + "#card".len()..].chars().next();
        before.is_none_or(char::is_whitespace)
            && after.is_none_or(|next| next.is_whitespace() || ",.;:!?)".contains(next))
    });
    tag || lower.lines().any(|line| {
        line.trim_start()
            .strip_prefix("tags::")
            .is_some_and(|value| value.split(',').any(|name| name.trim() == "card"))
    })
}

/// The page `text` with ` #card` at the end of the first line of each block whose bullet is
/// on one of `starts`, counted from 1, unless the block names the `card` page already, as
/// Logseq's `batch-make-cards!` makes cards of the selected blocks. A block whose first line
/// is empty becomes `- #card`. `None` when a line starts no block.
pub(crate) fn card_all(text: &str, starts: &[usize]) -> Option<String> {
    let mut starts = starts.to_vec();
    starts.sort_unstable();
    starts.dedup();
    let mut new = text.to_owned();
    for &line in starts.iter().rev() {
        let block = own_lines(&new, line)?;
        if names_card(&block.text) {
            continue;
        }
        let (first, rest) = block
            .text
            .split_once('\n')
            .map_or((block.text.as_str(), None), |(first, rest)| {
                (first, Some(rest))
            });
        let first = first.trim_end();
        let mut content = if first.is_empty() {
            "#card".to_owned()
        } else {
            format!("{first} #card")
        };
        if let Some(rest) = rest {
            content.push('\n');
            content.push_str(rest);
        }
        new = plan(&new, line, &content, &Action::Text)?.0;
    }
    Some(new)
}

/// A block that holds `content`, with `indent` before its bullet and each continuation line
/// indented two spaces past the bullet, as Logseq writes it, without a final newline.
pub(crate) fn write_block(indent: &str, content: &str) -> String {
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
    /// text after it. With `child`, the new block is always the block's first child, as
    /// Logseq 0.10.15 adds it on the block the person zoomed into.
    Split { rest: String, child: bool },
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
pub(crate) fn split_lines(text: &str) -> (Vec<String>, bool) {
    let trailing = text.ends_with('\n');
    let body = text.strip_suffix('\n').unwrap_or(text);
    if text.is_empty() {
        return (Vec::new(), false);
    }
    (body.split('\n').map(str::to_owned).collect(), trailing)
}

/// The first line of each block, counted from 0, and the width of its indentation. A `- `
/// line inside a code fence starts no block. As `outline` in `lua/lsg/outline.lua`.
pub(crate) fn outline(lines: &[String]) -> Vec<(usize, usize)> {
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
/// browser's editor opens on next. `None` when that line starts no block. Tab and Shift+Tab
/// run [`indent_outdent`], as Neovim's Tab does through `lsg.indentBlocks`.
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
        Action::Split { rest, child } => {
            // The block keeps its `id::` and `collapsed::`, which Logseq's editor doesn't show,
            // and the blank lines after it stay after the new block.
            let whole = rest.trim_start();
            let at_start = !child && content.trim().is_empty() && !whole.trim().is_empty();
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
                let first_child = starts.get(k + 1).filter(|(_, w)| *w > width);
                let collapsed = own.text.lines().any(collapsed_line);
                // On the zoomed block, the new block is the first child even when the block
                // has none or is collapsed; a first child of its own is indented by a tab, as
                // Logseq indents.
                let child_indent = match first_child {
                    Some((first, _)) if *child || !collapsed => {
                        Some(leading(&lines[*first]).to_owned())
                    }
                    None if *child => Some(format!("{}\t", own.indent)),
                    _ => None,
                };
                match child_indent {
                    Some(child_indent) => {
                        // The new block becomes the first child.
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
            move_blocks(&mut lines, at, at, *up)
        }
        Action::Indent | Action::Outdent { .. } => {
            lines.splice(at..at + own_count, block_lines(&own.indent, content));
            let logical = *action == (Action::Outdent { logical: true });
            // Logseq indents with tabs.
            let shifted =
                indent_outdent(&mut lines, at, at, *action == Action::Indent, "\t", logical)?;
            shifted.line
        }
    };
    let mut out = lines.join("\n");
    if trailing {
        out.push('\n');
    }
    Some((out, focus + 1))
}

/// The page `text` after `action` moves the run of selected blocks from the bullet on `first`
/// to the one on `last`, counted from 1, and the run's new first line, counted from 1.
/// The blocks that move are the first and each following block at its level under the same
/// parent, up to `last`, with their children, as Logseq 0.10.15's `on-tab` and `move-up-down`
/// move the selected blocks. Only [`Action::Indent`], [`Action::Outdent`] and [`Action::Move`]
/// apply; `None` for another action or when `first` starts no block.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1731-L1773
pub(crate) fn shift_run(
    text: &str,
    first: usize,
    last: usize,
    action: &Action,
) -> Option<(String, usize)> {
    let (mut lines, trailing) = split_lines(text);
    let at = first.checked_sub(1)?;
    let bottom = last.checked_sub(1)?.max(at);
    if !outline(&lines).iter().any(|(index, _)| *index == at) {
        return None;
    }
    let line = match action {
        Action::Move { up } => move_blocks(&mut lines, at, bottom, *up),
        Action::Indent | Action::Outdent { .. } => {
            let logical = *action == (Action::Outdent { logical: true });
            indent_outdent(
                &mut lines,
                at,
                bottom,
                *action == Action::Indent,
                "\t",
                logical,
            )?
            .line
        }
        Action::Text | Action::Split { .. } => return None,
    };
    Some((rejoin(&lines, trailing), line + 1))
}

/// The blocks whose bullets are on `starts`, counted from 1, with their children, as a
/// Markdown outline to copy, as Logseq 0.10.15's `copy-selection-blocks` copies the selected
/// blocks: in page order, each line without the indentation of the shallowest named bullet,
/// without `id::` lines as `copy-to-clipboard-without-id-property!` removes them, and without
/// the blank lines at the end or a final newline. A line inside a code fence keeps its text.
/// `None` when a line starts no block.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L979-L1014
pub(crate) fn outline_text(text: &str, starts: &[usize]) -> Option<String> {
    let (lines, _) = split_lines(text);
    let mut taken = vec![false; lines.len()];
    let mut indent: Option<&str> = None;
    for &line in starts {
        let (at, _, end) = subtree(&lines, line)?;
        taken[at..end].fill(true);
        let own = leading(&lines[at]);
        if indent.is_none_or(|shallowest| own.len() < shallowest.len()) {
            indent = Some(own);
        }
    }
    let indent = indent?;
    let fenced = fenced_lines(&lines);
    let kept: Vec<&str> = lines
        .iter()
        .zip(taken)
        .zip(fenced)
        .filter(|((line, taken), fenced)| {
            *taken
                && (*fenced
                    || !line
                        .trim()
                        .split_once("::")
                        .is_some_and(|(key, _)| key == "id"))
        })
        .map(|((line, _), fenced)| {
            line.strip_prefix(indent)
                .unwrap_or(if fenced { line } else { line.trim_start() })
        })
        .collect();
    let end = kept.iter().rposition(|line| !line.trim().is_empty())?;
    Some(kept[..=end].join("\n"))
}

/// Where [`indent_outdent`] left the blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Shifted {
    /// The line, counted from 0, that the range's first line moved to.
    pub(crate) line: usize,
    /// How many lines the first block moved by: -1 when a `collapsed:: true` line above it
    /// went, more than 0 when logical outdenting moved it after its parent's other children.
    pub(crate) moved: isize,
}

/// For each line, counted from 0, whether it sits inside a code fence. The line that opens a
/// fence is outside it and the line that closes it is inside, as `outline` in
/// `lua/lsg/outline.lua` counts them.
fn fenced_lines(lines: &[String]) -> Vec<bool> {
    let mut fenced = false;
    lines
        .iter()
        .map(|line| {
            let inside = fenced;
            let body = line.trim_start();
            if fence(body.strip_prefix("- ").unwrap_or(body)) {
                fenced = !fenced;
            }
            inside
        })
        .collect()
}

/// Move the block that holds line `top`, counted from 0, with its children one level in, with
/// `indent`, or out, as Logseq 0.10.15's `indent-outdent-blocks` does. Each following block at
/// the same level, under the same parent, whose first line is at or above `bottom` moves too,
/// as Logseq moves several selected blocks. Each moved line gains or loses one `unit`.
///
/// Indenting moves the blocks under the block above at their level, as its last children, and
/// opens that block by removing its `collapsed:: true` line; with no block above at their level
/// nothing moves. Outdenting moves the blocks out of their parent: they keep their place and
/// the blocks after them under the same parent become their children, or with `logical` they
/// move after the parent's other children. A top-level block stays.
///
/// `None` when `top` is in no block or inside a code fence. Both the live view's Tab and the
/// `lsg.indentBlocks` command that Neovim's Tab runs call this, so the editors move blocks
/// alike.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L802-L853
pub(crate) fn indent_outdent(
    lines: &mut Vec<String>,
    top: usize,
    bottom: usize,
    indent: bool,
    unit: &str,
    logical: bool,
) -> Option<Shifted> {
    if *fenced_lines(lines).get(top)? {
        return None;
    }
    let starts = outline(lines);
    let k = starts.iter().rposition(|(index, _)| *index <= top)?;
    let (first, width) = starts[k];
    // The line after the children of block `k`.
    let subtree_end = |k: usize| {
        starts[k + 1..]
            .iter()
            .find(|(_, w)| *w <= starts[k].1)
            .map_or(lines.len(), |(index, _)| *index)
    };
    // The last block that moves.
    let mut kk = k;
    for (i, (index, w)) in starts.iter().enumerate().skip(k + 1) {
        if *w < width || *index > bottom {
            break;
        }
        if *w == width {
            kk = i;
        }
    }
    let last = subtree_end(kk);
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
    let stays = Shifted {
        line: top,
        moved: 0,
    };
    if indent {
        let Some(sibling) = sibling else {
            return Some(stays);
        };
        let moved: Vec<String> = lines[first..last]
            .iter()
            .map(|line| {
                if line.is_empty() {
                    line.clone()
                } else {
                    format!("{unit}{line}")
                }
            })
            .collect();
        let collapsed = (starts[sibling].0 + 1..starts[sibling + 1].0)
            .find(|index| collapsed_line(&lines[*index]));
        return Some(match collapsed {
            Some(collapsed) => {
                let mut new = lines[collapsed + 1..first].to_vec();
                new.extend(moved);
                lines.splice(collapsed..last, new);
                Shifted {
                    line: top - 1,
                    moved: -1,
                }
            }
            None => {
                lines.splice(first..last, moved);
                stays
            }
        });
    }
    let Some(parent) = parent else {
        return Some(stays);
    };
    let moved: Vec<String> = lines[first..last]
        .iter()
        .map(|line| match line.strip_prefix(unit) {
            Some(rest) => rest.to_owned(),
            None => line.strip_prefix('\t').unwrap_or(line).to_owned(),
        })
        .collect();
    if !logical {
        lines.splice(first..last, moved);
        return Some(stays);
    }
    let parent_last = subtree_end(parent);
    let mut new = lines[last..parent_last].to_vec();
    new.extend(moved);
    lines.splice(first..parent_last, new);
    let down = parent_last - last;
    Some(Shifted {
        line: top + down,
        moved: isize::try_from(down).unwrap_or(isize::MAX),
    })
}

/// Move the block whose bullet is on line `at`, counted from 0, with its children above the
/// block before it or below the block after it, as Logseq 0.10.15's `move-blocks-up-down`
/// does and as `move_block` in `lua/lsg/outline.lua` does for Neovim's `Alt+k` and `Alt+j`.
/// Each following block at the same level, under the same parent, whose bullet is at or above
/// `bottom` moves with it, as Logseq moves the selected blocks, so the run moves as one block.
/// The blocks keep their indentation: a first child moving up goes to the end of its parent's
/// previous sibling's children, and a last child moving down goes to the start of its parent's
/// next sibling's children. Returns the run's new first line; a run with nowhere to go stays.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L799
fn move_blocks(lines: &mut Vec<String>, at: usize, bottom: usize, up: bool) -> usize {
    let starts = outline(lines);
    let Some(k) = starts.iter().position(|(index, _)| *index == at) else {
        return at;
    };
    let width = starts[k].1;
    // The last block of the run.
    let mut kk = k;
    for (i, (index, w)) in starts.iter().enumerate().skip(k + 1) {
        if *w < width || *index > bottom {
            break;
        }
        if *w == width {
            kk = i;
        }
    }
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
    let (first, last) = (starts[k].0, range(kk).1);
    // The block before the run at the same level, its parent, and the first block after the
    // run at the same or a smaller indent.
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
    let after = (kk + 1..starts.len()).find(|&i| starts[i].1 <= width);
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

/// Whether `text` holds `written` from the start of `line`, counted from 0, and with `end`,
/// nothing after it.
/// An edit that empties the page is held by a buffer with one empty line, which Neovim keeps.
pub(crate) fn holds(text: &str, line: usize, written: &str, end: bool) -> bool {
    let start: usize = text.split_inclusive('\n').take(line).map(str::len).sum();
    let rest = &text[start..];
    text.split_inclusive('\n').count() >= line
        && if end {
            rest == written || (written.is_empty() && start == 0 && rest == "\n")
        } else {
            rest.starts_with(written)
        }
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

/// `change` moved to start on the next line, when it writes text that starts with a newline at
/// the end of a line, as `at_line_end` says. Neovim reports lines added
/// after a buffer's last line that way, and [`follow`] would otherwise count the added lines as
/// above a block that starts on them. Any other change stays as it is.
pub(crate) fn line_start_form(
    change: &TextDocumentContentChangeEvent,
    at_line_end: bool,
) -> TextDocumentContentChangeEvent {
    match (change.range, change.text.strip_prefix('\n')) {
        (Some(range), Some(rest)) if at_line_end => {
            let next = lsp_types::Position::new(range.start.line + 1, 0);
            // Replaced text starts with the same newline, so the change starts after it. An
            // insert moves the newline from the front of its text to the end.
            let (end, text) = if range.start == range.end {
                (next, format!("{rest}\n"))
            } else {
                (range.end, rest.to_owned())
            };
            TextDocumentContentChangeEvent {
                range: Some(lsp_types::Range::new(next, end)),
                range_length: None,
                text,
            }
        }
        _ => change.clone(),
    }
}

/// Backspace at the start of a block, or Delete at the end of one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Join {
    Backspace,
    Delete,
}

/// The page after a join: its text, the line of the block the browser's editor opens on next,
/// counted from 1, or `None` when the key removed the page's first block, and the place of the
/// join in that block's text in UTF-16 code units, as the browser counts, or `None` when the
/// key changed only the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Joined {
    pub(crate) text: String,
    pub(crate) line: Option<usize>,
    pub(crate) caret: Option<usize>,
}

/// The key of a property line, such as `id` for `id:: 1234`.
fn property_key(line: &str) -> &str {
    line.split_once("::").map_or(line, |(key, _)| key).trim()
}

/// The page `text` after the block whose bullet is on `line`, counted from 1, takes `content`
/// as its own text and then `key` joins two blocks, as Logseq 0.10.15's `delete-block!` and
/// `delete-concat` do in `editor.cljs`. Backspace joins the block to the previous block the
/// page shows, and Delete joins the block's first child, when it is expanded, or the block
/// after it at its level. A join Logseq refuses changes only the text. `None` when that line
/// starts no block.
pub(crate) fn join(text: &str, line: usize, content: &str, key: Join) -> Option<Joined> {
    let (edited, _) = plan(text, line, content, &Action::Text)?;
    let (mut lines, trailing) = split_lines(&edited);
    let finish = |lines: Vec<String>| {
        let mut out = lines.join("\n");
        if trailing {
            out.push('\n');
        }
        out
    };
    let at = line - 1;
    let starts = outline(&lines);
    let k = starts.iter().position(|(index, _)| *index == at)?;
    let width = starts[k].1;
    // Where each block's own lines end, whether it has children and whether it is collapsed.
    let own_end: Vec<usize> = (0..starts.len())
        .map(|j| starts.get(j + 1).map_or(lines.len(), |(index, _)| *index))
        .collect();
    let children: Vec<bool> = (0..starts.len())
        .map(|j| starts.get(j + 1).is_some_and(|(_, w)| *w > starts[j].1))
        .collect();
    let collapsed: Vec<bool> = (0..starts.len())
        .map(|j| (starts[j].0 + 1..own_end[j]).any(|i| collapsed_line(&lines[i])))
        .collect();
    let unchanged = Joined {
        text: edited.clone(),
        line: Some(line),
        caret: None,
    };
    let (upper, lower) = match key {
        Join::Backspace => {
            // Logseq joins a block with children only into the block above it at its level,
            // and only when that block has no children, so the two sets of children never mix.
            if children[k] && !(k > 0 && starts[k - 1].1 == width) {
                return Some(unchanged);
            }
            // The nearest block above that no collapsed block hides.
            let mut shown = None;
            let mut parents: Vec<(usize, bool)> = Vec::new();
            for j in 0..k {
                while parents.last().is_some_and(|(w, _)| *w >= starts[j].1) {
                    parents.pop();
                }
                let hidden = parents.last().is_some_and(|(_, hides)| *hides);
                if !hidden {
                    shown = Some(j);
                }
                parents.push((starts[j].1, hidden || collapsed[j]));
            }
            match shown {
                Some(upper) => (upper, k),
                None => {
                    // Logseq removes the page's first block only when it is blank, has no
                    // children and is not the page's only block.
                    // Logseq's editor doesn't show `id::` and `collapsed::`, so a block that
                    // holds only them is blank.
                    let blank = content
                        .split('\n')
                        .all(|line| line.trim().is_empty() || hidden_property(line));
                    if !blank || children[k] || starts.len() < 2 {
                        return Some(unchanged);
                    }
                    lines.drain(at..own_end[k]);
                    return Some(Joined {
                        text: finish(lines),
                        line: None,
                        caret: None,
                    });
                }
            }
        }
        Join::Delete => {
            let lower = if children[k] && !collapsed[k] {
                // Logseq joins the first child only when it has no children of its own.
                if children[k + 1] {
                    return Some(unchanged);
                }
                k + 1
            } else {
                let next = (k + 1..starts.len()).find(|&j| starts[j].1 <= width);
                match next.filter(|&j| starts[j].1 == width) {
                    Some(j) if !(collapsed[k] && children[j]) => j,
                    _ => return Some(unchanged),
                }
            };
            (k, lower)
        }
    };
    let upper_own = own_lines(&edited, starts[upper].0 + 1)?;
    let lower_own = own_lines(&edited, starts[lower].0 + 1)?;
    // The upper block's text without its blank lines at the end, which stay after it, and
    // without the properties Logseq's editor doesn't show.
    let mut upper_lines: Vec<&str> = upper_own.text.split('\n').collect();
    let mut blank = 0;
    while upper_lines.len() > 1 && upper_lines.last() == Some(&"") {
        upper_lines.pop();
        blank += 1;
    }
    let (mut kept, rest): (Vec<&str>, Vec<&str>) = upper_lines[1..]
        .iter()
        .partition(|line| hidden_property(line));
    let mut joined: Vec<String> = std::iter::once(upper_lines[0])
        .chain(rest)
        .map(str::to_owned)
        .collect();
    // The lower block's text without its blank lines at the end, which stay in the page.
    let mut lower_lines: Vec<&str> = lower_own.text.split('\n').collect();
    while lower_lines.len() > 1 && lower_lines.last() == Some(&"") {
        lower_lines.pop();
    }
    let properties = 1 + lower_lines[1..]
        .iter()
        .take_while(|line| property(line))
        .count();
    let lower_properties = &lower_lines[1..properties];
    // Logseq writes `id::` only for a block something references, and the joined block then
    // takes the referenced block's identity and properties.
    let referenced = lower_properties
        .iter()
        .any(|line| property_key(line) == "id");
    let appended: Vec<&str> = if referenced || key == Join::Backspace {
        std::iter::once(lower_lines[0])
            .chain(lower_lines[properties..].iter().copied())
            .collect()
    } else {
        lower_lines.clone()
    };
    if referenced {
        kept.retain(|line| {
            !lower_properties
                .iter()
                .any(|other| property_key(other) == property_key(line))
        });
        kept.extend(lower_properties);
        // The lower block's properties replace the upper block's of the same name.
        let mut first = true;
        joined.retain(|line| {
            std::mem::take(&mut first)
                || !property(line)
                || !lower_properties
                    .iter()
                    .any(|other| property_key(other) == property_key(line))
        });
    }
    let join_line = joined.len() - 1;
    let before = joined[join_line].clone();
    joined[join_line].push_str(appended[0]);
    joined.extend(appended[1..].iter().map(|line| (*line).to_owned()));
    // The properties go after the first line's property lines, where Logseq writes them.
    let place = 1 + joined[1..].iter().take_while(|line| property(line)).count();
    let join_line = if place <= join_line {
        join_line + kept.len()
    } else {
        join_line
    };
    joined.splice(place..place, kept.iter().map(|line| (*line).to_owned()));
    let caret = joined[..join_line]
        .iter()
        .map(|line| line.encode_utf16().count() + 1)
        .sum::<usize>()
        + before.encode_utf16().count();
    joined.extend(std::iter::repeat_n(String::new(), blank));
    // The lower block's blank lines at the end stay in the page, and its children follow
    // the block above them.
    let lower_start = starts[lower].0;
    let mut lower_end = own_end[lower];
    while lower_end > lower_start + 1 && lines[lower_end - 1].trim().is_empty() {
        lower_end -= 1;
    }
    lines.drain(lower_start..lower_end);
    let upper_start = starts[upper].0;
    let indent = leading(&lines[upper_start]).to_owned();
    lines.splice(
        upper_start..own_end[upper].min(lower_start),
        block_lines(&indent, &joined.join("\n")),
    );
    Some(Joined {
        text: finish(lines),
        line: Some(upper_start + 1),
        caret: Some(caret),
    })
}

/// Where a plugin's new block goes, relative to the block it names, as Logseq 0.10.15's
/// `insertBlock` places it by its `sibling` and `before` options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// `sibling` alone: after the block and its children.
    After,
    /// `sibling` and `before`: right before the block.
    Before,
    /// Neither: the block's last child.
    LastChild,
    /// `before` alone: the block's first child.
    FirstChild,
}

impl Place {
    pub(crate) fn new(sibling: bool, before: bool) -> Self {
        match (sibling, before) {
            (true, false) => Place::After,
            (true, true) => Place::Before,
            (false, false) => Place::LastChild,
            (false, true) => Place::FirstChild,
        }
    }
}

/// The block whose bullet is on `line`, counted from 1: the index of its first line, counted
/// from 0, the line after its own lines, and the line after its children.
fn subtree(lines: &[String], line: usize) -> Option<(usize, usize, usize)> {
    let at = line.checked_sub(1)?;
    let starts = outline(lines);
    let k = starts.iter().position(|(index, _)| *index == at)?;
    let width = starts[k].1;
    let own_end = starts.get(k + 1).map_or(lines.len(), |(index, _)| *index);
    let end = starts[k + 1..]
        .iter()
        .find(|(_, w)| *w <= width)
        .map_or(lines.len(), |(index, _)| *index);
    Some((at, own_end, end))
}

/// Lines joined back into a page, with a final newline when the page had one.
fn rejoin(lines: &[String], trailing: bool) -> String {
    let mut out = lines.join("\n");
    if trailing && !lines.is_empty() {
        out.push('\n');
    }
    out
}

/// The page `text` with a new block holding `content` placed by `place` next to the block
/// whose bullet is on `line`, counted from 1, and the new block's line, counted from 1.
/// `None` when that line starts no block. The named block keeps its text and its fold, as
/// Logseq's `insertBlock` leaves it.
pub(crate) fn insert(
    text: &str,
    line: usize,
    content: &str,
    place: Place,
) -> Option<(String, usize)> {
    let (mut lines, trailing) = split_lines(text);
    let (at, own_end, end) = subtree(&lines, line)?;
    let indent = leading(&lines[at]).to_owned();
    // A sibling or a last child goes after the children, before the blank lines that end
    // them, as Enter's new block does.
    let mut after = end;
    while after > at + 1 && lines[after - 1].trim().is_empty() {
        after -= 1;
    }
    let has_children = end > own_end;
    let child_indent = if has_children {
        leading(&lines[own_end]).to_owned()
    } else {
        // Logseq indents with tabs, and so do the Neovim keys.
        format!("{indent}\t")
    };
    let (index, indent) = match place {
        Place::After => (after, indent),
        Place::Before => (at, indent),
        Place::LastChild => (after, child_indent),
        Place::FirstChild if has_children => (own_end, child_indent),
        Place::FirstChild => (after, child_indent),
    };
    let content = content.trim_end_matches('\n');
    lines.splice(index..index, block_lines(&indent, content));
    Some((rejoin(&lines, trailing), index + 1))
}

/// Where a plugin's tree of new blocks goes, relative to the block it names, as Logseq
/// 0.10.15's `insertBatchBlock` places it by its `sibling` and `before` options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Batch {
    /// `sibling`: after the block and its children, at its level.
    After,
    /// `sibling` and `before`: after the block before it, which is its sibling above, or its
    /// parent when it is a first child, or the top of the page for the page's first block.
    AfterLeft,
    /// `sibling: false`: the block's first children.
    FirstChildren,
    /// No `sibling`: the block's first children when it has children, and after it otherwise.
    Auto,
}

/// The page `text` with `blocks`, each its depth below the tree's top and its text, placed by
/// `to` next to the block whose bullet is on `line`, counted from 1, and the first new block's
/// line, counted from 1. `None` when that line starts no block.
pub(crate) fn insert_tree(
    text: &str,
    line: usize,
    blocks: &[(usize, String)],
    to: Batch,
) -> Option<(String, usize)> {
    let (mut lines, trailing) = split_lines(text);
    let (at, own_end, end) = subtree(&lines, line)?;
    let indent = leading(&lines[at]).to_owned();
    let has_children = end > own_end;
    // After a block and its children, before the blank lines that end them.
    let after = |lines: &[String], start: usize, end: usize| {
        let mut after = end;
        while after > start + 1 && lines[after - 1].trim().is_empty() {
            after -= 1;
        }
        after
    };
    let to = match to {
        Batch::Auto if has_children => Batch::FirstChildren,
        Batch::Auto => Batch::After,
        to => to,
    };
    let (index, base) = match to {
        Batch::After | Batch::Auto => (after(&lines, at, end), indent),
        Batch::FirstChildren if has_children => (own_end, leading(&lines[own_end]).to_owned()),
        Batch::FirstChildren => (after(&lines, at, end), format!("{indent}\t")),
        Batch::AfterLeft => {
            let starts = outline(&lines);
            let k = starts.iter().position(|(index, _)| *index == at)?;
            let width = starts[k].1;
            // The nearest block above at the same width or less: a sibling or the parent.
            match starts[..k].iter().rev().find(|(_, w)| *w <= width) {
                Some((above, w)) if *w < width => {
                    let (parent, _, parent_end) = subtree(&lines, above + 1)?;
                    (
                        after(&lines, parent, parent_end),
                        leading(&lines[parent]).to_owned(),
                    )
                }
                _ => (at, indent),
            }
        }
    };
    let mut new = Vec::new();
    for (depth, content) in blocks {
        new.extend(block_lines(
            &format!("{base}{}", "\t".repeat(*depth)),
            content.trim_end_matches('\n'),
        ));
    }
    lines.splice(index..index, new);
    Some((rejoin(&lines, trailing), index + 1))
}

/// The ids on the `id::` property lines of `text`, in lower case, outside code fences.
pub(crate) fn ids(text: &str) -> Vec<String> {
    let lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let fenced = fenced_lines(&lines);
    lines
        .iter()
        .zip(fenced)
        .filter(|(line, fenced)| !fenced && !fence(line))
        .filter_map(|(line, _)| {
            let body = line.trim_start();
            let rest = body
                .strip_prefix("- ")
                .unwrap_or(body)
                .strip_prefix("id::")?;
            let id = rest.trim();
            (!id.is_empty()).then(|| id.to_lowercase())
        })
        .collect()
}

/// A line that starts with a list marker, `-`, `*` or `+` followed by whitespace or the
/// line's end: the width of its indentation, a tab counting four columns, and the text after
/// the marker.
fn list_item(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let indent = &line[..line.len() - trimmed.len()];
    let after = trimmed.strip_prefix(['-', '*', '+'])?;
    if !after.is_empty() && !after.starts_with([' ', '\t']) {
        return None;
    }
    let width = indent.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum();
    Some((width, after.trim_start_matches([' ', '\t'])))
}

/// Whether a line, after its indentation, is a Markdown heading: `#` signs followed by
/// whitespace or the line's end.
fn heading(line: &str) -> bool {
    let body = line.trim_start_matches([' ', '\t']);
    let after = body.trim_start_matches('#');
    after.len() < body.len() && (after.is_empty() || after.starts_with([' ', '\t']))
}

/// Whether pasted text holds Markdown blocks, as Logseq 0.10.15's `markdown-blocks?` tests
/// it: a line that starts with a list marker or a heading.
fn markdown_blocks(text: &str) -> bool {
    text.split('\n')
        .any(|line| list_item(line).is_some() || heading(line))
}

/// The blocks of pasted text, each with its depth below the first: Markdown blocks as an
/// outline, and other text as one block for each paragraph between blank lines, as Logseq
/// 0.10.15's `paste-text-parseable` and `paste-segmented-text` make them.
pub(crate) fn pasted_blocks(pasted: &str) -> Vec<(usize, String)> {
    let text = pasted.replace("\r\n", "\n");
    if !markdown_blocks(&text) {
        // Each paragraph is a block as written, so a fence in it keeps its lines.
        let mut paragraphs = Vec::new();
        let mut current: Vec<&str> = Vec::new();
        for line in text.split('\n').chain([""]) {
            if line.is_empty() {
                let paragraph = current.join("\n");
                if !paragraph.trim().is_empty() {
                    paragraphs.push((0, paragraph.trim().to_owned()));
                }
                current.clear();
            } else {
                current.push(line);
            }
        }
        return paragraphs;
    }
    // Each block's indentation width and its lines.
    let mut blocks: Vec<(usize, Vec<String>)> = Vec::new();
    let mut fenced = false;
    for line in text.split('\n') {
        let start = if fenced {
            None
        } else if let Some((width, rest)) = list_item(line) {
            Some((width, rest.to_owned()))
        } else if heading(line) && !line.starts_with([' ', '\t']) {
            Some((0, line.to_owned()))
        } else {
            None
        };
        let body = if let Some((width, rest)) = start {
            blocks.push((width, Vec::new()));
            rest
        } else {
            if blocks.is_empty() {
                if line.trim().is_empty() {
                    continue;
                }
                blocks.push((0, Vec::new()));
            }
            // Drop the block's indentation and up to two more columns, a tab counting four.
            let mut room = blocks.last().map_or(0, |block| block.0) + 2;
            let mut rest = line;
            while room > 0
                && let Some(c) = rest.chars().next().filter(|c| *c == ' ' || *c == '\t')
            {
                room = room.saturating_sub(if c == '\t' { 4 } else { 1 });
                rest = &rest[1..];
            }
            rest.to_owned()
        };
        if fence(&body) {
            fenced = !fenced;
        }
        if let Some(block) = blocks.last_mut() {
            block.1.push(body);
        }
    }
    let mut depths: Vec<usize> = Vec::new();
    blocks
        .into_iter()
        .map(|(width, mut lines)| {
            while lines.len() > 1 && lines.last().is_some_and(|line| line.trim().is_empty()) {
                lines.pop();
            }
            while depths.last().is_some_and(|&top| top >= width) {
                depths.pop();
            }
            let depth = depths.len();
            depths.push(width);
            (depth, lines.join("\n"))
        })
        .collect()
}

/// The page `text` after the block whose bullet is on `line`, counted from 1, takes `content`
/// as its own text and the blocks of `pasted` go in next to it, as Logseq 0.10.15's
/// `paste-blocks` places them, and the line, counted from 1, of the last pasted block. `None`
/// when that line starts no block. Text with no block only sets the block's text.
pub(crate) fn paste(
    text: &str,
    line: usize,
    content: &str,
    pasted: &str,
) -> Option<(String, usize)> {
    let blocks = pasted_blocks(pasted);
    let (with_text, _) = plan(text, line, content, &Action::Text)?;
    if blocks.is_empty() {
        return Some((with_text, line));
    }
    let (mut lines, trailing) = split_lines(&with_text);
    let (at, own_end, end) = subtree(&lines, line)?;
    let indent = leading(&lines[at]).to_owned();
    let has_children = end > own_end;
    // A block with an `id::` line may be referenced, so Logseq keeps it.
    let blank = content
        .split('\n')
        .all(|line| line.trim().is_empty() || line.trim().starts_with("collapsed::"));
    let referable = content
        .split('\n')
        .any(|line| line.trim().starts_with("id::"));
    let (index, base, replace) = if blank && !referable && (!has_children || blocks.len() == 1) {
        (at, indent, true)
    } else if has_children {
        (own_end, leading(&lines[own_end]).to_owned(), false)
    } else {
        // Right after the block, before the blank lines that follow it.
        let mut after = end;
        while after > at + 1 && lines[after - 1].trim().is_empty() {
            after -= 1;
        }
        (after, indent, false)
    };
    let mut new = Vec::new();
    let mut last = index;
    for (depth, content) in &blocks {
        last = index + new.len();
        new.extend(block_lines(
            &format!("{base}{}", "\t".repeat(*depth)),
            content,
        ));
    }
    let removed = if replace { own_end - at } else { 0 };
    lines.splice(index..index + removed, new);
    Some((rejoin(&lines, trailing), last + 1))
}

/// The page `text` without each block whose bullet is on one of `starts`, counted from 1, and
/// their children, as Logseq's `removeBlock` removes one block and `delete-selection` removes
/// the selected blocks. A block inside
/// another named block goes with it. `None` when a line starts no block.
pub(crate) fn remove_all(text: &str, starts: &[usize]) -> Option<String> {
    let (lines, trailing) = split_lines(text);
    let mut gone = vec![false; lines.len()];
    for &line in starts {
        let (at, _, end) = subtree(&lines, line)?;
        gone[at..end].fill(true);
    }
    let kept: Vec<String> = lines
        .into_iter()
        .zip(gone)
        .filter_map(|(line, gone)| (!gone).then_some(line))
        .collect();
    Some(rejoin(&kept, trailing))
}

/// Where [`drop_blocks`] puts the dragged blocks, relative to the block they were dropped
/// on, as Logseq 0.10.15's `*move-to` names the place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Drop {
    /// `:top`: right before the block, at its level.
    Top,
    /// `:sibling`: after the block and its children, at its level.
    Sibling,
    /// `:nested`: before the block's other children, at their level.
    Nested,
}

/// The page `text` after a drag moves the blocks whose bullets are on `starts`, counted from
/// 1, with their children, to `to` of the block on `target`, and the first moved block's new
/// line, counted from 1, as Logseq 0.10.15's `dnd/move-blocks` moves the dragged blocks. Of
/// the named blocks, only those inside no other named block move, in page order. Each moved
/// block takes the indentation of its new level, and its lines keep their indentation
/// relative to it; the blank lines after a block stay where they are. The page stays as it is
/// when the target is one of the moved blocks or inside one, as `outliner-core/move-blocks`
/// refuses such a move. `None` when a line starts no block.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58
pub(crate) fn drop_blocks(
    text: &str,
    starts: &[usize],
    target: usize,
    to: Drop,
) -> Option<(String, usize)> {
    let (lines, trailing) = split_lines(text);
    // Each named block's lines, without the blank lines that end it.
    let mut ranges = Vec::new();
    for &line in starts {
        let (at, _, mut end) = subtree(&lines, line)?;
        while end > at + 1 && lines[end - 1].trim().is_empty() {
            end -= 1;
        }
        ranges.push((at, end));
    }
    ranges.sort_unstable();
    let mut moved: Vec<(usize, usize)> = Vec::new();
    for range in ranges {
        if moved.last().is_none_or(|last| range.0 >= last.1) {
            moved.push(range);
        }
    }
    let (at, own_end, end) = subtree(&lines, target)?;
    if moved
        .iter()
        .any(|(first, last)| (*first..*last).contains(&at))
    {
        return Some((text.to_owned(), moved.first()?.0 + 1));
    }
    let mut after = end;
    while after > at + 1 && lines[after - 1].trim().is_empty() {
        after -= 1;
    }
    let own = leading(&lines[at]).to_owned();
    let (index, indent) = match to {
        Drop::Top => (at, own),
        Drop::Sibling => (after, own),
        // Logseq indents with tabs, and so do the Neovim keys.
        Drop::Nested if end > own_end => (own_end, leading(&lines[own_end]).to_owned()),
        Drop::Nested => (after, format!("{own}\t")),
    };
    let fenced = fenced_lines(&lines);
    let mut taken = vec![false; lines.len()];
    let mut block = Vec::new();
    for &(first, last) in &moved {
        taken[first..last].fill(true);
        let old = leading(&lines[first]);
        for index in first..last {
            let line = &lines[index];
            block.push(match line.strip_prefix(old) {
                Some(rest) if !line.is_empty() => format!("{indent}{rest}"),
                _ if fenced[index] || line.is_empty() => line.clone(),
                _ => format!("{indent}{}", line.trim_start()),
            });
        }
    }
    let mut out = Vec::with_capacity(lines.len());
    let mut line = 0;
    for (number, text) in lines.iter().enumerate() {
        if number == index {
            line = out.len();
            out.extend(block.iter().cloned());
        }
        if !taken[number] {
            out.push(text.clone());
        }
    }
    if index == lines.len() {
        line = out.len();
        out.extend(block);
    }
    Some((rejoin(&out, trailing), line + 1))
}

/// The text that confirms an edit which writes `written` at `line`, counted from 0, of
/// `new`, and the line it starts on. An edit that only removes lines writes nothing, so the
/// line after the removal confirms it; at the end of the page, the line before it, which
/// must then end the page. The last value says whether the text must end the page, as text
/// without a final newline must.
pub(crate) fn confirmation(new: &str, line: usize, written: &str) -> (usize, String, bool) {
    // Text without a final newline reaches the end of the page, so it must end it there too;
    // otherwise a shortened last line would match the old, longer one.
    if !written.is_empty() {
        return (line, written.to_owned(), !written.ends_with('\n'));
    }
    let lines: Vec<&str> = new.split_inclusive('\n').collect();
    match lines.get(line) {
        Some(next) => (line, (*next).to_owned(), false),
        None => match line.checked_sub(1).and_then(|before| lines.get(before)) {
            Some(before) => (line - 1, (*before).to_owned(), true),
            None => (line, String::new(), true),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The buffer `text` after the browser's edit of the block on `line`, planned on
    /// [`shown_text`] and applied as its difference from `text`, as `send_edit` sends it.
    fn edited_empty_page(text: &str, line: usize, content: &str, action: &Action) -> String {
        let (new, _) = plan(&shown_text(text), line, content, action).unwrap();
        let change = super::change(text, &new);
        format!(
            "{}{}{}",
            &text[..change.start],
            change.text,
            &text[change.end..]
        )
    }

    #[test]
    fn an_empty_page_reads_as_one_empty_block() {
        for (text, shown) in [
            ("", "-"),
            ("\n", "-\n"),
            ("  \n\n", "-\n"),
            ("- a\n", "- a\n"),
        ] {
            assert_eq!(shown_text(text), shown, "{text:?}");
        }
        assert_eq!(own_lines(&shown_text(""), 1).unwrap().text, "");
    }

    #[test]
    fn neovim_s_one_empty_line_holds_an_emptied_page() {
        let (line, written, end) = confirmation("", 0, "");
        assert!(holds("", line, &written, end));
        assert!(
            holds("\n", line, &written, end),
            "Neovim keeps one empty line"
        );
        assert!(!holds("- a\n", line, &written, end));
    }

    #[test]
    fn an_edit_of_an_empty_page_writes_its_first_block() {
        for text in ["", "\n", "\n\n"] {
            assert_eq!(
                edited_empty_page(text, 1, "pear", &Action::Text),
                if text.is_empty() {
                    "- pear"
                } else {
                    "- pear\n"
                },
                "{text:?}"
            );
        }
        let split = Action::Split {
            rest: String::new(),
            child: false,
        };
        assert_eq!(edited_empty_page("", 1, "pear", &split), "- pear\n-");
        assert_eq!(
            remove_all(&shown_text(""), &[1]).as_deref(),
            Some(""),
            "removing the empty block leaves the page empty"
        );
    }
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
    fn folds_several_blocks_at_once() {
        let text = "- a\n\t- b\n\t\t- c\n- d\n\t- e\n";
        let folded = fold_all(text, &[4, 1, 2], true).unwrap();
        assert_eq!(
            folded,
            "- a\n  collapsed:: true\n\t- b\n\t  collapsed:: true\n\t\t- c\n- d\n  collapsed:: true\n\t- e\n"
        );
        assert_eq!(fold_all(&folded, &[1, 3, 6], false).unwrap(), text);
        assert_eq!(
            fold_all(text, &[1, 1], true)
                .unwrap()
                .matches("collapsed")
                .count(),
            1
        );
        assert_eq!(
            fold_all(text, &[1, 9], true),
            None,
            "line 9 starts no block"
        );
    }

    #[test]
    fn leaves_a_block_without_children_open() {
        let text = "- a\n\t- b\n- c\n";
        assert_eq!(
            fold_all(text, &[2, 3], true).unwrap(),
            text,
            "b and c have no children"
        );
        let folded = "- c\n  collapsed:: true\n";
        assert_eq!(fold_all(folded, &[1], false).unwrap(), "- c\n");
    }

    #[test]
    fn makes_cards_of_blocks_that_are_not_cards() {
        let text =
            "- question\n  id:: 1234\n\t- answer\n- old #card\n-\n- Tagged\n  tags:: card, math\n";
        assert_eq!(
            card_all(text, &[6, 1, 4, 5]).unwrap(),
            "- question #card\n  id:: 1234\n\t- answer\n- old #card\n- #card\n- Tagged\n  tags:: card, math\n"
        );
        assert_eq!(card_all(text, &[2]), None, "line 2 starts no block");
    }

    #[test]
    fn reads_a_card_as_logseq_does() {
        assert!(names_card("old #card"));
        assert!(names_card("#Card, then text"));
        assert!(names_card("see [[Card]]"));
        assert!(names_card("see #[[card]]"));
        assert!(names_card("title\ntags:: math, card"));
        assert!(!names_card("#cards and cardboard"));
        assert!(!names_card("a#card"));
    }

    #[test]
    fn make_a_template_writes_its_properties() {
        assert_eq!(
            with_template("- first\n- second\n", 2, "Daily", true).unwrap(),
            "- first\n- second\n  template:: Daily\n"
        );
        assert_eq!(
            with_template("- meeting\n  id:: 1234\n\t- agenda\n", 1, "Meeting", false).unwrap(),
            "- meeting\n  id:: 1234\n  template:: Meeting\n  template-including-parent:: false\n\t- agenda\n"
        );
        // A name the block has is replaced, and the switch left on keeps the parent's line.
        assert_eq!(
            with_template(
                "- a\n  template:: Old\n  template-including-parent:: false\n",
                1,
                "New",
                true
            )
            .unwrap(),
            "- a\n  template:: New\n  template-including-parent:: false\n"
        );
        assert_eq!(with_template("- a\n", 3, "X", true), None);
        // A block of only properties keeps one line per key, and a code block gets the
        // property before its fence, as Logseq's `insert-property` writes them.
        assert_eq!(
            with_template("- template:: Old\n", 1, "New", true).unwrap(),
            "- template:: New\n"
        );
        assert_eq!(
            with_template("- ```js\n  code\n  ```\n", 1, "Code", true).unwrap(),
            "- template:: Code\n  ```js\n  code\n  ```\n"
        );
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

    #[test]
    fn sets_a_block_s_background_color_as_logseq_writes_it() {
        assert_eq!(
            with_background_color("first", Some("yellow")),
            "first\nbackground-color:: yellow"
        );
        assert_eq!(
            with_background_color("first\nid:: 1234\nmore text", Some("red")),
            "first\nid:: 1234\nbackground-color:: red\nmore text"
        );
        assert_eq!(
            with_background_color("first\nbackground-color:: red\nid:: 1234", Some("blue")),
            "first\nbackground-color:: blue\nid:: 1234"
        );
        assert_eq!(
            with_background_color("first\nbackground-color:: red\nid:: 1234", None),
            "first\nid:: 1234"
        );
        assert_eq!(with_background_color("first", None), "first");
        let text = "- a\n  background-color:: red\n- b\n\t- child\n";
        assert_eq!(
            color_all(text, &[3, 1], Some("green")).unwrap(),
            "- a\n  background-color:: green\n- b\n  background-color:: green\n\t- child\n"
        );
        assert_eq!(
            color_all(text, &[1], None).unwrap(),
            "- a\n- b\n\t- child\n"
        );
        assert_eq!(color_all(text, &[9], None), None);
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

    #[test]
    fn follows_lines_added_at_the_end_of_a_buffer_as_neovim_reports_them() {
        // Neovim reports a line added after a buffer's last line as text that starts with a
        // newline at the end of the line before, so the added block starts on the next line.
        let appended = change((1, 6), (1, 6), "\n\t- TODO last child");
        assert_eq!(follow(2, &line_start_form(&appended, true)), 2);
        assert_eq!(
            follow(5, &line_start_form(&appended, true)),
            6,
            "a block below the added line moves down"
        );
        // Neovim applies an edit after the last line by adding an empty line, writing the
        // edit over the newline before it, and removing the extra line again.
        let written = change((1, 6), (2, 0), "\n-\n\n");
        let removed = change((3, 0), (4, 0), "");
        let line = follow(2, &line_start_form(&written, true));
        assert_eq!(follow(line, &line_start_form(&removed, false)), 2);
        let split = change((1, 2), (1, 2), "\nrest");
        assert_eq!(
            follow(2, &line_start_form(&split, false)),
            3,
            "a line split in the middle moves the line after it"
        );
    }

    fn planned(text: &str, line: usize, content: &str, action: Action) -> (String, usize) {
        plan(text, line, content, &action).unwrap()
    }

    #[test]
    fn enter_splits_the_block_at_the_cursor() {
        let split = |rest: &str| Action::Split {
            rest: rest.to_owned(),
            child: false,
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
    fn enter_on_the_zoomed_block_adds_its_first_child() {
        let child = |rest: &str| Action::Split {
            rest: rest.to_owned(),
            child: true,
        };
        assert_eq!(
            planned("- a\n\t- b\n- c\n", 2, "b", child("")),
            ("- a\n\t- b\n\t\t-\n- c\n".to_owned(), 3),
            "a block with no children gets one, indented by a tab"
        );
        assert_eq!(
            planned("- a\n  - b\n    - c\n", 2, "b", child("x")),
            ("- a\n  - b\n    - x\n    - c\n".to_owned(), 3),
            "the new block goes before the other children, at their indentation"
        );
        assert_eq!(
            planned(
                "- b\n  collapsed:: true\n\t- c\n- d\n",
                1,
                "b",
                child("\ncollapsed:: true")
            ),
            ("- b\n  collapsed:: true\n\t-\n\t- c\n- d\n".to_owned(), 3),
            "a collapsed block gets a first child and stays collapsed"
        );
        assert_eq!(
            planned("- b\n  id:: 1234\n- d\n", 1, "", child("b\nid:: 1234")),
            ("-\n  id:: 1234\n\t- b\n- d\n".to_owned(), 3),
            "with the cursor at the start, no block goes in above"
        );
    }

    #[test]
    fn enter_keeps_the_block_s_hidden_properties_and_blank_lines() {
        let split = |rest: &str| Action::Split {
            rest: rest.to_owned(),
            child: false,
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

    /// The page after [`indent_outdent`] on `page`, and where it left the blocks.
    fn shifted(
        page: &[&str],
        top: usize,
        bottom: usize,
        indent: bool,
        unit: &str,
        logical: bool,
    ) -> (Vec<String>, Option<Shifted>) {
        let mut lines: Vec<String> = page.iter().map(|line| (*line).to_owned()).collect();
        let shifted = indent_outdent(&mut lines, top, bottom, indent, unit, logical);
        (lines, shifted)
    }

    #[test]
    fn indent_outdent_moves_a_block_with_its_children() {
        let page = ["- Apple", "- Pear", "\t- Asian"];
        let (lines, at) = shifted(&page, 1, 1, true, "\t", false);
        assert_eq!(lines, ["- Apple", "\t- Pear", "\t\t- Asian"]);
        assert_eq!(at, Some(Shifted { line: 1, moved: 0 }));
        let (back, _) = shifted(
            &["- Apple", "\t- Pear", "\t\t- Asian"],
            1,
            1,
            false,
            "\t",
            false,
        );
        assert_eq!(back, page);
        // From a continuation line of the block.
        let (lines, _) = shifted(&["- Apple", "- Pear", "  ripe"], 2, 2, true, "\t", false);
        assert_eq!(lines, ["- Apple", "\t- Pear", "\t  ripe"]);
    }

    #[test]
    fn indent_outdent_opens_a_collapsed_block_it_indents_under() {
        let page = ["- Apple", "  collapsed:: true", "\t- Kiwi", "- Pear"];
        let (lines, at) = shifted(&page, 3, 3, true, "\t", false);
        assert_eq!(lines, ["- Apple", "\t- Kiwi", "\t- Pear"]);
        assert_eq!(at, Some(Shifted { line: 2, moved: -1 }));
    }

    #[test]
    fn indent_outdent_outdents_directly_or_logically() {
        let page = ["- Apple", "\t- Kiwi", "\t- Pear"];
        let (direct, at) = shifted(&page, 1, 1, false, "\t", false);
        assert_eq!(direct, ["- Apple", "- Kiwi", "\t- Pear"]);
        assert_eq!(at, Some(Shifted { line: 1, moved: 0 }));
        let (logical, at) = shifted(&page, 1, 1, false, "\t", true);
        assert_eq!(logical, ["- Apple", "\t- Pear", "- Kiwi"]);
        assert_eq!(at, Some(Shifted { line: 2, moved: 1 }));
    }

    #[test]
    fn indent_outdent_moves_the_blocks_of_a_range() {
        let page = ["- Apple", "- Pear", "\t- Asian", "- Plum", "- Fig"];
        let (lines, _) = shifted(&page, 1, 3, true, "\t", false);
        assert_eq!(
            lines,
            ["- Apple", "\t- Pear", "\t\t- Asian", "\t- Plum", "- Fig"],
            "a range ends at the last block whose first line it holds"
        );
        // A range stops at a block above the first block's level.
        let page = ["- Apple", "\t- Kiwi", "\t- Pear", "- Plum"];
        let (lines, _) = shifted(&page, 2, 3, true, "\t", false);
        assert_eq!(lines, ["- Apple", "\t- Kiwi", "\t\t- Pear", "- Plum"]);
    }

    #[test]
    fn indent_outdent_writes_the_unit_it_is_given() {
        let (lines, _) = shifted(&["- Apple", "- Pear"], 1, 1, true, "  ", false);
        assert_eq!(lines, ["- Apple", "  - Pear"]);
        let (lines, _) = shifted(&["- Apple", "  - Pear"], 1, 1, false, "  ", false);
        assert_eq!(lines, ["- Apple", "- Pear"]);
        // A tab goes even when the unit is spaces.
        let (lines, _) = shifted(&["- Apple", "\t- Pear"], 1, 1, false, "  ", false);
        assert_eq!(lines, ["- Apple", "- Pear"]);
    }

    #[test]
    fn indent_outdent_leaves_a_block_with_nowhere_to_go() {
        let page = ["- Apple", "\t- Kiwi"];
        let (lines, at) = shifted(&page, 0, 0, true, "\t", false);
        assert_eq!(lines, page, "no block above at its level");
        assert_eq!(at, Some(Shifted { line: 0, moved: 0 }));
        let (lines, _) = shifted(&page, 1, 1, true, "\t", false);
        assert_eq!(lines, page, "a first child has no sibling above");
        let (lines, _) = shifted(&page, 0, 0, false, "\t", true);
        assert_eq!(lines, page, "a top-level block has no parent");
    }

    #[test]
    fn indent_outdent_answers_none_outside_a_block() {
        let page = [
            "title:: Fruit",
            "",
            "- Apple",
            "- code",
            "  ```",
            "  - not a block",
            "  ```",
        ];
        assert_eq!(shifted(&page, 0, 0, true, "\t", false).1, None);
        assert_eq!(shifted(&page, 5, 5, true, "\t", false).1, None);
        assert!(
            shifted(&page, 4, 4, true, "\t", false).1.is_some(),
            "the line that opens a fence belongs to its block"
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
        assert!(holds(new, 2, &change.text, false));
        assert!(!holds(TEXT, 2, &change.text, false));
        let same = super::change(TEXT, TEXT);
        assert_eq!(
            (same.start, same.end, same.text.as_str()),
            (TEXT.len(), TEXT.len(), "")
        );
    }

    fn joined(
        text: &str,
        line: usize,
        content: &str,
        key: Join,
    ) -> (String, Option<usize>, Option<usize>) {
        let joined = join(text, line, content, key).unwrap();
        (joined.text, joined.line, joined.caret)
    }

    #[test]
    fn backspace_joins_the_block_to_the_block_shown_above() {
        let back = Join::Backspace;
        assert_eq!(
            joined("- first\n- second\n", 2, "second", back),
            ("- firstsecond\n".to_owned(), Some(1), Some(5))
        );
        assert_eq!(
            joined("- first\n-\n- third\n", 2, "", back),
            ("- first\n- third\n".to_owned(), Some(1), Some(5)),
            "an empty block goes"
        );
        assert_eq!(
            joined("- a\n\t- a1\n- b\n", 3, "b", back).0,
            "- a\n\t- a1b\n",
            "the last child shown above"
        );
        assert_eq!(
            joined("- a\n  collapsed:: true\n\t- a1\n- b\n", 4, "b", back).0,
            "- ab\n  collapsed:: true\n\t- a1\n",
            "a collapsed block's children are hidden"
        );
        assert_eq!(
            joined("- a\n- b\n\t- b1\n", 2, "b", back),
            ("- ab\n\t- b1\n".to_owned(), Some(1), Some(1)),
            "the children move with the joined block"
        );
        let mixed = "- a\n\t- a1\n- b\n\t- b1\n";
        assert_eq!(
            joined(mixed, 3, "b", back),
            (mixed.to_owned(), Some(3), None),
            "two sets of children never mix"
        );
        assert_eq!(
            joined("- a\n\t- a1\n\t\t- x\n", 2, "a1", back),
            ("- a\n\t- a1\n\t\t- x\n".to_owned(), Some(2), None),
            "a first child with children stays"
        );
        assert_eq!(
            joined("- a\n- b\n", 1, "a", back),
            ("- a\n- b\n".to_owned(), Some(1), None),
            "the first block keeps its text"
        );
        assert_eq!(
            joined("-\n\n- b\n", 1, "", back),
            ("- b\n".to_owned(), None, None),
            "a blank first block goes, and the editor closes"
        );
        assert_eq!(
            joined("-\n  id:: 1111\n- b\n", 1, "\nid:: 1111", back),
            ("- b\n".to_owned(), None, None),
            "a first block that holds only its id is blank"
        );
        assert_eq!(
            joined("-\n", 1, "", back),
            ("-\n".to_owned(), Some(1), None),
            "the page's only block stays"
        );
        assert_eq!(
            joined("- first\n- second\n", 2, "2nd", back).0,
            "- first2nd\n",
            "with the new text"
        );
        assert_eq!(
            joined("- a\n\n- b\n\n- c\n", 3, "b\n", back).0,
            "- ab\n\n\n- c\n",
            "blank lines stay"
        );
    }

    #[test]
    fn a_join_keeps_the_referenced_id() {
        let back = Join::Backspace;
        assert_eq!(
            joined(
                "- a\n  id:: 1111\n- b\n  id:: 2222\n",
                3,
                "b\nid:: 2222",
                back
            ),
            ("- ab\n  id:: 2222\n".to_owned(), Some(1), Some(1))
        );
        assert_eq!(
            joined("- a\n  id:: 1111\n- b\n", 3, "b", back),
            ("- ab\n  id:: 1111\n".to_owned(), Some(1), Some(1))
        );
        assert_eq!(
            joined("- a\n- b\n  foo:: bar\n", 2, "b\nfoo:: bar", back).0,
            "- ab\n",
            "Backspace drops the properties of a block nothing references"
        );
        assert_eq!(
            joined("- a\n- b\n  foo:: bar\n", 1, "a", Join::Delete).0,
            "- ab\n  foo:: bar\n",
            "Delete keeps them"
        );
        assert_eq!(
            joined("- a\n  more\n- b\n  id:: 2222\n", 3, "b\nid:: 2222", back),
            ("- a\n  id:: 2222\n  moreb\n".to_owned(), Some(1), Some(16)),
            "the caret follows the properties above the join"
        );
        assert_eq!(
            joined(
                "- a\n  foo:: 1\n- b\n  id:: 2222\n  foo:: 2\n",
                3,
                "b\nid:: 2222\nfoo:: 2",
                back
            )
            .0,
            "- ab\n  id:: 2222\n  foo:: 2\n",
            "the referenced block's property wins"
        );
        assert_eq!(
            joined("- é\n- b\n", 2, "b", back).2,
            Some(1),
            "the caret counts UTF-16 code units"
        );
    }

    #[test]
    fn delete_joins_the_next_block() {
        let delete = Join::Delete;
        assert_eq!(
            joined("- first\n- second\n", 1, "first", delete),
            ("- firstsecond\n".to_owned(), Some(1), Some(5))
        );
        assert_eq!(
            joined("- a\n\t- a1\n\t- a2\n", 1, "a", delete).0,
            "- aa1\n\t- a2\n",
            "the first child"
        );
        assert_eq!(
            joined("- a\n- b\n\t- b1\n", 1, "a", delete).0,
            "- ab\n\t- b1\n",
            "the next block's children follow"
        );
        let deep = "- a\n\t- a1\n\t\t- x\n";
        assert_eq!(
            joined(deep, 1, "a", delete),
            (deep.to_owned(), Some(1), None)
        );
        let last = "- a\n\t- a1\n- b\n";
        assert_eq!(
            joined(last, 2, "a1", delete),
            (last.to_owned(), Some(2), None),
            "a last child has no next block at its level"
        );
        assert_eq!(
            joined(
                "- a\n  collapsed:: true\n\t- a1\n- b\n",
                1,
                "a\ncollapsed:: true",
                delete
            )
            .0,
            "- ab\n  collapsed:: true\n\t- a1\n",
            "a collapsed block joins the block after it"
        );
        assert_eq!(
            joined("- a\n  id:: 1111\n- b\n", 1, "a\nid:: 1111", delete),
            ("- ab\n  id:: 1111\n".to_owned(), Some(1), Some(1)),
            "the end of the text with its id"
        );
    }

    #[test]
    fn a_plugin_inserts_a_block_where_logseq_s_insert_block_puts_it() {
        let text = "- a\n\t- a1\n\t- a2\n\n- b\n";
        assert_eq!(
            insert(text, 1, "new", Place::LastChild),
            Some(("- a\n\t- a1\n\t- a2\n\t- new\n\n- b\n".to_owned(), 4)),
            "the last child goes before the blank line that ends the children"
        );
        assert_eq!(
            insert(text, 1, "new", Place::FirstChild),
            Some(("- a\n\t- new\n\t- a1\n\t- a2\n\n- b\n".to_owned(), 2))
        );
        assert_eq!(
            insert(text, 1, "new", Place::After),
            Some(("- a\n\t- a1\n\t- a2\n- new\n\n- b\n".to_owned(), 4))
        );
        assert_eq!(
            insert(text, 5, "new", Place::Before),
            Some(("- a\n\t- a1\n\t- a2\n\n- new\n- b\n".to_owned(), 5))
        );
        assert_eq!(
            insert(text, 4, "new", Place::After),
            None,
            "a blank line is no block"
        );
        let blank = "- a\n\n- b\n";
        assert_eq!(
            insert(blank, 1, "new", Place::After),
            Some(("- a\n- new\n\n- b\n".to_owned(), 2)),
            "a block without children keeps its blank lines after the new block"
        );
        assert_eq!(
            insert(blank, 1, "new", Place::LastChild),
            Some(("- a\n\t- new\n\n- b\n".to_owned(), 2))
        );
    }

    #[test]
    fn a_plugin_inserts_a_tree_where_logseq_s_insert_batch_block_puts_it() {
        let tree = [
            (0, "x".to_owned()),
            (1, "y\nkey:: value".to_owned()),
            (0, "z".to_owned()),
        ];
        let text = "- a\n\t- a1\n\t\t- a11\n\t- a2\n\n- b\n";
        let place = |line, to| insert_tree(text, line, &tree, to);
        assert_eq!(
            place(1, Batch::After),
            Some((
                "- a\n\t- a1\n\t\t- a11\n\t- a2\n- x\n\t- y\n\t  key:: value\n- z\n\n- b\n"
                    .to_owned(),
                5
            )),
            "siblings follow the children, before the blank line that ends them"
        );
        assert_eq!(
            place(1, Batch::FirstChildren),
            Some((
                "- a\n\t- x\n\t\t- y\n\t\t  key:: value\n\t- z\n\t- a1\n\t\t- a11\n\t- a2\n\n- b\n"
                    .to_owned(),
                2
            ))
        );
        assert_eq!(
            place(1, Batch::Auto),
            place(1, Batch::FirstChildren),
            "a block with children takes the tree as its first children"
        );
        assert_eq!(
            place(6, Batch::Auto),
            Some((
                "- a\n\t- a1\n\t\t- a11\n\t- a2\n\n- b\n- x\n\t- y\n\t  key:: value\n- z\n"
                    .to_owned(),
                7
            )),
            "a block without children takes the tree after it"
        );
        assert_eq!(
            place(4, Batch::AfterLeft),
            Some((
                "- a\n\t- a1\n\t\t- a11\n\t- x\n\t\t- y\n\t\t  key:: value\n\t- z\n\t- a2\n\n- b\n"
                    .to_owned(),
                4
            )),
            "after the sibling above and its children, right before the block"
        );
        assert_eq!(
            place(2, Batch::AfterLeft),
            Some((
                "- a\n\t- a1\n\t\t- a11\n\t- a2\n- x\n\t- y\n\t  key:: value\n- z\n\n- b\n"
                    .to_owned(),
                5
            )),
            "a first child's block before it is its parent"
        );
        assert_eq!(
            place(1, Batch::AfterLeft),
            Some((
                "- x\n\t- y\n\t  key:: value\n- z\n- a\n\t- a1\n\t\t- a11\n\t- a2\n\n- b\n"
                    .to_owned(),
                1
            )),
            "the page's first block takes the tree at the top of the page"
        );
        assert_eq!(
            insert_tree("- a", 1, &tree, Batch::FirstChildren),
            Some((
                "- a\n\t- x\n\t\t- y\n\t\t  key:: value\n\t- z".to_owned(),
                2
            )),
            "no newline the page did not have"
        );
        assert_eq!(insert_tree(text, 5, &tree, Batch::After), None);
    }

    #[test]
    fn the_ids_of_a_page_are_read_from_its_id_lines() {
        assert_eq!(
            ids("- a\n  id:: 6512A0F4-0000\n\t- b\n\t  id::\n- c\n  ```\n  id:: fenced\n  ```"),
            vec!["6512a0f4-0000".to_owned()],
            "a line in a code fence holds no id"
        );
    }

    #[test]
    fn a_child_of_a_block_without_children_goes_one_tab_deeper() {
        let text = "- a\n\t- a1\n\t  more\n- b";
        assert_eq!(
            insert(text, 2, "new\nid:: 6512a0f4-0000-4000-8000-000000000003", Place::FirstChild),
            Some((
                "- a\n\t- a1\n\t  more\n\t\t- new\n\t\t  id:: 6512a0f4-0000-4000-8000-000000000003\n- b"
                    .to_owned(),
                4
            ))
        );
        assert_eq!(
            insert(text, 4, "new", Place::LastChild),
            Some(("- a\n\t- a1\n\t  more\n- b\n\t- new".to_owned(), 5)),
            "no newline the page did not have"
        );
        let collapsed = "- a\n  collapsed:: true\n\t- a1\n";
        assert_eq!(
            insert(collapsed, 1, "new", Place::LastChild),
            Some(("- a\n  collapsed:: true\n\t- a1\n\t- new\n".to_owned(), 4)),
            "the block keeps its fold"
        );
    }

    #[test]
    fn a_selection_indents_and_outdents_as_one_run() {
        let indent = |text: &str, first, last| shift_run(text, first, last, &Action::Indent);
        let outdent = |text: &str, first, last| {
            shift_run(text, first, last, &Action::Outdent { logical: false })
        };
        assert_eq!(
            indent("- a\n- b\n- c\n", 2, 3),
            Some(("- a\n\t- b\n\t- c\n".to_owned(), 2))
        );
        assert_eq!(
            outdent("- a\n\t- b\n\t- c\n", 2, 3),
            Some(("- a\n- b\n- c\n".to_owned(), 2))
        );
        // A selected child goes with its selected parent.
        assert_eq!(
            indent("- a\n- b\n\t- b1\n- c\n", 2, 4),
            Some(("- a\n\t- b\n\t\t- b1\n\t- c\n".to_owned(), 2))
        );
        // The page's first block has nothing to go under.
        assert_eq!(
            indent("- a\n- b\n", 1, 2),
            Some(("- a\n- b\n".to_owned(), 1))
        );
        assert_eq!(indent("- a\n  more\n", 2, 2), None);
        assert_eq!(
            shift_run("- a\n", 1, 1, &Action::Text),
            None,
            "only the outline keys move a selection"
        );
    }

    #[test]
    fn a_selection_moves_as_one_run() {
        let up = |text: &str, first, last| shift_run(text, first, last, &Action::Move { up: true });
        let down =
            |text: &str, first, last| shift_run(text, first, last, &Action::Move { up: false });
        assert_eq!(
            up("- a\n- b\n\t- b1\n- c\n", 2, 4),
            Some(("- b\n\t- b1\n- c\n- a\n".to_owned(), 1))
        );
        assert_eq!(
            down("- a\n- b\n- c\n", 1, 2),
            Some(("- c\n- a\n- b\n".to_owned(), 2))
        );
        // A run of last children moves down to the start of the parent's next sibling's
        // children, and a run of first children up to the end of the parent's previous one's.
        let text = "- p\n\t- x\n\t- y\n- q\n\t- z\n";
        assert_eq!(
            down(text, 2, 3),
            Some(("- p\n- q\n\t- x\n\t- y\n\t- z\n".to_owned(), 3))
        );
        let text = "- p\n\t- z\n- q\n\t- x\n\t- y\n";
        assert_eq!(
            up(text, 4, 5),
            Some(("- p\n\t- z\n\t- x\n\t- y\n- q\n".to_owned(), 3))
        );
        // A run with nowhere to go stays.
        assert_eq!(up("- a\n- b\n", 1, 2), Some(("- a\n- b\n".to_owned(), 1)));
    }

    #[test]
    fn a_selection_copies_as_an_outline() {
        let text =
            "- a\n\t- b\n\t  id:: 6576e5b0-0000-4000-8000-000000000001\n\t\t- b1\n\t- c\n\n- d\n";
        assert_eq!(
            outline_text(text, &[2, 5]),
            Some("- b\n\t- b1\n- c".to_owned())
        );
        // A selected child is copied once, with its parent, and continuation lines keep
        // their place under their bullet.
        assert_eq!(
            outline_text("- a\n  more\n\t- a1\n- b\n", &[1, 3]),
            Some("- a\n  more\n\t- a1".to_owned())
        );
        // The shallowest selected bullet sets the left edge.
        assert_eq!(
            outline_text("- p\n\t- x\n- q\n", &[2, 3]),
            Some("\t- x\n- q".to_owned())
        );
        // A code line keeps its text, even one that reads like an `id::` property.
        assert_eq!(
            outline_text("\t- x\n\t  ```\n  id:: kept\n\t  ```\n", &[1]),
            Some("- x\n  ```\n  id:: kept\n  ```".to_owned())
        );
        assert_eq!(outline_text(text, &[9]), None);
    }

    #[test]
    fn a_selection_removes_each_block_with_its_children() {
        let text = "- a\n- b\n\t- b1\n- c\n- d\n";
        assert_eq!(remove_all(text, &[2, 4]), Some("- a\n- d\n".to_owned()));
        // A selected child goes with its selected parent.
        assert_eq!(
            remove_all(text, &[2, 3]),
            Some("- a\n- c\n- d\n".to_owned())
        );
        // Blocks apart from each other are removed in one change.
        assert_eq!(
            remove_all(text, &[1, 5]),
            Some("- b\n\t- b1\n- c\n".to_owned())
        );
        assert_eq!(remove_all(text, &[2, 9]), None);
    }

    #[test]
    fn a_plugin_removes_a_block_with_its_children() {
        let text = "- a\n\t- a1\n\t\t- a11\n\t- a2\n- b\n";
        assert_eq!(
            remove_all(text, &[2]),
            Some("- a\n\t- a2\n- b\n".to_owned())
        );
        assert_eq!(remove_all(text, &[1]), Some("- b\n".to_owned()));
        assert_eq!(
            remove_all(text, &[5]),
            Some("- a\n\t- a1\n\t\t- a11\n\t- a2\n".to_owned())
        );
        assert_eq!(remove_all("- only\n", &[1]), Some(String::new()));
        assert_eq!(remove_all(text, &[9]), None);
    }

    #[test]
    fn a_removal_is_confirmed_by_the_line_next_to_it() {
        let text = "- a\n\t- a1\n- b\n";
        let new = remove_all(text, &[2]).unwrap();
        let change = super::change(text, &new);
        assert_eq!(change.text, "");
        let (line, written, end) = confirmation(&new, change.line, &change.text);
        assert_eq!((line, written.as_str(), end), (1, "- b\n", false));
        assert!(holds(&new, line, &written, end));
        assert!(
            !holds(text, line, &written, end),
            "a dropped removal is stale"
        );

        let new = remove_all(text, &[3]).unwrap();
        let change = super::change(text, &new);
        let (line, written, end) = confirmation(&new, change.line, &change.text);
        assert_eq!((line, written.as_str(), end), (1, "\t- a1\n", true));
        assert!(holds(&new, line, &written, end));
        assert!(
            !holds(text, line, &written, end),
            "a dropped removal is stale"
        );

        assert_eq!(
            confirmation(&new, 0, "- x\n"),
            (0, "- x\n".to_owned(), false),
            "an edit that writes text is confirmed by it"
        );

        // On a page without a final newline, the removal leaves a shorter last line, which
        // the old page starts with too.
        let text = "- a\n- b";
        let new = remove_all(text, &[2]).unwrap();
        let change = super::change(text, &new);
        let (line, written, end) = confirmation(&new, change.line, &change.text);
        assert!(holds(&new, line, &written, end));
        assert!(
            !holds(text, line, &written, end),
            "a dropped removal is stale"
        );
    }

    #[test]
    fn pasted_text_becomes_blocks_as_logseq_reads_it() {
        let read = pasted_blocks;
        let one = |depth: usize, text: &str| (depth, text.to_owned());
        assert_eq!(
            read("- a\n  - b\n    more\n- c"),
            vec![one(0, "a"), one(1, "b\nmore"), one(0, "c")],
            "an outline indented with spaces"
        );
        assert_eq!(
            read("- a\r\n\t- b\r\n\t\t- c\r\n\t- d\r\n"),
            vec![one(0, "a"), one(1, "b"), one(2, "c"), one(1, "d")],
            "tabs and Windows line ends"
        );
        assert_eq!(
            read("* a\n* b\n+ c"),
            vec![one(0, "a"), one(0, "b"), one(0, "c")],
            "other list markers"
        );
        assert_eq!(
            read("# Title\ntext\n## Part\n- item"),
            vec![one(0, "# Title\ntext"), one(0, "## Part"), one(0, "item")],
            "a heading starts a block"
        );
        assert_eq!(
            read("intro\n- a"),
            vec![one(0, "intro"), one(0, "a")],
            "text before the first bullet is a block"
        );
        assert_eq!(
            read("- code\n  ```\n  - not a block\n  ```\n- next"),
            vec![one(0, "code\n```\n- not a block\n```"), one(0, "next")],
            "a fence keeps its lines"
        );
        assert_eq!(
            read("One line.\nStill one.\n\n\nTwo.\n"),
            vec![one(0, "One line.\nStill one."), one(0, "Two.")],
            "paragraphs"
        );
        assert_eq!(read("  - a\n- b"), vec![one(0, "a"), one(0, "b")]);
        assert_eq!(
            read("```\ncode\n\nmore\n```"),
            vec![one(0, "```\ncode"), one(0, "more\n```")],
            "paragraphs are blocks as written, fences and all"
        );
        assert_eq!(
            read("\t- b\n\t      code"),
            vec![one(0, "b\n    code")],
            "a continuation keeps indentation past the block's, with tabs and spaces mixed"
        );
        assert_eq!(read("\n\n  \n"), vec![], "only blank lines");
        assert!(
            !markdown_blocks("\u{a0}- a"),
            "only spaces and tabs indent, as in the browser"
        );
        assert_eq!(read("- a\n\n- b"), vec![one(0, "a"), one(0, "b")]);
    }

    #[test]
    fn a_paste_places_blocks_as_logseq_s_paste_blocks_does() {
        let text = "- first\n\t- child\n- second\n  continued\n- third\n";
        assert_eq!(
            paste(text, 5, "third", "- a\n  - b\n- c"),
            Some((
                "- first\n\t- child\n- second\n  continued\n- third\n- a\n\t- b\n- c\n".to_owned(),
                8
            )),
            "after a block without children"
        );
        assert_eq!(
            paste(text, 5, "third", "One line.\nStill one.\n\nTwo."),
            Some((
                "- first\n\t- child\n- second\n  continued\n- third\n- One line.\n  Still one.\n- Two.\n"
                    .to_owned(),
                8
            )),
            "paragraphs"
        );
        assert_eq!(
            paste(text, 1, "first", "- a\n- b"),
            Some((
                "- first\n\t- a\n\t- b\n\t- child\n- second\n  continued\n- third\n".to_owned(),
                3
            )),
            "as first children of a block with children"
        );
        assert_eq!(
            paste(text, 5, "third, edited", "- a\n- b"),
            Some((
                "- first\n\t- child\n- second\n  continued\n- third, edited\n- a\n- b\n".to_owned(),
                7
            )),
            "with the text typed before the paste"
        );
        assert_eq!(
            paste("- a\n\t-\n- b\n", 2, "", "- x\n\t- y"),
            Some(("- a\n\t- x\n\t\t- y\n- b\n".to_owned(), 3)),
            "in place of an empty block"
        );
        assert_eq!(
            paste("- a\n\t- a1\n", 1, "", "- x"),
            Some(("- x\n\t- a1\n".to_owned(), 1)),
            "one block in place of an empty block with children"
        );
        assert_eq!(
            paste("-\n  id:: 1234\n", 1, "\nid:: 1234", "- x"),
            Some(("-\n  id:: 1234\n- x\n".to_owned(), 3)),
            "an empty block with an id stays"
        );
        assert_eq!(
            paste(
                "- a\n  collapsed:: true\n\t- a1\n",
                1,
                "a\ncollapsed:: true",
                "- x"
            ),
            Some(("- a\n  collapsed:: true\n\t- x\n\t- a1\n".to_owned(), 3)),
            "under a collapsed block"
        );
        assert_eq!(
            paste("- a\n\n- b\n", 1, "a\n", "- x"),
            Some(("- a\n- x\n\n- b\n".to_owned(), 2)),
            "before the blank lines after the block"
        );
        assert_eq!(
            paste("- a\n", 1, "a!", "\n\n"),
            Some(("- a!\n".to_owned(), 1)),
            "text with no block only sets the block's text"
        );
    }

    #[test]
    fn drop_blocks_moves_the_dragged_blocks_as_logseq_does() {
        let drop = |text: &str, starts: &[usize], target, to| {
            drop_blocks(text, starts, target, to).map(|(text, _)| text)
        };
        assert_eq!(
            drop_blocks("- a\n\t- a1\n- b\n- c\n", &[4], 1, Drop::Sibling),
            Some(("- a\n\t- a1\n- c\n- b\n".to_owned(), 3)),
            "a sibling drop goes after the target and its children"
        );
        assert_eq!(
            drop_blocks("- a\n- b\n- c\n", &[3], 1, Drop::Top),
            Some(("- c\n- a\n- b\n".to_owned(), 1)),
            "a top drop goes before the first block"
        );
        assert_eq!(
            drop_blocks("- a\n\t- a1\n- b\n- c\n", &[4], 3, Drop::Top),
            Some(("- a\n\t- a1\n- c\n- b\n".to_owned(), 3)),
            "a top drop on a block with a sibling above goes right before it, as moveBlock's \
             before does"
        );
        assert_eq!(
            drop("- a\n\t- a1\n- b\n\t- b1\n", &[3], 1, Drop::Nested).as_deref(),
            Some("- a\n\t- b\n\t\t- b1\n\t- a1\n"),
            "a nested drop goes first among the target's children, one level in"
        );
        assert_eq!(
            drop("- a\n- b\n", &[2], 1, Drop::Nested).as_deref(),
            Some("- a\n\t- b\n"),
            "a nested drop on a block with no children takes a tab more"
        );
        assert_eq!(
            drop("- a\n\t- a1\n- b\n", &[2], 3, Drop::Sibling).as_deref(),
            Some("- a\n- b\n- a1\n"),
            "a child dropped after a top-level block goes to the top level"
        );
        assert_eq!(
            drop("- a\n- b\n- c\n- d\n", &[1, 2], 4, Drop::Sibling).as_deref(),
            Some("- c\n- d\n- a\n- b\n"),
            "the selected blocks move together in page order"
        );
        assert_eq!(
            drop("- a\n\t- a1\n- b\n- c\n", &[1, 2, 4], 3, Drop::Sibling).as_deref(),
            Some("- b\n- a\n\t- a1\n- c\n"),
            "a selected child moves with its parent, and a block may be dropped next to itself"
        );
        assert_eq!(
            drop("- a\n\t- a1\n- b\n", &[1], 2, Drop::Sibling).as_deref(),
            Some("- a\n\t- a1\n- b\n"),
            "a drop inside the dragged block changes nothing"
        );
        assert_eq!(
            drop("- a\n\t- a1\n- b\n", &[1], 1, Drop::Nested).as_deref(),
            Some("- a\n\t- a1\n- b\n"),
            "a drop on the dragged block changes nothing"
        );
        let id = "  id:: 6500a0b0-0000-4000-8000-000000000001";
        assert_eq!(
            drop(
                &format!("- a\n- b\n{id}\n  collapsed:: true\n\t- b1\n"),
                &[2],
                1,
                Drop::Nested
            ),
            Some(format!(
                "- a\n\t- b\n\t{id}\n\t  collapsed:: true\n\t\t- b1\n"
            )),
            "the moved block keeps its properties and its children"
        );
        assert_eq!(
            drop(
                "- a\n  collapsed:: true\n\t- a1\n- b\n",
                &[4],
                1,
                Drop::Nested
            )
            .as_deref(),
            Some("- a\n  collapsed:: true\n\t- b\n\t- a1\n"),
            "a nested drop leaves the target collapsed"
        );
        assert_eq!(
            drop("- a\n\n- b\n- c\n\n- d", &[4], 1, Drop::Sibling).as_deref(),
            Some("- a\n- c\n\n- b\n\n- d"),
            "blank lines stay where they are, and a page without a final newline keeps none"
        );
        assert_eq!(
            drop("  - a\n  - b\n", &[2], 1, Drop::Nested).as_deref(),
            Some("  - a\n  \t- b\n"),
            "a page indented with spaces keeps the target's indentation"
        );
        assert_eq!(
            drop("- a\n", &[1], 3, Drop::Top),
            None,
            "a line with no block"
        );
    }
}
