//! A block's heading, as Logseq's heading menu sets it for one block or for every block of a
//! selection.
//!
//! The menu offers `H1` to `H6`, `Auto` and none. In a Markdown page Logseq writes a level
//! as `#` marks before the block's text, `Auto` as the `heading:: true` property, and none
//! by taking both away
//! ([`set-heading-aux!` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3822-L3862),
//! [`custom-context-menu-content` in `content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L40)).
//! [`GardenIndex::set_heading`] plans the edits for the block at an offset, and
//! [`GardenIndex::set_headings`] for every block of a range.

use std::fmt;
use std::path::Path;

use super::completion::is_property_line;
use super::task_markers::{block_at, blocks_in_range};
use super::{GardenIndex, Replacement, SourceRange, TreeBlock, block_tree};

/// A heading Logseq's menu sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heading {
    /// `H1` to `H6`: `#` marks before the block's text.
    Level(u8),
    /// `Auto`: the `heading:: true` property, which Logseq shows at the size of the block's
    /// depth.
    Auto,
}

impl Heading {
    /// The heading a word names: `1` to `6`, or `auto`.
    pub fn from_word(word: &str) -> Option<Self> {
        match word.to_ascii_lowercase().as_str() {
            "auto" | "true" => Some(Self::Auto),
            level => level
                .parse::<u8>()
                .ok()
                .filter(|level| (1..=6).contains(level))
                .map(Self::Level),
        }
    }
}

impl fmt::Display for Heading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Level(level) => write!(f, "heading {level}"),
            Self::Auto => write!(f, "auto heading"),
        }
    }
}

/// What an edit does, as an editor names it: `Set heading 2`, `Set auto heading` or
/// `Remove heading`.
fn title(to: Option<Heading>) -> String {
    match to {
        Some(heading) => format!("Set {heading}"),
        None => "Remove heading".to_owned(),
    }
}

/// The edits that set one block's heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadingStep {
    /// The heading the block has.
    pub from: Option<Heading>,
    /// The heading the edits write, or `None` when they take it away.
    pub to: Option<Heading>,
    /// The edits to the block's lines, in the order of the document.
    pub edits: Vec<Replacement>,
}

impl HeadingStep {
    /// What the edits do, as an editor names them.
    pub fn title(&self) -> String {
        title(self.to)
    }
}

/// The edits that set the heading of the blocks of a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadingSteps {
    pub to: Option<Heading>,
    /// One step for each block that changes, in the order of the document.
    pub steps: Vec<HeadingStep>,
}

impl HeadingSteps {
    /// What the edits do: `Set heading 2` for one block, or `Set heading 2 on 3 blocks`.
    pub fn title(&self) -> String {
        match self.steps.len() {
            1 => title(self.to),
            blocks => format!("{} on {blocks} blocks", title(self.to)),
        }
    }
}

/// Why a position or a range gets no new heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingRefusal {
    /// The index holds no document at the path.
    NoDocument,
    /// The offset is in no block.
    NoBlock,
    /// The block's first line holds no text to put `#` marks before: it is a property, or
    /// the start of a code block, a quote, a table or an Org block.
    NoText,
    /// The block has the heading already.
    Set(Option<Heading>),
    /// No block of the range changes.
    NoBlockToChange(Option<Heading>),
}

impl fmt::Display for HeadingRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocument => write!(f, "the file is not in the garden"),
            Self::NoBlock => write!(f, "the cursor is in no block"),
            Self::NoText => write!(f, "the block's first line holds no text for a heading"),
            Self::Set(Some(heading)) => write!(f, "the block has {heading} already"),
            Self::Set(None) => write!(f, "the block has no heading"),
            Self::NoBlockToChange(Some(heading)) => {
                write!(f, "every block in the range has {heading} already")
            }
            Self::NoBlockToChange(None) => write!(f, "no block in the range has a heading"),
        }
    }
}

impl GardenIndex {
    /// The edits that set the heading of the block that holds `offset`, as Logseq's heading
    /// menu does. `None` takes the heading away.
    pub fn set_heading(
        &self,
        path: &Path,
        offset: usize,
        to: Option<Heading>,
    ) -> Result<HeadingStep, HeadingRefusal> {
        let document = self.documents.get(path).ok_or(HeadingRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, offset).ok_or(HeadingRefusal::NoBlock)?;
        heading_step(source, block, to)
    }

    /// The edits that set the heading of every block that has a line of its own in `range`,
    /// in one change, as Logseq's heading menu does for a selection of blocks. A block that
    /// has the heading already, or that can't take it, stays as it is. A range in which no
    /// block changes is refused.
    pub fn set_headings(
        &self,
        path: &Path,
        range: SourceRange,
        to: Option<Heading>,
    ) -> Result<HeadingSteps, HeadingRefusal> {
        let document = self.documents.get(path).ok_or(HeadingRefusal::NoDocument)?;
        let source = document.source();
        let tree = block_tree(source);
        heading_steps(source, blocks_in_range(source, &tree.blocks, range), to)
    }
}

/// The edits that set the heading of each block whose bullet's line starts at one of
/// `starts` in `source`, in one change, as Logseq's heading menu does for the selected blocks
/// of a page's text that the index may not hold yet, such as the live view's buffer. The
/// blocks follow the rules of [`GardenIndex::set_headings`]; a start that begins no block is
/// refused with [`HeadingRefusal::NoBlock`].
pub fn set_headings_at(
    source: &str,
    starts: &[usize],
    to: Option<Heading>,
) -> Result<HeadingSteps, HeadingRefusal> {
    let tree = block_tree(source);
    let mut found: Vec<&TreeBlock> = Vec::new();
    for &start in starts {
        let block = block_at(&tree.blocks, start)
            .filter(|block| block.range.start == start)
            .ok_or(HeadingRefusal::NoBlock)?;
        if !found.iter().any(|other| other.range.start == start) {
            found.push(block);
        }
    }
    found.sort_by_key(|block| block.range.start);
    heading_steps(source, found, to)
}

/// The steps for `blocks` of `source`, leaving out each block that has the heading already or
/// can't take it, and refusing when none changes.
fn heading_steps<'a>(
    source: &str,
    blocks: impl IntoIterator<Item = &'a TreeBlock>,
    to: Option<Heading>,
) -> Result<HeadingSteps, HeadingRefusal> {
    let mut set = false;
    let mut steps = Vec::new();
    for block in blocks {
        match heading_step(source, block, to) {
            Ok(step) => steps.push(step),
            Err(HeadingRefusal::Set(_)) => set = true,
            Err(_) => {}
        }
    }
    match (steps.is_empty(), set) {
        (false, _) => Ok(HeadingSteps { to, steps }),
        (true, true) => Err(HeadingRefusal::NoBlockToChange(to)),
        (true, false) => Err(HeadingRefusal::NoText),
    }
}

/// A block's `heading::` property line after its first line.
struct HeadingProperty {
    /// From the start of the line to the start of the next line.
    line: SourceRange,
    /// The heading the value names: `true`, or a level.
    heading: Option<Heading>,
}

/// The edits that give `block` of `source` the heading `to`, by the cases of Logseq's
/// `set-heading-aux!` for a Markdown block.
fn heading_step(
    source: &str,
    block: &TreeBlock,
    to: Option<Heading>,
) -> Result<HeadingStep, HeadingRefusal> {
    let start = block.range.start;
    let line_end = source[start..]
        .find('\n')
        .map_or(source.len(), |n| start + n);
    let line = source[start..line_end].trim_end_matches('\r');
    let indent = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
    let after_dash = line[indent.len()..]
        .strip_prefix('-')
        .ok_or(HeadingRefusal::NoBlock)?;
    let content = after_dash.trim_start_matches([' ', '\t']);
    let content_start = start + line.len() - content.len();
    // The `#` marks and the white space after them, as Logseq's `^#+\s+` takes them.
    let marks = content.len() - content.trim_start_matches('#').len();
    let spaces = content[marks..].len() - content[marks..].trim_start_matches([' ', '\t']).len();
    let marked = (marks > 0 && spaces > 0).then_some(marks + spaces);
    let property = heading_property(source, line_end);
    // Logseq reads a heading property first, then the `#` marks.
    let from = match &property {
        Some(property) if property.heading.is_some() => property.heading,
        _ => marked.and(u8::try_from(marks).ok()).map(Heading::Level),
    };
    if from == to {
        return Err(HeadingRefusal::Set(to));
    }
    let mut edits = Vec::new();
    // The `#` marks, set or cleared.
    match (to, marked) {
        (Some(Heading::Level(level)), _) => {
            let no_text = is_property_line(content)
                || ["```", ">", "|", "#+"]
                    .iter()
                    .any(|opening| content.starts_with(opening));
            if no_text {
                return Err(HeadingRefusal::NoText);
            }
            let end = content_start + marked.unwrap_or(0);
            // A lone dash gets a space before the marks.
            let space = if after_dash.is_empty() { " " } else { "" };
            edits.push(Replacement {
                range: SourceRange::new(content_start, end),
                text: format!("{space}{} ", "#".repeat(usize::from(level))),
            });
        }
        (_, Some(length)) if matches!(from, Some(Heading::Level(_))) => {
            edits.push(Replacement {
                range: SourceRange::new(content_start, content_start + length),
                text: String::new(),
            });
        }
        _ => {}
    }
    // The `heading::` line: `true` for `Auto`, and none otherwise. A level written as a
    // property gives way to the `#` marks, so the block reads one heading.
    match (to, property) {
        (Some(Heading::Auto), Some(property)) => edits.push(Replacement {
            range: property.line,
            text: format!("{indent}  heading:: true\n"),
        }),
        (Some(Heading::Auto), None) => edits.push(property_insert(source, start, indent)),
        (_, Some(property)) => edits.push(Replacement {
            range: property.line,
            text: String::new(),
        }),
        (_, None) => {}
    }
    edits.sort_by_key(|edit| edit.range.start);
    Ok(HeadingStep { from, to, edits })
}

/// The `heading::` property among the property lines that follow the first line, which
/// ends at `line_end`.
fn heading_property(source: &str, line_end: usize) -> Option<HeadingProperty> {
    let mut at = (line_end + 1).min(source.len());
    while at < source.len() {
        let end = source[at..].find('\n').map_or(source.len(), |n| at + n + 1);
        let text = source[at..end].trim_end_matches(['\n', '\r']).trim_start();
        if text.starts_with('-') || !is_property_line(text) {
            return None;
        }
        if let Some((key, value)) = text.split_once("::")
            && key.trim().eq_ignore_ascii_case("heading")
        {
            return Some(HeadingProperty {
                line: SourceRange::new(at, end),
                heading: Heading::from_word(value.trim()),
            });
        }
        at = end;
    }
    None
}

/// The edit that adds `heading:: true` to the block whose bullet's line starts at `start`,
/// after its first line and its property lines, as Logseq adds a property.
fn property_insert(source: &str, start: usize, indent: &str) -> Replacement {
    let line = format!("{indent}  heading:: true");
    let mut at = source[start..]
        .find('\n')
        .map_or(source.len(), |n| start + n + 1);
    while at < source.len() {
        let end = source[at..].find('\n').map_or(source.len(), |n| at + n + 1);
        let text = source[at..end].trim_end_matches(['\n', '\r']).trim_start();
        if text.starts_with('-') || !is_property_line(text) {
            break;
        }
        at = end;
    }
    let text = if source[..at].ends_with('\n') {
        format!("{line}\n")
    } else {
        format!("\n{line}")
    };
    Replacement {
        range: SourceRange::new(at, at),
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` after the step for `to` at the block whose bullet starts at `at`.
    fn set_at(text: &str, at: &str, to: Option<Heading>) -> Result<String, HeadingRefusal> {
        let tree = block_tree(text);
        let offset = text.find(at).unwrap();
        let block = block_at(&tree.blocks, offset).unwrap();
        let step = heading_step(text, block, to)?;
        let mut text = text.to_owned();
        for edit in step.edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        Ok(text)
    }

    fn set(text: &str, to: Option<Heading>) -> Result<String, HeadingRefusal> {
        set_at(text, "-", to)
    }

    const H2: Option<Heading> = Some(Heading::Level(2));
    const AUTO: Option<Heading> = Some(Heading::Auto);

    #[test]
    fn a_level_writes_marks_before_the_text() {
        assert_eq!(set("- Pears\n", H2).unwrap(), "- ## Pears\n");
        assert_eq!(set("- # Pears\n", H2).unwrap(), "- ## Pears\n");
        assert_eq!(set("- ###   Pears\n", H2).unwrap(), "- ## Pears\n");
        assert_eq!(set("- TODO Pears\n", H2).unwrap(), "- ## TODO Pears\n");
        assert_eq!(set("- ## Pears\n", H2), Err(HeadingRefusal::Set(H2)));
        // A tag is not a heading.
        assert_eq!(set("- #fruit\n", H2).unwrap(), "- ## #fruit\n");
        assert_eq!(set("-\n", H2).unwrap(), "- ## \n");
    }

    #[test]
    fn a_level_replaces_auto() {
        assert_eq!(
            set("- Pears\n  heading:: true\n  kind:: fruit\n", H2).unwrap(),
            "- ## Pears\n  kind:: fruit\n"
        );
    }

    #[test]
    fn auto_writes_the_property_and_clears_the_marks() {
        assert_eq!(
            set("- Pears\n  kind:: fruit\n\t- child\n", AUTO).unwrap(),
            "- Pears\n  kind:: fruit\n  heading:: true\n\t- child\n"
        );
        assert_eq!(
            set("- ## Pears", AUTO).unwrap(),
            "- Pears\n  heading:: true"
        );
        assert_eq!(
            set("- Pears\n  heading:: true\n", AUTO),
            Err(HeadingRefusal::Set(AUTO))
        );
    }

    #[test]
    fn none_takes_away_marks_and_the_property() {
        assert_eq!(set("- ## Pears\n", None).unwrap(), "- Pears\n");
        assert_eq!(
            set("- Pears\n  heading:: true\n  kind:: fruit\n", None).unwrap(),
            "- Pears\n  kind:: fruit\n"
        );
        assert_eq!(set("- Pears\n", None), Err(HeadingRefusal::Set(None)));
    }

    #[test]
    fn a_nested_block_keeps_its_indentation() {
        let text = "- top\n\t- Pears\n\t  kind:: fruit\n";
        assert_eq!(
            set_at(text, "\t- Pears", AUTO).unwrap(),
            "- top\n\t- Pears\n\t  kind:: fruit\n\t  heading:: true\n"
        );
    }

    #[test]
    fn a_block_without_a_title_line_takes_no_marks() {
        assert_eq!(
            set("- ```rust\n  let x = 1;\n  ```\n", H2),
            Err(HeadingRefusal::NoText)
        );
    }

    /// `text` after [`set_headings_at`] on the blocks whose bullets start at each of `at`.
    fn set_all(text: &str, at: &[&str], to: Option<Heading>) -> Result<String, HeadingRefusal> {
        let starts: Vec<usize> = at.iter().map(|at| text.find(at).unwrap()).collect();
        let steps = set_headings_at(text, &starts, to)?;
        let mut text = text.to_owned();
        for edit in steps.steps.iter().flat_map(|step| &step.edits).rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        Ok(text)
    }

    #[test]
    fn sets_the_heading_of_listed_blocks() {
        let text = "- # a\n- b\n  heading:: true\n- c\n";
        assert_eq!(
            set_all(text, &["- # a", "- b"], None).unwrap(),
            "- a\n- b\n- c\n"
        );
        assert_eq!(
            set_all(text, &["- c", "- # a"], H2).unwrap(),
            "- ## a\n- b\n  heading:: true\n- ## c\n"
        );
        // A nested block, and a block listed twice.
        let nested = "- top\n\t- Pears\n";
        assert_eq!(
            set_all(nested, &["\t- Pears", "\t- Pears"], H2).unwrap(),
            "- top\n\t- ## Pears\n"
        );
    }

    #[test]
    fn leaves_blocks_that_have_the_heading() {
        let text = "- ## a\n- b\n";
        assert_eq!(
            set_all(text, &["- ## a", "- b"], H2).unwrap(),
            "- ## a\n- ## b\n"
        );
        assert_eq!(
            set_all(text, &["- ## a"], H2),
            Err(HeadingRefusal::NoBlockToChange(H2))
        );
    }

    #[test]
    fn refuses_a_start_that_begins_no_block() {
        let text = "- a\n  more\n";
        assert_eq!(set_all(text, &["  more"], H2), Err(HeadingRefusal::NoBlock));
    }

    #[test]
    fn words_name_headings() {
        assert_eq!(Heading::from_word("3"), Some(Heading::Level(3)));
        assert_eq!(Heading::from_word("Auto"), AUTO);
        assert_eq!(Heading::from_word("7"), None);
        assert_eq!(Heading::from_word("none"), None);
    }
}
