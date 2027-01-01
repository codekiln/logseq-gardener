//! Completion: what is being typed at a cursor, and what the garden offers for it.
//!
//! [`completion_context`] reads the text around an offset and reports a page link, a tag, a
//! block reference, a property key, a property value, the destination of a link to a file
//! in `assets/`, the date after `SCHEDULED: <` and `DEADLINE: <`, a block command after `<`
//! or a `/` command, with the text typed so far and the range a chosen candidate replaces. It
//! reads the line as text, because a half-typed `[[Fru` is not a link the parser knows yet. [`GardenIndex::completions`] lists and ranks
//! the candidates for a context.
//!
//! ```
//! use logseq_gardener_sdk::index::{CompletionKind, completion_context};
//!
//! let text = "- See [[Fru]] today\n";
//! let context = completion_context(text, text.find("]]").unwrap()).unwrap();
//! assert_eq!(context.kind, CompletionKind::PageLink);
//! assert_eq!(context.typed, "Fru");
//! // A chosen page replaces the typed text and the closing pair after the cursor.
//! assert_eq!(context.replace.text(text), "Fru]]");
//! ```

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::block_commands::block_command_candidates;
use super::logbook::ClockTime;
use super::planning_dates::{PLANNING_OPENERS, date_candidates};
use super::query_filters::{filter_candidates, read_query};
use super::{
    ASSETS_DIRECTORY, BlockIdWrite, GardenIndex, PageId, Replacement, SourceRange, id_line_edit,
    new_block_id,
};
use crate::ast::Inline;
use crate::cards::is_hidden_property;
use crate::inline_references::tag_page_name;
use crate::journals::{JournalDate, parse_journal_reference};
use crate::page_names::{
    has_outer_space, is_linkable_property, linkable_property_names, lookup_key,
    page_alias_spellings,
};
use crate::page_search::search_normalize;
use crate::page_search::{self, PageSearch, menu_order, typed_row_place};
use crate::property_names::valid_property_name;
use crate::search::{fuzzy_score, normalize};

/// What is being typed at a cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionKind {
    /// A page name after `[[`, also in `{{embed [[` and `#[[`.
    PageLink,
    /// A page name after `#`.
    Tag,
    /// A block after `((`, also in `{{embed ((`.
    BlockReference,
    /// The key of a property line.
    PropertyKey,
    /// The value of the property with this key, in lower case.
    PropertyValue { key: String },
    /// The name after the last comma in the value of the property with this key, in lower case,
    /// when the key is `tags`, `alias`, `aliases` or a key in the garden's `:property/separated-by-commas`.
    PropertyListValue { key: String },
    /// The path of a file beneath `assets/`, after `](../assets/` in a link or an image.
    AssetFile,
    /// The date after `SCHEDULED: <` or `DEADLINE: <` on a line of its own. With `close`,
    /// a chosen date also writes the `>` that ends it; without, a time or a repeater
    /// follows the date and stays.
    PlanningDate { close: bool },
    /// A block command such as `query` after a `<` that starts the text of a line. `indent`
    /// is what each line after the first of the written block starts with.
    BlockCommand { indent: String },
    /// A `/` command such as `/today`, after a `/` that starts the text of a line or follows
    /// white space.
    SlashCommand,
    /// A filter name such as `task`, typed right after a `(` inside `{{query`. With `close`,
    /// a chosen name also writes the `)` that ends its clause.
    QueryFilter { close: bool },
    /// A value of the filter `filter`, in lower case, inside its parentheses in `{{query`,
    /// after the values `args` the clause already writes.
    QueryValue { filter: String, args: Vec<String> },
}

/// What is being typed at a cursor, and the source a chosen candidate replaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionContext {
    pub kind: CompletionKind,
    /// The text between the start of the name, key or value and the cursor.
    pub typed: String,
    /// The typed text, the rest of the name after the cursor, and a closing `]]`, `))` or
    /// `)` that follows it.
    pub replace: SourceRange,
    /// Whether the cursor directly follows `key::`, so a value needs a space before it.
    pub needs_space: bool,
}

/// What a [`Candidate`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CandidateKind {
    /// A page with a file, by its title.
    Page,
    /// A journal, by its title in the garden's journal title format.
    Journal,
    /// A namespace parent of a page title that has no file of its own, as the first document
    /// that refers to it spells it.
    Namespace,
    /// An alias, as its page writes it.
    Alias,
    /// A page that no file holds and that a link, tag or page-valued property value names,
    /// or a namespace parent of such a name, as the first document that writes it spells it.
    Linked,
    /// A page Logseq makes for a property key, such as `rating` for `rating::`, that no file,
    /// alias or link answers to.
    PropertyPage,
    /// A page Logseq creates in every graph, such as `TODO` or `Contents`, that no file
    /// holds.
    BuiltIn,
    /// A block that writes an `id::`, or one that writes none and gets a new id.
    Block,
    PropertyKey,
    PropertyValue,
    /// A file beneath `assets/`, by its path from that folder.
    AssetFile,
    /// A date after `SCHEDULED: <` or `DEADLINE: <`, written `yyyy-MM-dd EEE`.
    Date,
    /// A block command, which writes an empty block such as `#+BEGIN_QUERY` … `#+END_QUERY`.
    BlockCommand,
    /// A `/` command, which writes text such as `{{query }}` or a link to today's journal.
    SlashCommand,
    /// A query filter name, such as `task` in `{{query (task TODO)}}`.
    QueryFilter,
    /// A query filter's value that is not a page, such as `TODO` or `-7d`.
    QueryValue,
}

/// A day named by its distance from today, as Logseq's `/today`, `/tomorrow` and
/// `/yesterday` commands name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RelativeDay {
    Yesterday,
    Today,
    Tomorrow,
}

impl RelativeDay {
    pub const ALL: [Self; 3] = [Self::Yesterday, Self::Today, Self::Tomorrow];

    /// The word that names the day, in lower case.
    pub fn word(self) -> &'static str {
        match self {
            Self::Yesterday => "yesterday",
            Self::Today => "today",
            Self::Tomorrow => "tomorrow",
        }
    }

    /// The day a word names, without regard to letter case or outer white space.
    pub fn parse(word: &str) -> Option<Self> {
        let word = word.trim();
        Self::ALL
            .into_iter()
            .find(|day| day.word().eq_ignore_ascii_case(word))
    }

    /// The day whose word starts with `typed`, once `typed` holds
    /// [`RELATIVE_DAY_TYPED_CHARS`] characters. Three characters tell the words apart.
    pub fn typed(typed: &str) -> Option<Self> {
        let typed = typed.to_ascii_lowercase();
        (typed.len() >= RELATIVE_DAY_TYPED_CHARS)
            .then(|| {
                Self::ALL
                    .into_iter()
                    .find(|day| day.word().starts_with(&typed))
            })
            .flatten()
    }

    /// The day's date when today is `today`.
    pub fn date(self, today: JournalDate) -> JournalDate {
        let days = match self {
            Self::Yesterday => -1,
            Self::Today => 0,
            Self::Tomorrow => 1,
        };
        JournalDate::from_unix_days(today.unix_days() + days)
    }
}

/// One thing the garden offers at a cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub kind: CandidateKind,
    /// The page name, alias, block text, property key, property value or asset file path.
    pub label: String,
    /// The text that takes the place of [`CompletionContext::replace`].
    pub insert: String,
    /// The text the typed text matches. It differs from the label for a journal offered
    /// because the typed text spells its date in another format or starts the word for its
    /// day.
    pub filter: String,
    /// The day a journal was offered for, when the typed text starts `today`, `tomorrow` or
    /// `yesterday`.
    pub day: Option<RelativeDay>,
    /// The title of the page an alias belongs to or a block is on.
    pub page: Option<String>,
    /// How many lines write a property key or value.
    pub uses: Option<usize>,
    /// For a block that writes no id: the new id the candidate inserts and the line that
    /// writes it on the block.
    pub write_id: Option<BlockIdWrite>,
    /// Where the cursor goes in [`Candidate::insert`], as a byte offset, when not at its end.
    pub cursor: Option<usize>,
    /// Where the cursor goes next in [`Candidate::insert`], as a byte offset, when a client
    /// that takes snippets moves on from [`Candidate::cursor`], such as from a link's URL to
    /// its label.
    pub second_stop: Option<usize>,
    /// For a `/` command that changes the block, such as `/TODO`: the edits to the block or
    /// to its children that go with the candidate. Each range ends at or before the start of
    /// [`CompletionContext::replace`] or starts at or after its end, and no two overlap.
    pub block_edits: Vec<Replacement>,
    /// For a block: every line of it without the properties Logseq hides, the text the
    /// typed words match, which the label shortens to the first line.
    pub block_text: Option<String>,
}

/// The ranked candidates for one context.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Completions {
    pub candidates: Vec<Candidate>,
    /// Whether more typing can bring candidates this list does not hold: the list was cut
    /// at the limit, or it holds page names or planning dates, where a date candidate
    /// appears once the typed text spells a date.
    pub partial: bool,
}

/// How many characters the typed text needs before blocks without an id are offered. With
/// fewer, nearly every block matches.
pub const NEW_ID_TYPED_CHARS: usize = 3;

/// How many characters of `today`, `tomorrow` or `yesterday` the typed text needs before
/// that day's journal is offered.
pub const RELATIVE_DAY_TYPED_CHARS: usize = 3;

/// The longest block text a candidate's label shows, in characters.
const BLOCK_LABEL_CHARS: usize = 120;

/// What is being typed at `offset` in `text`, or `None` in prose.
///
/// The destination of a link to a file in `assets/` wins over the rest. An open `[[` or `((`
/// on the line wins over a tag and a property, and the later of the two wins when both are
/// open.
pub fn completion_context(text: &str, offset: usize) -> Option<CompletionContext> {
    completion_context_with(text, offset, &[])
}

/// What is being typed at `offset` in `text`, as [`completion_context`] reads it, where the
/// value of a key in `comma_separated`, the lower-case keys of the garden's
/// `:property/separated-by-commas`, is a list of page names as a `tags::` value is.
pub fn completion_context_with(
    text: &str,
    offset: usize,
    comma_separated: &[String],
) -> Option<CompletionContext> {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let line_start = text[..offset].rfind('\n').map_or(0, |at| at + 1);
    let line_end = text[offset..]
        .find('\n')
        .map_or(text.len(), |at| offset + at);
    let line = Line {
        offset,
        comma_separated,
        before: &text[line_start..offset],
        after: text[offset..line_end].trim_end_matches('\r'),
    };
    line.planning()
        .or_else(|| line.block_command())
        .or_else(|| line.asset())
        .or_else(|| line.bracket())
        .or_else(|| line.query())
        .or_else(|| line.slash_command())
        .or_else(|| line.tag())
        .or_else(|| line.property(&text[..line_start]))
}

/// The cursor's line, split at the cursor.
struct Line<'a> {
    offset: usize,
    comma_separated: &'a [String],
    before: &'a str,
    after: &'a str,
}

impl Line<'_> {
    fn context(&self, kind: CompletionKind, typed: &str, tail: usize) -> CompletionContext {
        CompletionContext {
            kind,
            typed: typed.to_owned(),
            replace: SourceRange::new(self.offset - typed.len(), self.offset + tail),
            needs_space: false,
        }
    }

    /// The date after `SCHEDULED: <` or `DEADLINE: <` at the start of a line that is not a
    /// bullet. The typed text holds no white space. The replaced range ends with the `>`
    /// after the cursor, or with the date and its weekday when a time or a repeater follows
    /// them.
    fn planning(&self) -> Option<CompletionContext> {
        let body = self.before.trim_start();
        let typed = PLANNING_OPENERS
            .iter()
            .find_map(|opener| body.strip_prefix(opener))?;
        if typed.contains(|c: char| c.is_whitespace() || c == '<' || c == '>') {
            return None;
        }
        let date_end = |text: &str| text.find(char::is_whitespace).unwrap_or(text.len());
        let Some(end) = self
            .after
            .find('>')
            .filter(|end| !self.after[..*end].contains('<'))
        else {
            let tail = date_end(self.after);
            return Some(self.context(CompletionKind::PlanningDate { close: true }, typed, tail));
        };
        let inside = &self.after[..end];
        // The rest of the date, then a weekday name.
        let mut tail = date_end(inside);
        let rest = &inside[tail..];
        let word = rest.trim_start();
        let weekday = date_end(word);
        if !word.is_empty() && word[..weekday].chars().all(char::is_alphabetic) {
            tail += rest.len() - word.len() + weekday;
        }
        let close = inside[tail..].trim().is_empty();
        let tail = if close { end + 1 } else { tail };
        Some(self.context(CompletionKind::PlanningDate { close }, typed, tail))
    }

    /// A `<` that starts the text of a line, after its indent and any `- `, followed by
    /// letters. Nothing but the rest of the word may follow the cursor on the line. The
    /// lines after the first of the block start with the line's indent, and two spaces more
    /// after a bullet, as Logseq writes the lines of a block.
    fn block_command(&self) -> Option<CompletionContext> {
        let indent = &self.before[..self.before.len() - self.before.trim_start().len()];
        let body = &self.before[indent.len()..];
        let (bullet, body) = match body.strip_prefix("- ") {
            Some(rest) => (true, rest),
            None => (false, body),
        };
        let typed = body.strip_prefix('<')?;
        if !typed.chars().all(|c| c.is_ascii_alphabetic()) {
            return None;
        }
        let tail = self
            .after
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(self.after.len());
        if !self.after[tail..].trim().is_empty() {
            return None;
        }
        let indent = if bullet {
            format!("{indent}  ")
        } else {
            indent.to_owned()
        };
        Some(CompletionContext {
            kind: CompletionKind::BlockCommand { indent },
            typed: typed.to_owned(),
            replace: SourceRange::new(self.offset - typed.len() - 1, self.offset + tail),
            needs_space: false,
        })
    }

    /// A `/` that starts the text of a line or follows white space, followed by a letter and
    /// then letters and digits, as in `/h2`. The replaced range starts with the `/` and holds
    /// the rest of the word after the cursor.
    fn slash_command(&self) -> Option<CompletionContext> {
        let at = self.before.rfind('/')?;
        let typed = &self.before[at + 1..];
        if !typed.chars().all(|c| c.is_ascii_alphanumeric())
            || typed.starts_with(|c: char| c.is_ascii_digit())
        {
            return None;
        }
        if !self.before[..at]
            .chars()
            .next_back()
            .is_none_or(char::is_whitespace)
        {
            return None;
        }
        let tail = self
            .after
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(self.after.len());
        Some(CompletionContext {
            kind: CompletionKind::SlashCommand,
            typed: typed.to_owned(),
            replace: SourceRange::new(self.offset - typed.len() - 1, self.offset + tail),
            needs_space: false,
        })
    }

    /// The destination of a link or an image, open after `](`, that Logseq reads as a file
    /// in `assets/`: it holds no `://` and starts with any run of `.` and `/` followed by
    /// `assets/`. White space or a `)` ends a destination.
    fn asset(&self) -> Option<CompletionContext> {
        let ends = |c: char| c.is_whitespace() || c == ')';
        let at = self.before.rfind("](")?;
        let destination = &self.before[at + 2..];
        if destination.contains(ends) || destination.contains("://") {
            return None;
        }
        let typed = destination
            .trim_start_matches(['.', '/'])
            .strip_prefix(ASSETS_DIRECTORY)?
            .strip_prefix('/')?;
        // The rest of the path and the `)` that closes the link.
        let rest = self.after.find(ends).unwrap_or(self.after.len());
        let tail = rest + usize::from(self.after[rest..].starts_with(')'));
        Some(self.context(CompletionKind::AssetFile, typed, tail))
    }

    /// An open `[[` or `((`.
    fn bracket(&self) -> Option<CompletionContext> {
        let open = |open: &str, close: &str| {
            let at = self.before.rfind(open)?;
            (!self.before[at + 2..].contains(close)).then_some(at)
        };
        let link = open("[[", "]]");
        let block = open("((", "))");
        let (at, kind, close, brackets) = match (link, block) {
            (Some(link), Some(block)) if block > link => {
                (block, CompletionKind::BlockReference, "))", ['(', ')'])
            }
            (Some(link), _) => (link, CompletionKind::PageLink, "]]", ['[', ']']),
            (None, Some(block)) => (block, CompletionKind::BlockReference, "))", ['(', ')']),
            (None, None) => return None,
        };
        // The rest of the name and its closing pair, when nothing else opens or closes
        // between the cursor and the pair.
        let tail = self
            .after
            .find(close)
            .filter(|end| !self.after[..*end].contains(brackets))
            .map_or(0, |end| end + close.len());
        Some(self.context(kind, &self.before[at + 2..], tail))
    }

    /// A filter name or a filter's value inside a `{{query` open on the line, as
    /// [`read_query`] reads it. The replaced range holds the rest of the word after the
    /// cursor.
    fn query(&self) -> Option<CompletionContext> {
        let (kind, typed) = read_query(self.before)?;
        // A word that starts with `/` is a `/` command.
        if typed.starts_with('/') {
            return None;
        }
        let tail = self
            .after
            .find(|c: char| !super::query_filters::word_char(c))
            .unwrap_or(self.after.len());
        let kind = match kind {
            CompletionKind::QueryFilter { .. } => {
                // A `)` is written when nothing but the end of the query follows the word.
                let rest = &self.after[tail..];
                CompletionKind::QueryFilter {
                    close: rest.is_empty() || rest.starts_with("}}"),
                }
            }
            other => other,
        };
        Some(self.context(kind, typed, tail))
    }

    /// A `#` that starts a tag, and the text after it.
    fn tag(&self) -> Option<CompletionContext> {
        let at = self.before.rfind('#')?;
        let typed = &self.before[at + 1..];
        let starts_word = self.before[..at]
            .chars()
            .next_back()
            .is_none_or(|before| before.is_whitespace() || before == '(');
        if !starts_word || typed.contains(char::is_whitespace) || typed.starts_with('[') {
            return None;
        }
        let tail = self
            .after
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '/')))
            .unwrap_or(self.after.len());
        Some(self.context(CompletionKind::Tag, typed, tail))
    }

    /// A property key or value. `above` is the text before the cursor's line.
    fn property(&self, above: &str) -> Option<CompletionContext> {
        let indent = self.before.len() - self.before.trim_start().len();
        let body = &self.before[indent..];
        let (bullet, body) = match body.strip_prefix("- ") {
            Some(rest) => (true, rest),
            None => (false, body),
        };
        if let Some((key, rest)) = body.split_once("::") {
            if !valid_key(key) || !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
                return None;
            }
            return Some(self.value(key, rest));
        }
        // A key: nothing but the key so far on a line where Logseq reads properties, and
        // nothing after the cursor but the rest of the key and its `::`.
        if bullet || !(body.is_empty() || valid_key(body)) || !property_line_follows(above) {
            return None;
        }
        let rest_of_key = self
            .after
            .find(|c: char| c.is_whitespace() || c == ':')
            .unwrap_or(self.after.len());
        let after_key = &self.after[rest_of_key..];
        let tail = match after_key.strip_prefix("::") {
            Some(value) => self.after.len() - value.trim_start_matches([' ', '\t']).len(),
            None if after_key.is_empty() => rest_of_key,
            None => return None,
        };
        Some(self.context(CompletionKind::PropertyKey, body, tail))
    }

    /// The value after `key::`, where `rest` is the text between the `::` and the cursor.
    fn value(&self, key: &str, rest: &str) -> CompletionContext {
        let listed = || {
            let key = key.trim().to_lowercase();
            self.comma_separated.contains(&key)
        };
        if !(is_linkable_property(key) || listed()) {
            let typed = rest.trim_start();
            let mut context = self.context(
                CompletionKind::PropertyValue {
                    key: key.to_lowercase(),
                },
                typed,
                self.after.trim_end().len(),
            );
            context.needs_space = rest.is_empty();
            return context;
        }
        // One name of a list separated by commas.
        let commas = [',', '，'];
        let typed = rest.rsplit(commas).next().unwrap_or(rest).trim_start();
        let tail = self.after.find(commas).unwrap_or(self.after.len());
        let mut context = self.context(
            CompletionKind::PropertyListValue {
                key: key.to_lowercase(),
            },
            typed,
            self.after[..tail].trim_end().len(),
        );
        context.needs_space = rest.is_empty();
        context
    }
}

fn valid_key(key: &str) -> bool {
    !key.contains(char::is_whitespace) && !key.contains(':') && valid_property_name(key)
}

/// Whether text in the form `key:: value` is a property line.
pub(super) fn is_property_line(line: &str) -> bool {
    let line = line.trim_start();
    let line = line.strip_prefix("- ").unwrap_or(line);
    line.split_once("::").is_some_and(|(key, rest)| {
        valid_key(key) && (rest.is_empty() || rest.starts_with([' ', '\t']))
    })
}

/// Whether Logseq reads properties on the line after `above`: every line back to the nearest
/// bullet, or to the top of the page, is blank or a property line.
fn property_line_follows(above: &str) -> bool {
    for line in above.lines().rev() {
        let content = line.trim();
        if content == "-" || content.starts_with("- ") {
            return true;
        }
        if !(content.is_empty() || is_property_line(content)) {
            return false;
        }
    }
    true
}

/// A page name that a link, a tag or a `tags::` value can write.
#[derive(Debug, Clone)]
pub(super) struct Name {
    kind: CandidateKind,
    pub(super) name: String,
    /// The name in lower case, which tells names apart.
    pub(super) lower: String,
    page: Option<String>,
}

/// Every page name of the garden as if its open buffers were not in it, and the Logseq search
/// over them, built once and kept until a title, an alias, a property key, the set of open
/// buffers or a name written outside them changes. Typing in a buffer changes the names it
/// writes on each keystroke, and its first keystroke gives a new page its title, so a request
/// adds the titles, aliases and names of the open buffers to this list
/// ([`GardenIndex::buffer_names`]) instead of building it again.
#[derive(Debug, Default)]
pub(super) struct PageNames {
    pub(super) names: Vec<Name>,
    search: PageSearch,
    /// Each name's place in `names`, by the name in lower case.
    places: HashMap<String, usize>,
    /// How many names at the start of `names` are page and journal titles.
    titled: usize,
    /// The open buffers whose names are left out.
    without: BTreeSet<PathBuf>,
}

/// The names the open buffers add to [`PageNames`] for one request.
#[derive(Debug, Default)]
pub(super) struct BufferNames {
    /// Each name, numbered after the names of [`PageNames`].
    pub(super) names: Vec<Name>,
    /// The places in [`PageNames::names`] of the names a buffer's name takes the place of,
    /// such as a link-only name that a buffer's title now answers to.
    pub(super) hidden: HashSet<usize>,
}

impl BufferNames {
    /// Each name of `cached` that is not hidden, then each added name.
    pub(super) fn with<'a>(&'a self, cached: &'a PageNames) -> impl Iterator<Item = &'a Name> {
        cached
            .names
            .iter()
            .enumerate()
            .filter(|(at, _)| !self.hidden.contains(at))
            .map(|(_, name)| name)
            .chain(&self.names)
    }

    /// The place of the name `lower`, numbered as [`Self::names`] is.
    fn place(&self, cached: &PageNames, lower: &str) -> Option<usize> {
        match self.names.iter().position(|name| name.lower == lower) {
            Some(at) => Some(cached.names.len() + at),
            None => cached
                .places
                .get(lower)
                .copied()
                .filter(|at| !self.hidden.contains(at)),
        }
    }
}

/// Which of two names with the same letters [`GardenIndex::find_page_names`] keeps: the
/// lower rank.
fn rank(kind: CandidateKind) -> u8 {
    match kind {
        CandidateKind::Page | CandidateKind::Journal => 0,
        CandidateKind::Alias => 1,
        CandidateKind::Namespace => 2,
        CandidateKind::BuiltIn => 3,
        CandidateKind::Linked => 4,
        _ => 5,
    }
}

/// How many [`PageNames`] lists the cache keeps, one for each set of open buffers that
/// asked for names most recently. Editors that share a server ask with their own open
/// buffers, and editors with the same buffers open share one list.
const PAGE_NAME_LISTS: usize = 4;

/// The last [`PageNames`] lists, newest first, which the index clears when the names they
/// hold may change.
#[derive(Debug, Default)]
pub(super) struct PageNamesCache(Mutex<Vec<Arc<PageNames>>>);

impl PageNamesCache {
    pub(super) fn clear(&self) {
        *self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Vec::new();
    }
}

impl PartialEq for PageNamesCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Compare two scores, the higher first.
pub(super) fn higher(a: f64, b: f64) -> Ordering {
    b.partial_cmp(&a).unwrap_or(Ordering::Equal)
}

/// How well a lower-case name matches the typed text: 0 for the same text, 1 for a name
/// that starts with it and 2 for another fuzzy match, with the fuzzy score. `None` when the
/// name does not match. Every name matches empty text equally.
pub(super) fn matched(query: &str, name: &str) -> Option<(u8, f64)> {
    if query.is_empty() {
        return Some((2, 1.0));
    }
    let score = fuzzy_score(query, name);
    let bucket = if name == query {
        0
    } else if name.starts_with(query) {
        1
    } else {
        2
    };
    (score > 0.0).then_some((bucket, score))
}

/// Whether Logseq reads `#name` as one tag that names `name`.
fn bare_tag(name: &str) -> bool {
    match lsdoc::inline(&format!("#{name}"), "markdown").as_slice() {
        [Inline::Tag { children, .. }] => tag_page_name(children) == name,
        _ => false,
    }
}

impl GardenIndex {
    /// The candidates for a context, best first, and at most `limit` of them.
    pub fn completions(&self, context: &CompletionContext, limit: usize) -> Completions {
        self.completions_in(None, None, None, context, limit)
    }

    /// The candidates for a context typed in the document at `path` at the local time `now`.
    /// The block that holds the cursor and every block above it are left out of the `((`
    /// menu, as Logseq leaves them out of its block search. With a `now`, a page name
    /// that starts `today`, `tomorrow` or `yesterday` offers that day's journal, and the `/`
    /// commands include the days and the time. With `text`, the text the context was read
    /// from, the `/` commands include those that change the block, such as `/TODO`.
    pub fn completions_in(
        &self,
        path: Option<&Path>,
        now: Option<ClockTime>,
        text: Option<&str>,
        context: &CompletionContext,
        limit: usize,
    ) -> Completions {
        self.completions_for(&self.buffers, path, now, text, context, limit)
    }

    /// The candidates [`Self::completions_in`] gives, for an editor whose open buffers are
    /// `open`: page names leave out the names those buffers write, and not the names that
    /// another editor's buffers write.
    pub fn completions_for(
        &self,
        open: &BTreeSet<PathBuf>,
        path: Option<&Path>,
        now: Option<ClockTime>,
        text: Option<&str>,
        context: &CompletionContext,
        limit: usize,
    ) -> Completions {
        let today = now.map(ClockTime::date);
        let (mut candidates, pages) = match &context.kind {
            CompletionKind::PageLink | CompletionKind::Tag => (
                self.page_candidates(
                    open,
                    path.map(|path| (path, &context.replace)),
                    context,
                    today,
                    limit,
                ),
                true,
            ),
            CompletionKind::BlockReference => (
                self.block_candidates(
                    &context.typed,
                    limit + 1,
                    path.map(|path| (path, context.replace.start)),
                ),
                false,
            ),
            CompletionKind::PropertyKey => (self.key_candidates(&context.typed), false),
            CompletionKind::AssetFile => (
                self.asset_candidates(&context.typed, limit.saturating_add(1)),
                false,
            ),
            CompletionKind::PropertyValue { key } => (self.value_candidates(key, context), false),
            CompletionKind::PropertyListValue { key } => {
                (self.list_value_candidates(key, context), false)
            }
            CompletionKind::PlanningDate { close } => {
                (date_candidates(&context.typed, today, *close), true)
            }
            CompletionKind::BlockCommand { indent } => {
                (block_command_candidates(&context.typed, indent), false)
            }
            CompletionKind::QueryFilter { close } => {
                (filter_candidates(&context.typed, *close), false)
            }
            CompletionKind::QueryValue { filter, args } => self.query_value_candidates(
                open,
                path.map(|path| (path, &context.replace)),
                today,
                context,
                filter,
                args,
                limit,
            ),
            CompletionKind::SlashCommand => (
                self.slash_command_candidates(
                    &context.typed,
                    now,
                    text.map(|text| (text, context.replace)),
                    path.and_then(|path| self.document(path)?.title.as_deref()),
                ),
                false,
            ),
        };
        let partial = pages || candidates.len() > limit;
        candidates.truncate(limit);
        Completions {
            candidates,
            partial,
        }
    }

    /// Build the page name list and its search index, so the next completion request finds them
    /// ready. Call it after a buffer opens or closes, when the next keystroke would
    /// otherwise wait for them.
    pub fn build_page_names(&self) {
        self.page_names();
    }

    /// Build the page name list for an editor whose open buffers are `open`, as
    /// [`Self::build_page_names`] builds it for every open buffer.
    pub fn build_page_names_for(&self, open: &BTreeSet<PathBuf>) {
        self.page_names_without(open);
    }

    /// The spelling Logseq keeps for the page `name` finds, as completion offers it, such as
    /// `Someday` for `someday` when a block links `[[Someday]]`, or the spelling Logseq gives a
    /// namespace parent with no file. `None` when no page has the name. Names that only an open
    /// buffer writes are left out.
    pub fn kept_page_name(&self, name: &str) -> Option<String> {
        let names = self.page_names();
        let at = *names.places.get(&crate::page_names::lookup_key(name))?;
        Some(names.names.get(at)?.name.clone())
    }

    /// The page names and their search, from the cache when no name changed since the last
    /// request.
    pub(super) fn page_names(&self) -> Arc<PageNames> {
        self.page_names_without(&self.buffers)
    }

    /// The page names as if the documents `without` were not in the garden, from the cache
    /// when no name changed since a request with the same `without`.
    pub(super) fn page_names_without(&self, without: &BTreeSet<PathBuf>) -> Arc<PageNames> {
        let mut cached = self
            .page_names
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(at) = cached.iter().position(|names| names.without == *without) {
            let names = cached.remove(at);
            cached.insert(0, Arc::clone(&names));
            return names;
        }
        let names = self.find_page_names(without);
        let search = PageSearch::new(names.iter().map(|name| name.name.as_str()));
        let places = names
            .iter()
            .enumerate()
            .map(|(at, name)| (name.lower.clone(), at))
            .collect();
        let titled = names
            .iter()
            .take_while(|name| matches!(name.kind, CandidateKind::Page | CandidateKind::Journal))
            .count();
        let found = Arc::new(PageNames {
            titled,
            names,
            search,
            places,
            without: without.clone(),
        });
        cached.insert(0, Arc::clone(&found));
        cached.truncate(PAGE_NAME_LISTS);
        found
    }

    /// Every title, alias and namespace parent, then every page that only links, tags and
    /// page-valued property values name, one per name, as if the documents `without` were not
    /// in the garden.
    fn find_page_names(&self, without: &BTreeSet<PathBuf>) -> Vec<Name> {
        let mut names = Vec::new();
        let mut seen = BTreeSet::new();
        let documents = || {
            self.documents
                .iter()
                .filter(|(path, _)| !without.contains(*path))
                .map(|(_, document)| document)
        };
        for document in documents() {
            let Some(title) = &document.title else {
                continue;
            };
            let lower = title.to_lowercase();
            if seen.insert(lower.clone()) {
                names.push(Name {
                    kind: match document.journal {
                        Some(_) => CandidateKind::Journal,
                        None => CandidateKind::Page,
                    },
                    name: title.clone(),
                    lower,
                    page: None,
                });
            }
        }
        // A title takes a name before an alias or a namespace parent does.
        let titled = names.len();
        for document in documents() {
            let Some(title) = &document.title else {
                continue;
            };
            if !document.aliases.is_empty() {
                for alias in page_alias_spellings(&document.document, title) {
                    let lower = alias.to_lowercase();
                    if !seen.contains(&lower) {
                        names.push(Name {
                            kind: CandidateKind::Alias,
                            name: alias,
                            lower,
                            page: Some(title.clone()),
                        });
                    }
                }
            }
        }
        seen.extend(names[titled..].iter().map(|name| name.lower.clone()));
        for at in 0..titled {
            let title = names[at].name.clone();
            let mut parent = title.as_str();
            while let Some((before, _)) = parent.rsplit_once('/') {
                parent = before;
                if parent.trim().is_empty() || !seen.insert(parent.to_lowercase()) {
                    continue;
                }
                // The kept spelling can differ from the title's in Unicode normalization.
                let name = self.parent_spelling(parent, without);
                let lower = name.to_lowercase();
                if !seen.insert(lower.clone()) && lower != parent.to_lowercase() {
                    continue;
                }
                names.push(Name {
                    kind: CandidateKind::Namespace,
                    name,
                    lower,
                    page: None,
                });
            }
        }
        // Logseq creates these pages in every graph and offers them in its `[[` menu, in its
        // own spelling, before anything links to them.
        for title in crate::page_names::built_in_page_titles() {
            let lower = title.to_lowercase();
            if seen.insert(lower.clone()) {
                names.push(Name {
                    kind: CandidateKind::BuiltIn,
                    name: (*title).to_owned(),
                    lower,
                    page: None,
                });
            }
        }
        for page in self.link_only_pages_without(without).iter() {
            let lower = page.name.to_lowercase();
            if !seen.insert(lower.clone()) {
                continue;
            }
            names.push(Name {
                kind: match page.journal {
                    Some(_) => CandidateKind::Journal,
                    None => CandidateKind::Linked,
                },
                name: page.name.clone(),
                lower,
                page: None,
            });
        }
        for name in self.property_key_pages_without(without) {
            let lower = name.to_lowercase();
            if seen.insert(lower.clone()) {
                names.push(Name {
                    kind: CandidateKind::PropertyPage,
                    name,
                    lower,
                    page: None,
                });
            }
        }
        names
    }

    /// The names the open buffers add to `cached`, which leaves them out: their titles,
    /// aliases and namespace parents, then the link-only names only they write, but not those
    /// in `left_out`. A buffer's name takes the place of a name of `cached` with the same
    /// letters when [`Self::find_page_names`] would have kept the buffer's.
    pub(super) fn buffer_names(
        &self,
        open: &BTreeSet<PathBuf>,
        cached: &PageNames,
        left_out: &BTreeSet<String>,
    ) -> BufferNames {
        let mut added = BufferNames::default();
        let mut seen = BTreeSet::new();
        let mut offer = |added: &mut BufferNames, mut kind, name: String, page: Option<String>| {
            let lower = name.to_lowercase();
            if !seen.insert(lower.clone()) {
                return;
            }
            if let Some(&at) = cached.places.get(&lower) {
                let held = &cached.names[at];
                // A journal after the titles is one that only links name.
                let cached_rank = match held.kind {
                    CandidateKind::Journal if at >= cached.titled => rank(CandidateKind::Linked),
                    other => rank(other),
                };
                if cached_rank <= rank(kind) {
                    // A buffer can respell a title's namespace parent, which `cached` spells
                    // without the buffers.
                    let respelled = held.kind == CandidateKind::Namespace
                        && held.name != name
                        && matches!(kind, CandidateKind::Namespace | CandidateKind::Linked);
                    if !respelled {
                        return;
                    }
                    kind = CandidateKind::Namespace;
                }
                added.hidden.insert(at);
            }
            added.names.push(Name {
                kind,
                name,
                lower,
                page,
            });
        };
        let documents: Vec<&super::IndexedDocument> = open
            .iter()
            .filter_map(|path| self.documents.get(path))
            .collect();
        let titled = || {
            documents
                .iter()
                .filter_map(|document| Some((*document, document.title.as_ref()?)))
        };
        for (document, title) in titled() {
            let kind = match document.journal {
                Some(_) => CandidateKind::Journal,
                None => CandidateKind::Page,
            };
            offer(&mut added, kind, title.clone(), None);
        }
        for (document, title) in titled().filter(|(document, _)| !document.aliases.is_empty()) {
            for alias in page_alias_spellings(&document.document, title) {
                offer(
                    &mut added,
                    CandidateKind::Alias,
                    alias,
                    Some(title.to_string()),
                );
            }
        }
        for (_, title) in titled() {
            let mut parent = title.as_str();
            while let Some((before, _)) = parent.rsplit_once('/') {
                parent = before;
                if !parent.trim().is_empty() {
                    offer(
                        &mut added,
                        CandidateKind::Namespace,
                        self.parent_spelling(parent, &BTreeSet::new()),
                        None,
                    );
                }
            }
        }
        let keys: BTreeSet<&str> = documents
            .iter()
            .flat_map(|document| document.page_spellings.keys())
            .collect();
        let links = keys
            .into_iter()
            .filter_map(|key| self.page_links.get_key_value(key))
            .map(|(key, _)| key);
        for (_, name) in self.written_names_in(links, &BTreeSet::new()) {
            match self.page_id(&name) {
                PageId::Journal(date) => {
                    offer(
                        &mut added,
                        CandidateKind::Journal,
                        self.journal_title(date),
                        None,
                    );
                }
                PageId::Name(_) if !left_out.contains(&lookup_key(&name)) => {
                    offer(&mut added, CandidateKind::Linked, name, None);
                }
                _ => {}
            }
        }
        added
    }

    /// Page names for a link, a tag or a `tags::` value: the pages Logseq 0.10.15's `[[`
    /// menu lists for the typed text, in its order ([`crate::page_search`]), after the
    /// journal the typed text names by date or by day. `typed_at` is the document and range
    /// of the name being typed, whose own spelling is left out unless something else writes
    /// it, and whose page Logseq leaves out of the menu.
    pub(super) fn page_candidates(
        &self,
        open: &BTreeSet<PathBuf>,
        typed_at: Option<(&Path, &SourceRange)>,
        context: &CompletionContext,
        today: Option<JournalDate>,
        limit: usize,
    ) -> Vec<Candidate> {
        let typed = context.typed.as_str();
        let page_names = self.page_names_without(open);
        // A name only the typed text writes is not a page yet.
        let typed_only = typed_at
            .map(|(path, range)| self.written_only_at(path, range))
            .unwrap_or_default();
        let added = self.buffer_names(open, &page_names, &typed_only);
        let name_at = |at: usize| -> &Name {
            page_names
                .names
                .get(at)
                .unwrap_or_else(|| &added.names[at - page_names.names.len()])
        };

        // The journal whose date the typed text spells or whose day it names, in the
        // garden's title format.
        let day = today.and_then(|today| Some((RelativeDay::typed(typed)?, today)));
        let dated = match day {
            Some((day, today)) => Some(day.date(today)),
            None => (!has_outer_space(typed))
                .then(|| parse_journal_reference(typed, &self.journal_formats))
                .flatten(),
        }
        .map(|date| self.journal_title(date));
        let day = day.map(|(day, _)| day);
        let dated = dated.map(|title| {
            let lower = title.to_lowercase();
            let known = added.place(&page_names, &lower).map(name_at);
            match known {
                Some(name) => name.clone(),
                None => Name {
                    kind: CandidateKind::Journal,
                    name: title,
                    lower,
                    page: None,
                },
            }
        });

        // Logseq leaves the page being edited out of the menu, so a page cannot link to
        // itself ([`get-matched-pages`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1642-L1653)).
        let editing = typed_at
            .and_then(|(path, _)| self.document(path)?.title.as_deref())
            .map(page_search::page_name_key);
        let more = PageSearch::new(added.names.iter().map(|name| name.name.as_str()));
        let found: Vec<usize> = page_names
            .search
            .search_with(&more, typed, page_search::LIMIT, |at| {
                added.hidden.contains(&at)
            })
            .into_iter()
            .filter(|at| {
                let name = name_at(*at);
                dated.as_ref().is_none_or(|dated| dated.lower != name.lower)
                    && editing
                        .as_ref()
                        .is_none_or(|editing| *editing != page_search::page_name_key(&name.name))
            })
            .collect();
        let mut ordered = menu_order(found, |at| name_at(at).name.as_str(), typed);
        // Logseq's menu also lists the typed text, which is the page itself when a page has
        // that name, even when its search left the page out, as it does for `19/9/4` or `)`.
        if let Some(place) = typed_row_place(&ordered, |at| name_at(at).name.as_str(), typed) {
            let lower = typed.trim().to_lowercase();
            // Logseq names a page in NFC without one `/` at each end, as `page_name_key` does.
            let key = page_search::page_name_key(typed.trim());
            let typed_page = [&lower, &key]
                .into_iter()
                .find_map(|wanted| added.place(&page_names, wanted));
            if let Some(at) = typed_page
                && dated
                    .as_ref()
                    .is_none_or(|dated| dated.lower != name_at(at).lower)
                && editing
                    .as_ref()
                    .is_none_or(|editing| *editing != page_search::page_name_key(&name_at(at).name))
            {
                ordered.insert(place, at);
            }
        }

        let candidate = |name: &Name, filter: String, day: Option<RelativeDay>| {
            let insert = match context.kind {
                CompletionKind::Tag if bare_tag(&name.name) => name.name.clone(),
                CompletionKind::Tag => format!("[[{}]]", name.name),
                _ => format!("{}]]", name.name),
            };
            Candidate {
                kind: name.kind,
                label: name.name.clone(),
                insert,
                filter,
                day,
                page: name.page.clone(),
                uses: None,
                write_id: None,
                cursor: None,
                block_edits: Vec::new(),
                block_text: None,
                second_stop: None,
            }
        };
        dated
            .iter()
            .map(|name| candidate(name, typed.to_owned(), day))
            .chain(
                ordered
                    .into_iter()
                    .map(|at| candidate(name_at(at), name_at(at).name.clone(), None)),
            )
            // One more than the limit, so the caller sees that the list was cut.
            .take(limit.saturating_add(1))
            .collect()
    }

    /// Every block that writes an id and whose text, on any of its lines, holds each typed
    /// word, punctuation and the properties Logseq hides left out, and, once the typed text
    /// holds [`NEW_ID_TYPED_CHARS`] characters, every such block that writes none. The
    /// block that holds `cursor` and its parent blocks are left out.
    /// Only the best `keep` become candidates: a common word matches tens of thousands of
    /// blocks, so the text, page and new id are made for those alone.
    fn block_candidates(
        &self,
        typed: &str,
        keep: usize,
        cursor: Option<(&Path, usize)>,
    ) -> Vec<Candidate> {
        /// A matched block: its score, its document and bullet, and the id it writes.
        struct Found<'a> {
            score: f64,
            document: &'a super::IndexedDocument,
            start: usize,
            id: Option<&'a str>,
        }
        let search = BlockQuery::new(typed);
        let query = &search.query;
        let matches = |searched: &str| search.matches(searched);
        let score = |searched: &str| search.score(searched);
        // The block that holds the cursor and every block above it, as Logseq's
        // `get-matched-blocks` (`frontend/handler/editor.cljs`) leaves them out, so a block
        // never refers to itself or to a block that holds it.
        let held: BTreeSet<usize> = cursor
            .and_then(|(path, offset)| {
                let document = self.documents.get(path)?;
                let at = document
                    .bullets
                    .partition_point(|bullet| bullet.start <= offset);
                let current = document.bullets.get(at.checked_sub(1)?)?;
                Some(
                    std::iter::successors(Some(current), |bullet| {
                        bullet_at(document, bullet.parent?)
                    })
                    .map(|bullet| bullet.start)
                    .collect(),
                )
            })
            .unwrap_or_default();
        let is_held = |document: &super::IndexedDocument, start: usize| {
            held.contains(&start) && cursor.is_some_and(|(path, _)| path == document.path())
        };
        let mut found: Vec<Found<'_>> = Vec::new();
        for id in self.block_ids.keys() {
            let Some(location) = self.block(id) else {
                continue;
            };
            let start = location.site.block_start;
            let Some(bullet) = bullet_at(location.document, start) else {
                continue;
            };
            if matches(&bullet.searched) && !is_held(location.document, start) {
                found.push(Found {
                    score: score(&bullet.searched),
                    document: location.document,
                    start,
                    id: Some(id),
                });
            }
        }
        if query.chars().filter(|c| !c.is_whitespace()).count() >= NEW_ID_TYPED_CHARS {
            for document in self.documents() {
                let skipped: BTreeSet<usize> = document
                    .block_ids
                    .iter()
                    .map(|site| site.block_start)
                    .collect();
                for bullet in &document.bullets {
                    if bullet.searched.is_empty()
                        || !matches(&bullet.searched)
                        || skipped.contains(&bullet.start)
                        || is_held(document, bullet.start)
                    {
                        continue;
                    }
                    found.push(Found {
                        score: score(&bullet.searched),
                        document,
                        start: bullet.start,
                        id: None,
                    });
                }
            }
        }
        let page_of = |document: &super::IndexedDocument| -> String {
            match &document.title {
                Some(title) => title.clone(),
                None => document.path().to_string_lossy().into_owned(),
            }
        };
        // Best score first; then a block that writes an id; then by page and source order.
        let order = |a: &Found<'_>, b: &Found<'_>| {
            higher(a.score, b.score)
                .then_with(|| a.id.is_none().cmp(&b.id.is_none()))
                .then_with(|| a.document.title.cmp(&b.document.title))
                .then_with(|| a.document.path().cmp(b.document.path()))
                .then_with(|| a.start.cmp(&b.start))
                .then_with(|| a.id.cmp(&b.id))
        };
        if found.len() > keep && keep > 0 {
            found.select_nth_unstable_by(keep - 1, order);
            found.truncate(keep);
        }
        found.sort_by(order);
        found
            .into_iter()
            .filter_map(|block| {
                let source = block.document.source();
                let text = block_text(source, block.start);
                let whole = self.shown_block_text(block.document, block.start);
                let (id, write_id) = match block.id {
                    Some(id) => (id.to_owned(), None),
                    None => {
                        let id = new_block_id();
                        let (insert_at, line) =
                            id_line_edit(block.document.source(), block.start, &text, &id).ok()?;
                        let write = BlockIdWrite {
                            path: block.document.path().to_path_buf(),
                            block_start: block.start,
                            first_line: text.clone(),
                            id: id.clone(),
                            insert_at,
                            text: line,
                        };
                        (id, Some(write))
                    }
                };
                let label = match text.char_indices().nth(BLOCK_LABEL_CHARS) {
                    Some((end, _)) => format!("{}…", &text[..end]),
                    None if text.is_empty() => id.clone(),
                    None => text.clone(),
                };
                Some(Candidate {
                    kind: CandidateKind::Block,
                    label,
                    insert: format!("{id}))"),
                    filter: text,
                    day: None,
                    page: Some(page_of(block.document)),
                    uses: None,
                    write_id,
                    cursor: None,
                    block_edits: Vec::new(),
                    block_text: Some(whole),
                    second_stop: None,
                })
            })
            .collect()
    }

    /// The property keys the garden writes, without the hidden ones.
    pub(super) fn key_candidates(&self, typed: &str) -> Vec<Candidate> {
        let query = typed.to_lowercase();
        let hidden = &self.settings.hidden_properties;
        let keys = self.property_keys().filter(|(key, count)| {
            // A key written once and equal to the typed text is the line being typed.
            !(is_hidden_property(key)
                || hidden.iter().any(|hidden| hidden == key)
                || (*key == query && *count == 1))
        });
        counted(keys, typed, CandidateKind::PropertyKey, |key| {
            format!("{key}:: ")
        })
    }

    /// The values the garden writes for a key.
    fn value_candidates(&self, key: &str, context: &CompletionContext) -> Vec<Candidate> {
        let typed = context.typed.trim();
        let space = if context.needs_space { " " } else { "" };
        let values = self
            .property_values(key)
            .filter(|(value, count)| !(value.is_empty() || (*value == typed && *count == 1)));
        counted(values, typed, CandidateKind::PropertyValue, |value| {
            format!("{space}{value}")
        })
    }

    /// The names the garden writes in the values of a key whose value is a list of page
    /// names, split as Logseq's `get-property-values` splits them. When a value names one
    /// page or none, this lists the whole value. When a value names several pages, this lists
    /// each name on its own, as `[[name]]` or `#name` when the value writes it that way.
    fn list_value_candidates(&self, key: &str, context: &CompletionContext) -> Vec<Candidate> {
        let typed = context.typed.trim();
        let space = if context.needs_space { " " } else { "" };
        let mut counts: HashMap<String, usize> = HashMap::new();
        for (value, count) in self.property_values(key) {
            for entry in list_entries(value) {
                *counts.entry(entry).or_default() += count;
            }
        }
        let values = counts
            .iter()
            .map(|(value, count)| (value.as_str(), *count))
            .filter(|(value, count)| !(value.is_empty() || (*value == typed && *count == 1)));
        counted(values, typed, CandidateKind::PropertyValue, |value| {
            format!("{space}{value}")
        })
    }
}

/// The entries Logseq's value menu lists for one written value of a list key.
pub(super) fn list_entries(value: &str) -> Vec<String> {
    let value = value.trim();
    let names = linkable_property_names(value);
    if names.len() <= 1 {
        return vec![value.to_owned()];
    }
    names
        .into_iter()
        .map(|name| {
            let link = format!("[[{name}]]");
            let tag = format!("#{name}");
            if value.contains(&link) {
                link
            } else if value.contains(&tag) {
                tag
            } else {
                name
            }
        })
        .collect()
}

/// Rank counted texts as Logseq 0.10.15's property menus do. `property-search` and
/// `property-value-search` (`frontend/search.cljs`) clean the typed text with `clean-str` and
/// list every text, sorted, when nothing is left. Otherwise `fuzzy-search` normalizes the
/// query and each text with `search-normalize`, scores them, drops zeros and sorts by score,
/// the highest first. Its sort is stable, so equal scores stay in sorted order. Logseq sorts
/// strings and keywords by UTF-16 code unit.
pub(super) fn counted<'a>(
    texts: impl Iterator<Item = (&'a str, usize)>,
    typed: &str,
    kind: CandidateKind,
    insert: impl Fn(&str) -> String,
) -> Vec<Candidate> {
    let mut found: Vec<(&str, usize)> = texts.collect();
    found.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
    let cleaned = clean_str(typed);
    if !cleaned.trim().is_empty() {
        let query = String::from_utf16_lossy(&search_normalize(&cleaned));
        let mut scored: Vec<(f64, &str, usize)> = found
            .into_iter()
            .map(|(text, count)| {
                let text_normalized = String::from_utf16_lossy(&search_normalize(text));
                (fuzzy_score(&query, &text_normalized), text, count)
            })
            .filter(|(score, _, _)| *score > 0.0)
            .collect();
        scored.sort_by(|a, b| higher(a.0, b.0));
        found = scored
            .into_iter()
            .map(|(_, text, count)| (text, count))
            .collect();
    }
    found
        .into_iter()
        .map(|(text, count)| Candidate {
            kind,
            label: text.to_owned(),
            insert: insert(text),
            filter: text.to_owned(),
            day: None,
            page: None,
            uses: Some(count),
            write_id: None,
            cursor: None,
            block_edits: Vec::new(),
            block_text: None,
            second_stop: None,
        })
        .collect()
}

/// Logseq's `clean-str`: lower case without spaces, brackets, slashes, underscores and
/// parentheses.
fn clean_str(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| !"[ \\/_]()".contains(*c))
        .collect()
}

/// The first line of the block that starts at `block_start`, without its indentation and
/// bullet.
pub(super) fn block_text(source: &str, block_start: usize) -> String {
    let line = source
        .get(block_start..)
        .and_then(|rest| rest.lines().next())
        .unwrap_or_default()
        .trim();
    let line = line.strip_prefix('-').map_or(line, str::trim_start);
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl GardenIndex {
    /// Every line of the block of `document` that starts at `start`, as Logseq's `((` menu
    /// and search box show it: without the dash and the properties Logseq hides.
    pub(super) fn shown_block_text(
        &self,
        document: &super::IndexedDocument,
        start: usize,
    ) -> String {
        let source = document.source();
        let hidden: Vec<usize> = document
            .properties
            .iter()
            .filter(|line| {
                line.block_start == start
                    && hides_property(&self.settings.hidden_properties, &line.key)
            })
            .map(|line| line.key_range.start)
            .collect();
        let end = bullet_at(document, start).map_or(source.len(), |b| b.end);
        block_lines(source, start, end, &hidden).join("\n")
    }
}

/// The words typed into a block search, matched as Logseq 0.10.15's `((` menu matches them.
pub(super) struct BlockQuery {
    /// The typed text, normalized for search.
    pub(super) query: String,
    /// The typed words without punctuation: `apt, pacman,` finds `[[apt]], [[pacman]]`,
    /// where a comma never follows `apt`.
    words: Vec<String>,
}

impl BlockQuery {
    pub(super) fn new(typed: &str) -> Self {
        let query = normalize(typed);
        let words = crate::search::words(&query).map(str::to_owned).collect();
        Self { query, words }
    }

    /// Whether the typed text holds no word, such as `#` or `[[` alone.
    pub(super) fn has_no_words(&self) -> bool {
        self.words.is_empty()
    }

    /// Whether a block's [`super::Bullet::searched`] text holds every typed word.
    pub(super) fn matches(&self, searched: &str) -> bool {
        self.words
            .iter()
            .all(|word| searched.contains(word.as_str()))
    }

    /// How well a block's searched text matches, higher first; 0 for empty typed text.
    pub(super) fn score(&self, searched: &str) -> f64 {
        if self.query.is_empty() {
            0.0
        } else {
            fuzzy_score(&self.query, searched)
        }
    }
}

/// The bullet of `document` that starts at `start`.
pub(super) fn bullet_at(document: &super::IndexedDocument, start: usize) -> Option<&super::Bullet> {
    let at = document
        .bullets
        .binary_search_by_key(&start, |bullet| bullet.start)
        .ok()?;
    document.bullets.get(at)
}

/// Whether Logseq 0.10.15 leaves a block property out of the text its `((` menu searches:
/// one of its hidden built-in keys, a card scheduling key or a key of the graph's
/// `:block-hidden-properties`, `hidden`. `remove-built-in-properties`
/// (`frontend/util/property.cljs`) takes these keys out of a block's content before
/// `block->index` (`frontend/search/db.cljs`) indexes it.
pub(super) fn hides_property(hidden: &[String], key: &str) -> bool {
    crate::page_properties::is_hidden_block_property(key)
        || hidden
            .iter()
            .any(|hidden| hidden.eq_ignore_ascii_case(key.trim()))
}

/// The lines of the block from `start` to `end` of `source`, as Logseq's `((` menu searches
/// and shows them: without the block's indentation and dash, without the property lines whose
/// key starts at one of the offsets in `hidden`, which are in source order, and without
/// blank lines at either end.
pub(super) fn block_lines<'a>(
    source: &'a str,
    start: usize,
    end: usize,
    hidden: &[usize],
) -> Vec<&'a str> {
    let Some(text) = source.get(start..end) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    let mut indent = 0;
    let mut line_start = start;
    for (at, line) in text.split_inclusive('\n').enumerate() {
        let line_end = line_start + line.len();
        let skipped = {
            let first = hidden.partition_point(|&offset| offset < line_start);
            hidden.get(first).is_some_and(|&offset| offset < line_end)
        };
        line_start = line_end;
        let line = line.trim_end_matches(['\n', '\r']);
        let space = line.len() - line.trim_start_matches([' ', '\t']).len();
        let kept = if at == 0 {
            indent = space;
            let line = &line[space..];
            let line = line.strip_prefix('-').unwrap_or(line);
            line.strip_prefix(' ').unwrap_or(line)
        } else {
            // A later line is indented two spaces past the dash.
            &line[space.min(indent + 2)..]
        };
        if !skipped {
            lines.push(kept);
        }
    }
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    while lines.first().is_some_and(|line| line.trim().is_empty()) {
        lines.remove(0);
    }
    lines
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

    use super::*;

    const APPLE: &str = "66f1a2b0-0000-4000-8000-000000000001";
    const PEAR: &str = "66f1a2b0-0000-4000-8000-000000000003";

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Garden(PathBuf);

    impl Drop for Garden {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn garden(extra: &[(&str, &str)]) -> (Garden, GardenIndex) {
        let root = std::env::temp_dir().join(format!(
            "lsg-completion-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, AtomicOrdering::Relaxed)
        ));
        let apple = format!(
            "alias:: Malus, [[Pomme]]\ntags:: [[Fruit]], sweet\n\n- An apple is red or green.\n  id:: {APPLE}\n  colour:: red\n  card-last-score:: 5\n  secret:: yes\n"
        );
        let pear = format!("alias:: Pyrus\n\n- A pear ripens after picking.\n  id:: {PEAR}\n");
        let mut files = vec![
            (
                "logseq/config.edn",
                "{:file/name-format :triple-lowbar\n :journal/page-title-format \"MMM do, yyyy\"\n :block-hidden-properties #{:secret}}\n",
            ),
            ("pages/Fruit.md", "type:: [[Category]]\n\n- Fruit\n"),
            ("pages/Fruit___Apple.md", apple.as_str()),
            ("pages/Fruit___Pear.md", pear.as_str()),
            ("pages/Tools___Editor___Neovim.md", "- An editor\n"),
            ("pages/multi word.md", "- Two words\n"),
            (
                "pages/Recipes.md",
                "type:: [[Category]]\n\n- Cake\n  type:: recipe\n- Tart\n  type:: recipe\n- Jam\n  type:: preserve\n",
            ),
            ("journals/2026_01_02.md", "- Baked\n"),
        ];
        files.extend_from_slice(extra);
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let index = GardenIndex::load(&root).unwrap();
        (Garden(root), index)
    }

    /// The context with the cursor at `|` in `text`.
    fn at(text: &str) -> Option<CompletionContext> {
        let offset = text.find('|').unwrap();
        completion_context(&text.replace('|', ""), offset)
    }

    /// The kind, typed text and replaced text with the cursor at `|`.
    fn read(text: &str) -> (CompletionKind, String, String) {
        let context = at(text).unwrap_or_else(|| panic!("no context in {text:?}"));
        let replaced = context.replace.text(&text.replace('|', "")).to_owned();
        (context.kind, context.typed, replaced)
    }

    fn entry(
        kind: CompletionKind,
        typed: &str,
        replaced: &str,
    ) -> (CompletionKind, String, String) {
        (kind, typed.to_owned(), replaced.to_owned())
    }

    fn labels(completions: &Completions) -> Vec<&str> {
        completions
            .candidates
            .iter()
            .map(|candidate| candidate.label.as_str())
            .collect()
    }

    fn complete(index: &GardenIndex, text: &str) -> Completions {
        index.completions(&at(text).unwrap(), 100)
    }

    fn candidate<'a>(completions: &'a Completions, label: &str) -> &'a Candidate {
        completions
            .candidates
            .iter()
            .find(|candidate| candidate.label == label)
            .unwrap_or_else(|| panic!("no {label} in {:?}", labels(completions)))
    }

    #[test]
    fn reads_links_and_block_references_from_the_line() {
        use CompletionKind::*;
        assert_eq!(read("- See [[Fru|"), entry(PageLink, "Fru", "Fru"));
        assert_eq!(
            read("- See [[Fru|]] today"),
            entry(PageLink, "Fru", "Fru]]")
        );
        assert_eq!(
            read("- See [[Fru|it]] today"),
            entry(PageLink, "Fru", "Fruit]]")
        );
        assert_eq!(read("- [[A]] and [[|"), entry(PageLink, "", ""));
        // The closing pair of a later link stays.
        assert_eq!(
            read("- [[Fru| and [[Other]]"),
            entry(PageLink, "Fru", "Fru")
        );
        assert_eq!(
            read("- {{embed [[Fru|]]}}"),
            entry(PageLink, "Fru", "Fru]]")
        );
        assert_eq!(
            read("- #[[multi w|]]"),
            entry(PageLink, "multi w", "multi w]]")
        );
        assert_eq!(
            read("- é ((pear ri|))"),
            entry(BlockReference, "pear ri", "pear ri))")
        );
        assert_eq!(read("- {{embed ((|))}}"), entry(BlockReference, "", "))"));
        assert_eq!(read("- [[A]] ((x|"), entry(BlockReference, "x", "x"));
        assert_eq!(read("- ((a)) [[x|"), entry(PageLink, "x", "x"));
        assert_eq!(at("- [[Fruit]] and|"), None);
        assert_eq!(at("- ((done)) and|"), None);
    }

    #[test]
    fn reads_block_commands_where_a_line_starts() {
        let command = |indent: &str| CompletionKind::BlockCommand {
            indent: indent.into(),
        };
        assert_eq!(read("- <que|"), entry(command("  "), "que", "<que"));
        assert_eq!(read("\t- <|"), entry(command("\t  "), "", "<"));
        assert_eq!(
            read("- Block\n  <q|uer"),
            entry(command("  "), "q", "<quer")
        );
        assert_eq!(read("<src|"), entry(command(""), "src", "<src"));
        // Inside a line, before other text, and an HTML tag.
        assert_eq!(at("- see <q|"), None);
        assert_eq!(at("- <q| more"), None);
        assert_eq!(at("- <ins>|"), None);
        // The date after `SCHEDULED: <` is still a date.
        assert!(matches!(
            at("- Sow\n  SCHEDULED: <|").map(|c| c.kind),
            Some(CompletionKind::PlanningDate { .. })
        ));
    }

    #[test]
    fn reads_slash_commands_after_white_space() {
        use CompletionKind::*;
        assert_eq!(read("- /tod|"), entry(SlashCommand, "tod", "/tod"));
        assert_eq!(read("/|"), entry(SlashCommand, "", "/"));
        assert_eq!(
            read("- see /un|der more"),
            entry(SlashCommand, "un", "/under")
        );
        assert_eq!(read("\t- a\t/q|"), entry(SlashCommand, "q", "/q"));
        // Inside a word, a path, an address, a link and an asset path.
        assert_eq!(at("- and/or|"), None);
        assert_eq!(at("- see /usr/bin|"), None);
        assert_eq!(at("- https://example.com/a|"), None);
        assert_eq!(read("- /h2|"), entry(SlashCommand, "h2", "/h2"));
        assert_eq!(at("- /1|"), None);
        assert_eq!(at("- /2026/12|"), None);
        assert!(matches!(
            at("- [[Fruit /Pe|").map(|c| c.kind),
            Some(PageLink)
        ));
        assert!(matches!(
            at("- ![a](../assets/|").map(|c| c.kind),
            Some(AssetFile)
        ));
    }

    #[test]
    fn reads_tags() {
        use CompletionKind::*;
        assert_eq!(read("- Cake #swe|"), entry(Tag, "swe", "swe"));
        assert_eq!(read("- Cake #swe|et and"), entry(Tag, "swe", "sweet"));
        assert_eq!(read("#|"), entry(Tag, "", ""));
        assert_eq!(read("- (#a/b|)"), entry(Tag, "a/b", "a/b"));
        // A heading, a fragment of an address and a `#` inside a word.
        assert_eq!(at("- # Title|"), None);
        assert_eq!(at("- https://example.com/#top|"), None);
        assert_eq!(at("- C#x|"), None);
        assert_eq!(at("- #[|"), None);
    }

    #[test]
    fn reads_property_keys_and_values() {
        use CompletionKind::*;
        let value = |key: &str| PropertyValue { key: key.into() };
        let list = |key: &str| PropertyListValue { key: key.into() };
        assert_eq!(read("ty|"), entry(PropertyKey, "ty", "ty"));
        assert_eq!(read("alias:: A\n|"), entry(PropertyKey, "", ""));
        assert_eq!(read("- Block\n  ty|"), entry(PropertyKey, "ty", "ty"));
        assert_eq!(
            read("- Block\n  id:: x\n  ty|pe:: recipe"),
            entry(PropertyKey, "ty", "type:: ")
        );
        // The first line of a bullet, a line of prose and a line after prose.
        assert_eq!(at("- ty|"), None);
        assert_eq!(at("- Block\n  some wor|"), None);
        assert_eq!(at("- Block\n  more text\n  ty|"), None);
        assert_eq!(at("- Block\n  wor|d more"), None);
        assert_eq!(at("- Block\n  type:|"), None);

        assert_eq!(
            read("- Block\n  Type:: rec|"),
            entry(value("type"), "rec", "rec")
        );
        assert_eq!(
            read("- type:: rec|ipe  "),
            entry(value("type"), "rec", "recipe")
        );
        let context = at("type::|").unwrap();
        assert_eq!((context.typed.as_str(), context.needs_space), ("", true));
        assert_eq!(at("see http::|"), None);

        assert_eq!(
            read("tags:: sweet, Fru|"),
            entry(list("tags"), "Fru", "Fru")
        );
        assert_eq!(
            read("alias:: Fr|u, Other"),
            entry(list("alias"), "Fr", "Fru")
        );
        assert_eq!(read("tags:: [[Fru|]], b"), entry(PageLink, "Fru", "Fru]]"));
        assert_eq!(read("tags:: a, #sw|"), entry(Tag, "sw", "sw"));
    }

    #[test]
    fn reads_a_page_name_in_the_value_of_a_garden_comma_separated_key() {
        let text = "- Book\n  Authors:: Ann Lee, Fru";
        let keys = ["authors".to_owned()];
        let context = completion_context_with(text, text.len(), &keys).unwrap();
        assert_eq!(
            context.kind,
            CompletionKind::PropertyListValue {
                key: "authors".into()
            }
        );
        assert_eq!(context.typed, "Fru");
        let unlisted = completion_context(text, text.len()).unwrap();
        assert_eq!(
            unlisted.kind,
            CompletionKind::PropertyValue {
                key: "authors".into()
            }
        );
    }

    #[test]
    fn offers_titles_aliases_and_namespace_parents() {
        let (_garden, index) = garden(&[]);
        let found = complete(&index, "- [[fru|");
        // Logseq's score puts the shorter of two equal matches first.
        assert_eq!(labels(&found), ["Fruit", "Fruit/Pear", "Fruit/Apple"]);
        assert!(found.partial);
        let apple = candidate(&found, "Fruit/Apple");
        assert_eq!(apple.kind, CandidateKind::Page);
        assert_eq!(apple.insert, "Fruit/Apple]]");
        assert_eq!(apple.filter, "Fruit/Apple");

        let found = complete(&index, "- [[pom|");
        let alias = candidate(&found, "Pomme");
        assert_eq!(alias.kind, CandidateKind::Alias);
        assert_eq!(alias.page.as_deref(), Some("Fruit/Apple"));
        assert_eq!(alias.insert, "Pomme]]");

        // `Tools` and `Tools/Editor` have no file.
        let found = complete(&index, "- [[tool|");
        assert_eq!(
            labels(&found),
            ["Tools", "Tools/Editor", "Tools/Editor/Neovim"]
        );
        assert_eq!(candidate(&found, "Tools").kind, CandidateKind::Namespace);

        // Every name, with `Category` and `sweet`, which only links, tags and property values
        // write. `colour`, `secret` and `type` are property keys, which Logseq makes pages
        // for, and Logseq creates its built-in pages, such as `TODO`, in every graph.
        let names = index.page_names();
        assert_eq!(names.names.len(), 33, "{:?}", names.names);
        let kind = |label: &str| {
            names
                .names
                .iter()
                .find(|name| name.name == label)
                .map(|name| name.kind)
        };
        assert_eq!(kind("colour"), Some(CandidateKind::PropertyPage));
        assert_eq!(kind("sweet"), Some(CandidateKind::Linked));
        assert_eq!(
            candidate(&complete(&index, "- [[swe|"), "sweet").kind,
            CandidateKind::Linked
        );
        // Nothing typed lists nothing, as in Logseq's menu.
        assert!(complete(&index, "- [[|").candidates.is_empty());
        assert!(complete(&index, "- [[zzzz|").candidates.is_empty());
    }

    #[test]
    fn offers_the_values_written_for_a_list_key_as_logseqs_menu_does() {
        let (_garden, index) = garden(&[
            ("pages/One.md", "- tags:: alpha, [[beta gamma]]\n- body\n"),
            (
                "pages/Two.md",
                "tags:: delta\nalias:: Uno Alias\n\n- body\n",
            ),
            ("pages/Three.md", "- links [[Zebra]] and #Zulu\n"),
            ("pages/Zeta.md", "- zeta page\n"),
            ("pages/Four.md", "- color:: red\n"),
        ]);
        // Values that name several pages give each name as written; one that names one
        // page gives its whole text.
        // The fixture garden writes `tags:: [[Fruit]], sweet`.
        assert_eq!(
            labels(&complete(&index, "- Note\n  tags::|")),
            ["[[Fruit]]", "[[beta gamma]]", "alpha", "delta", "sweet"]
        );
        assert_eq!(
            labels(&complete(&index, "- Note\n  tags:: del|")),
            ["delta"]
        );
        let found = complete(&index, "- Note\n  tags::|");
        let alpha = candidate(&found, "alpha");
        assert_eq!(alpha.kind, CandidateKind::PropertyValue);
        assert_eq!(alpha.insert, " alpha");
        // A page that no `tags::` value writes is not offered: a page file, a link-only
        // page, a tag-only page, a property key page, a built-in page and a value of
        // another key.
        for typed in ["z", "col", "tod", "red", "wait"] {
            let text = format!("- Note\n  tags:: {typed}|");
            assert!(complete(&index, &text).candidates.is_empty(), "{typed}");
        }
        assert_eq!(
            labels(&complete(&index, "- Note\n  alias:: uno|")),
            ["Uno Alias"]
        );
        // The name after the last comma.
        let found = complete(&index, "- Note\n  tags:: sweet, del|");
        assert_eq!(labels(&found), ["delta"]);
        assert_eq!(candidate(&found, "delta").insert, "delta");
        // `[[` and `#` in a value offer every page.
        assert_eq!(
            labels(&complete(&index, "- Note\n  tags:: [[Ze|")),
            ["Zeta", "Zebra"]
        );
        assert!(labels(&complete(&index, "- Note\n  tags:: #Zu|")).contains(&"Zulu"));
    }

    #[test]
    fn offers_the_pages_logseq_creates_in_every_graph() {
        let (_garden, index) = garden(&[("pages/todo.md", "- My own todo page\n")]);
        let found = complete(&index, "- [[wait|");
        assert_eq!(labels(&found), ["WAIT", "WAITING"]);
        assert_eq!(candidate(&found, "WAIT").kind, CandidateKind::BuiltIn);
        assert_eq!(candidate(&found, "WAIT").insert, "WAIT]]");
        assert_eq!(labels(&complete(&index, "- [[conte|")), ["Contents"]);
        // A page file with a built-in name keeps its own title.
        let found = complete(&index, "- [[tod|");
        assert_eq!(candidate(&found, "todo").kind, CandidateKind::Page);
    }

    #[test]
    fn offers_the_pages_logseq_makes_for_property_keys() {
        let pages = |files: &[(&str, &str)]| {
            let (_garden, index) = garden(files);
            index
                .page_names()
                .names
                .iter()
                .filter(|name| name.kind == CandidateKind::PropertyPage)
                .map(|name| name.name.clone())
                .collect::<Vec<_>>()
        };
        let notes = (
            "pages/Notes.md",
            "rating:: 5\nicon:: x\n\n- Book\n  Due_Date:: today\n  collapsed:: true\n",
        );
        // Built-in keys, such as `icon`, `alias` and `collapsed`, make no page.
        assert_eq!(
            pages(&[notes]),
            ["colour", "due-date", "rating", "secret", "type"]
        );
        assert_eq!(
            pages(&[
                notes,
                (
                    "logseq/config.edn",
                    "{:property-pages/excludelist [:rating :type]}\n"
                )
            ]),
            ["colour", "due-date", "secret"]
        );
        assert!(
            pages(&[
                notes,
                ("logseq/config.edn", "{:property-pages/enabled? false}\n")
            ])
            .is_empty()
        );
    }

    #[test]
    fn orders_names_as_logseqs_menu_does() {
        let (_garden, index) = garden(&[
            ("pages/Blog.md", "- b\n"),
            ("pages/Log.md", "- l\n"),
            ("pages/Logbook.md", "- l\n"),
        ]);
        // A name equal to the typed text puts the shortest names first.
        let found = complete(&index, "- [[log|");
        assert_eq!(labels(&found), ["Log", "Blog", "Logbook"]);
        // Otherwise the names that start with the typed text come first, shortest first.
        let found = complete(&index, "- [[lo|");
        assert_eq!(labels(&found)[..3], ["Log", "Logbook", "Blog"]);
        // Property keys rank by Logseq's fuzzy score alone, which puts the shorter key
        // first when both match one letter.
        let found = complete(&index, "- Block\n  a|");
        assert_eq!(labels(&found), ["tags", "alias"]);
    }

    #[test]
    fn ranks_property_keys_by_score_alone() {
        let (_garden, index) = garden(&[(
            "pages/Kinds.md",
            "- a\n  typewriter-model:: x\n- b\n  subtype:: y\n",
        )]);
        let found = complete(&index, "- Block\n  ty|");
        let keys: Vec<_> = labels(&found)
            .into_iter()
            .filter(|key| *key != "type")
            .collect();
        assert_eq!(keys, ["subtype", "typewriter-model"]);
    }

    #[test]
    fn equal_scores_keep_sorted_order_whatever_the_uses() {
        let (_garden, index) = garden(&[(
            "pages/Reading.md",
            "- a\n  kind:: book\n- b\n  kind:: book\n- c\n  kind:: book\n- d\n  kind:: blog\n",
        )]);
        assert_eq!(
            labels(&complete(&index, "- Block\n  kind:: b|")),
            ["blog", "book"]
        );
        assert_eq!(
            labels(&complete(&index, "- Block\n  kind:: |")),
            ["blog", "book"]
        );
    }

    #[test]
    fn accents_do_not_stop_a_property_match() {
        let (_garden, index) = garden(&[("pages/Trip.md", "- a\n  place:: Café Ana\n")]);
        assert_eq!(
            labels(&complete(&index, "- Block\n  place:: cafe|")),
            ["Café Ana"]
        );
    }

    #[test]
    fn an_alias_in_another_letter_case_comes_first() {
        // The case of issue #1204: Logseq's menu lists the alias first, because it starts
        // with the typed text and is shorter than the other names that do.
        let (_garden, index) = garden(&[
            (
                "pages/mise___Task___File.md",
                "alias:: [[mise File Tasks]]\n\n- A file task\n",
            ),
            (
                "pages/mise notes.md",
                "- [[mise file task runner]] and [[Mise Tasks]]\n",
            ),
        ]);
        let found = complete(&index, "- [[mise file task|]]");
        assert_eq!(
            labels(&found)[..2],
            ["mise File Tasks", "mise file task runner"]
        );
        assert_eq!(
            candidate(&found, "mise File Tasks").page.as_deref(),
            Some("mise/Task/File")
        );
    }

    #[test]
    fn offers_every_kind_of_page() {
        let (_garden, index) = garden(&[]);
        for (typed, label) in [
            ("fru", "Fruit/Apple"),
            ("pom", "Pomme"),
            ("tool", "Tools"),
            ("swe", "sweet"),
            ("cat", "Category"),
            ("jan", "Jan 2nd, 2026"),
            ("col", "colour"),
            ("wait", "WAIT"),
            ("conte", "Contents"),
        ] {
            candidate(&complete(&index, &format!("- [[{typed}|")), label);
        }
    }

    #[test]
    fn leaves_out_the_page_being_edited() {
        let (_garden, index) = garden(&[]);
        let text = "- [[Recipes";
        let context = completion_context(text, text.len()).unwrap();
        let found =
            index.completions_in(Some("pages/Recipes.md".as_ref()), None, None, &context, 100);
        assert!(!labels(&found).contains(&"Recipes"), "{:?}", labels(&found));
        let found = index.completions(&context, 100);
        assert_eq!(labels(&found)[0], "Recipes");
    }

    #[test]
    fn a_namespace_and_a_slash_lists_that_page_first() {
        let (_garden, index) = garden(&[]);
        // Logseq names a page without a trailing `/`, so `Fruit/` is the page `Fruit`, and
        // the other names follow, shortest first.
        let found = complete(&index, "- [[Fruit/|");
        assert_eq!(labels(&found), ["Fruit", "Fruit/Pear", "Fruit/Apple"]);
        let found = complete(&index, "- [[tools/|");
        assert_eq!(
            labels(&found),
            ["Tools", "Tools/Editor", "Tools/Editor/Neovim"]
        );
        let found = complete(&index, "- [[fruit/pe|");
        assert_eq!(labels(&found)[0], "Fruit/Pear");
    }

    #[test]
    fn offers_a_page_named_by_the_typed_text_that_the_search_leaves_out() {
        let (_garden, index) = garden(&[
            ("pages/1994.md", "- A year\n"),
            ("journals/2026_01_03.md", "- [[19/9/4]] and [[)]]\n"),
        ]);
        // Here the search finds `19/9/4`, so the names come shortest first and add no row.
        let found = complete(&index, "- [[19/9/4|");
        assert_eq!(labels(&found), ["1994", "19/9/4"]);
        // `)` cleans to an empty query, which the search finds nothing for, and the menu
        // lists the typed text, which is the page `)`.
        let found = complete(&index, "- [[)|");
        assert_eq!(labels(&found), [")"]);
        // Text that names no page adds no row, as an editor keeps the typed text.
        let found = complete(&index, "- [[19/9/5|");
        assert!(!labels(&found).contains(&"19/9/5"), "{:?}", labels(&found));
    }

    #[test]
    fn offers_a_journal_for_a_date_in_any_format() {
        let (_garden, index) = garden(&[]);
        let found = complete(&index, "- [[jan|");
        assert_eq!(labels(&found), ["Jan 2nd, 2026"]);
        assert_eq!(found.candidates[0].kind, CandidateKind::Journal);

        // A journal with a file, and one without.
        for (typed, title) in [
            ("2026-01-02", "Jan 2nd, 2026"),
            ("2026_01_04", "Jan 4th, 2026"),
        ] {
            let found = complete(&index, &format!("- [[{typed}|"));
            let journal = &found.candidates[0];
            assert_eq!(journal.label, title);
            assert_eq!(journal.kind, CandidateKind::Journal);
            assert_eq!(journal.insert, format!("{title}]]"));
            assert_eq!(journal.filter, typed);
        }
    }

    fn complete_on(index: &GardenIndex, today: JournalDate, text: &str) -> Completions {
        let now = ClockTime::new(today, 12, 0, 0);
        index.completions_in(None, now, None, &at(text).unwrap(), 100)
    }

    #[test]
    fn offers_the_journal_of_a_day_named_by_its_word() {
        let (_garden, index) = garden(&[("pages/Today.md", "- A page named for the word\n")]);
        let today = JournalDate::new(2026, 1, 3).unwrap();
        // Yesterday's journal has a file; today's and tomorrow's have none.
        for (typed, title, day) in [
            ("yesterday", "Jan 2nd, 2026", RelativeDay::Yesterday),
            ("Today", "Jan 3rd, 2026", RelativeDay::Today),
            ("tom", "Jan 4th, 2026", RelativeDay::Tomorrow),
        ] {
            let found = complete_on(&index, today, &format!("- [[{typed}|"));
            let journal = &found.candidates[0];
            assert_eq!(journal.label, title);
            assert_eq!(journal.kind, CandidateKind::Journal);
            assert_eq!(journal.insert, format!("{title}]]"));
            assert_eq!(journal.filter, typed);
            assert_eq!(journal.day, Some(day));
        }
        // The page named `Today` follows the journal.
        let found = complete_on(&index, today, "- [[today|");
        assert_eq!(labels(&found)[..2], ["Jan 3rd, 2026", "Today"]);
        assert_eq!(found.candidates[1].day, None);
        // A tag writes the title in brackets, because it holds spaces.
        let found = complete_on(&index, today, "- #today|");
        assert_eq!(found.candidates[0].insert, "[[Jan 3rd, 2026]]");
    }

    #[test]
    fn a_day_word_needs_three_characters_and_a_date() {
        let (_garden, index) = garden(&[]);
        let today = JournalDate::new(2026, 1, 3).unwrap();
        let found = complete_on(&index, today, "- [[to|");
        assert!(found.candidates.iter().all(|found| found.day.is_none()));
        let found = complete_on(&index, today, "- [[todays|");
        assert!(found.candidates.iter().all(|found| found.day.is_none()));
        // Without a date for today, the word is an ordinary page name.
        let found = complete(&index, "- [[today|");
        assert!(found.candidates.iter().all(|found| found.day.is_none()));
    }

    #[test]
    fn a_day_crosses_a_month_and_a_year() {
        let last = JournalDate::new(2026, 12, 31).unwrap();
        assert_eq!(
            RelativeDay::Tomorrow.date(last),
            JournalDate::new(2027, 1, 1).unwrap()
        );
        let first = JournalDate::new(2024, 3, 1).unwrap();
        assert_eq!(
            RelativeDay::Yesterday.date(first),
            JournalDate::new(2024, 2, 29).unwrap()
        );
        assert_eq!(
            RelativeDay::parse(" Tomorrow "),
            Some(RelativeDay::Tomorrow)
        );
        assert_eq!(RelativeDay::parse("tom"), None);
    }

    #[test]
    fn writes_a_tag_as_logseq_reads_it() {
        let (_garden, index) = garden(&[]);
        let found = complete(&index, "- #mul|");
        assert_eq!(candidate(&found, "multi word").insert, "[[multi word]]");
        let found = complete(&index, "- #fru|");
        assert_eq!(candidate(&found, "Fruit/Apple").insert, "Fruit/Apple");
        let found = complete(&index, "- #jan|");
        assert_eq!(
            candidate(&found, "Jan 2nd, 2026").insert,
            "[[Jan 2nd, 2026]]"
        );
    }

    #[test]
    fn offers_blocks_by_their_text() {
        let (_garden, index) = garden(&[]);
        let found = complete(&index, "- ((|");
        assert_eq!(
            labels(&found),
            ["An apple is red or green.", "A pear ripens after picking."]
        );
        assert!(!found.partial);
        let found = complete(&index, "- ((ripens PEAR|))");
        assert_eq!(labels(&found), ["A pear ripens after picking."]);
        let pear = &found.candidates[0];
        assert_eq!(pear.insert, format!("{PEAR}))"));
        assert_eq!(pear.page.as_deref(), Some("Fruit/Pear"));
        assert_eq!(pear.filter, "A pear ripens after picking.");
        assert!(complete(&index, "- ((plum|").candidates.is_empty());
    }

    #[test]
    fn offers_a_block_without_an_id_with_a_new_one() {
        let (_garden, index) = garden(&[]);
        let found = complete(&index, "- ((jam|");
        assert_eq!(labels(&found), ["Jam"]);
        let jam = &found.candidates[0];
        let write = jam
            .write_id
            .as_ref()
            .expect("a block without an id gets a new one");
        assert_eq!(jam.insert, format!("{}))", write.id));
        assert_eq!(jam.page.as_deref(), Some("Recipes"));
        assert_eq!(write.path, PathBuf::from("pages/Recipes.md"));
        assert_eq!(write.first_line, "Jam");
        let source = index
            .document("pages/Recipes.md".as_ref())
            .unwrap()
            .source();
        let mut written = source.to_owned();
        written.insert_str(write.insert_at, &write.text);
        assert!(
            written.ends_with(&format!("- Jam\n  type:: preserve\n  id:: {}\n", write.id)),
            "{written}"
        );
        // A block that writes an id keeps it.
        let pear = complete(&index, "- ((pear ripens|");
        assert_eq!(pear.candidates[0].write_id, None);
    }

    #[test]
    fn matches_typed_words_without_their_punctuation() {
        let (_garden, index) = garden(&[(
            "pages/Linux.md",
            "- [[apt]], [[pacman]], [[snap]]\n- apt and pacman\n",
        )]);
        for typed in ["- ((apt, pacman, snap,|", "- ((apt pacman snap|"] {
            let found = complete(&index, typed);
            let paths: Vec<_> = found
                .candidates
                .iter()
                .filter_map(|candidate| candidate.write_id.as_ref())
                .map(|write| (write.path.clone(), write.first_line.clone()))
                .collect();
            assert_eq!(
                paths,
                [(
                    PathBuf::from("pages/Linux.md"),
                    "[[apt]], [[pacman]], [[snap]]".to_owned()
                )],
                "{typed}"
            );
        }
    }

    #[test]
    fn matches_words_on_every_line_of_a_block() {
        let (_garden, index) = garden(&[(
            "pages/Notes.md",
            "- Meeting notes\n  We chose the blue roof.\n  ```\n  paint roof\n  ```\n  - A child about the roof\n",
        )]);
        let found = complete(&index, "- ((blue roof|");
        assert_eq!(labels(&found), ["Meeting notes"]);
        assert_eq!(
            found.candidates[0].block_text.as_deref(),
            Some("Meeting notes\nWe chose the blue roof.\n```\npaint roof\n```")
        );
        // A heading line at the top level is a block of its own.
        let (_garden, index) = garden(&[(
            "pages/Sections.md",
            "- Opening words\n# Section heading\nsection prose\n- Closing words\n",
        )]);
        assert!(
            complete(&index, "- ((opening section|")
                .candidates
                .is_empty()
        );
        assert_eq!(
            complete(&index, "- ((opening words|").candidates[0]
                .block_text
                .as_deref(),
            Some("Opening words")
        );
        let (_garden, index) = garden(&[(
            "pages/Notes.md",
            "- Meeting notes\n  We chose the blue roof.\n  - A child about the roof\n",
        )]);
        // A child's text belongs to the child.
        assert_eq!(
            labels(&complete(&index, "- ((child roof|")),
            ["A child about the roof"]
        );
    }

    #[test]
    fn matches_the_properties_logseq_shows_and_not_the_hidden_ones() {
        let (_garden, index) = garden(&[]);
        let apple = complete(&index, "- ((colour red|");
        assert_eq!(labels(&apple), ["An apple is red or green."]);
        assert_eq!(
            apple.candidates[0].block_text.as_deref(),
            Some("An apple is red or green.\ncolour:: red")
        );
        // `id::` and `card-last-score::` are built in; `secret::` is hidden by the config.
        for typed in [
            "- ((apple id 66f1a2b0|",
            "- ((apple card|",
            "- ((apple secret|",
        ] {
            assert!(complete(&index, typed).candidates.is_empty(), "{typed}");
        }
    }

    #[test]
    fn blocks_without_an_id_wait_for_three_characters() {
        let (_garden, index) = garden(&[]);
        assert!(complete(&index, "- ((ja|").candidates.is_empty());
        assert_eq!(labels(&complete(&index, "- ((j a m|")), ["Jam"]);
    }

    #[test]
    fn offers_property_keys_without_hidden_ones() {
        let (_garden, index) = garden(&[]);
        let found = complete(&index, "- Block\n  |");
        // Sorted, as Logseq's menu lists them before you type. `card-last-score` and
        // `secret` are hidden.
        assert_eq!(labels(&found), ["alias", "colour", "id", "tags", "type"]);
        let found = complete(&index, "- Block\n  ty|");
        assert_eq!(labels(&found), ["type"]);
        assert_eq!(found.candidates[0].insert, "type:: ");
        assert_eq!(found.candidates[0].uses, Some(5));
        assert!(complete(&index, "- Block\n  sec|").candidates.is_empty());
    }

    #[test]
    fn offers_the_values_of_a_key() {
        let (_garden, index) = garden(&[]);
        let found = complete(&index, "- Block\n  type:: |");
        assert_eq!(labels(&found), ["[[Category]]", "preserve", "recipe"]);
        let found = complete(&index, "- Block\n  type:: rec|");
        assert_eq!(labels(&found), ["recipe"]);
        assert_eq!(found.candidates[0].insert, "recipe");
        let found = complete(&index, "- Block\n  type::|");
        assert_eq!(candidate(&found, "recipe").insert, " recipe");
        assert!(
            complete(&index, "- Block\n  unknown:: |")
                .candidates
                .is_empty()
        );

        // `tags::` offers the tags already written, as Logseq's menu does.
        let found = complete(&index, "tags:: sweet, fru|");
        assert_eq!(labels(&found), ["[[Fruit]]"]);
        assert_eq!(candidate(&found, "[[Fruit]]").insert, "[[Fruit]]");
    }

    #[test]
    fn a_new_page_in_a_buffer_is_offered_as_if_its_file_were_saved() {
        let new_pages = [
            // `Category` only links name until its page gets text.
            ("pages/Category.md", "-"),
            ("pages/Garden___Shed.md", "- Tools"),
            ("pages/Plum.md", "alias:: Prunus\n\n- A plum"),
        ];
        let (_garden, mut index) = garden(&[]);
        let typed = [
            "- [[categ|",
            "- [[garden|",
            "- [[shed|",
            "- [[prun|",
            "- [[plum|",
        ];
        let offered = |index: &GardenIndex| -> Vec<Vec<(String, CandidateKind)>> {
            typed
                .iter()
                .map(|text| {
                    complete(index, text)
                        .candidates
                        .into_iter()
                        .map(|candidate| (candidate.label, candidate.kind))
                        .collect()
                })
                .collect()
        };
        for (path, _) in new_pages {
            index.set_buffer(path.as_ref(), String::new());
        }
        let names = index.page_names();
        assert_eq!(
            candidate(&complete(&index, "- [[categ|"), "Category").kind,
            CandidateKind::Linked
        );
        // A person types the first character of each page: completion keeps its list of
        // names and adds the new titles, aliases and namespace parents to it.
        for (path, text) in new_pages {
            index.set_buffer(path.as_ref(), text.to_owned());
        }
        assert!(Arc::ptr_eq(&names, &index.page_names()));
        let (_saved, saved) = garden(&new_pages);
        assert_eq!(offered(&index), offered(&saved));
        assert_eq!(
            candidate(&complete(&index, "- [[categ|"), "Category").kind,
            CandidateKind::Page
        );
        assert_eq!(
            candidate(&complete(&index, "- [[garden|"), "Garden").kind,
            CandidateKind::Namespace
        );
        assert_eq!(labels(&complete(&index, "- [[categ|")), ["Category"]);
        // Closing the buffers without saving takes the pages away again.
        for (path, _) in new_pages {
            index.close_buffer(path.as_ref()).unwrap();
        }
        let (_unsaved, unsaved) = garden(&[]);
        assert_eq!(offered(&index), offered(&unsaved));
    }

    #[test]
    fn leaves_out_the_text_being_typed() {
        let text = "- Block\n  type:: rec\n";
        let (_garden, mut index) = garden(&[("pages/Draft.md", text)]);
        index.set_buffer("pages/Draft.md".as_ref(), text.to_owned());
        let context = completion_context(text, text.find("rec").unwrap() + 3).unwrap();
        assert_eq!(labels(&index.completions(&context, 100)), ["recipe"]);
    }

    #[test]
    fn cuts_the_list_at_the_limit() {
        let pages: Vec<(String, String)> = (0..12)
            .map(|n| {
                (
                    format!("pages/Note {n:02}.md"),
                    format!("- n\n  k{n:02}:: v\n"),
                )
            })
            .collect();
        let extra: Vec<(&str, &str)> = pages
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect();
        let (_garden, index) = garden(&extra);
        let context = at("- [[note|").unwrap();
        let found = index.completions(&context, 5);
        assert_eq!(
            labels(&found),
            ["Note 00", "Note 01", "Note 02", "Note 03", "Note 04"]
        );
        assert!(found.partial);
        let keys = at("- Block\n  k|").unwrap();
        let found = index.completions(&keys, 5);
        assert_eq!(found.candidates.len(), 5);
        assert!(found.partial);
        assert!(!index.completions(&keys, 100).partial);
    }

    #[test]
    fn completes_query_filters_and_their_values() {
        let (_garden, index) = garden(&[]);
        let found = complete(&index, "- {{query (|}}");
        assert_eq!(labels(&found)[..3], ["property", "task", "priority"]);
        assert_eq!(candidate(&found, "task").kind, CandidateKind::QueryFilter);
        let found = complete(&index, "- {{query (ta|)}}");
        assert_eq!(candidate(&found, "task").insert, "task ");

        // A property key, then its values.
        let found = complete(&index, "- {{query (property ty|}}");
        assert_eq!(candidate(&found, "type").insert, "type");
        let found = complete(&index, "- {{query (property type |}}");
        assert_eq!(labels(&found), ["Category", "preserve", "recipe"]);
        let (_quoted, index_quoted) = garden(&[("pages/Club.md", "type:: book club\n\n- Hi\n")]);
        let found = complete(&index_quoted, "- {{query (page-property type boo|}}");
        assert_eq!(labels(&found), ["\"book club\""]);
        let found = complete(&index, "- {{query (sort-by type |}}");
        assert_eq!(labels(&found), ["asc", "desc"]);

        // Pages, namespace parents and tags, each written as a link.
        let found = complete(&index, "- {{query (page multi|}}");
        assert_eq!(candidate(&found, "multi word").insert, "[[multi word]]");
        let found = complete(&index, "- {{query (namespace |}}");
        assert_eq!(labels(&found), ["Fruit", "Tools", "Tools/Editor"]);
        assert_eq!(candidate(&found, "Fruit").insert, "[[Fruit]]");
        let found = complete(&index, "- {{query (page-tags sweet |}}");
        assert_eq!(labels(&found), ["Fruit"]);
        assert_eq!(candidate(&found, "Fruit").insert, "[[Fruit]]");

        // Days, samples and operators.
        let found = complete(&index, "- {{query (between -7d tod|}}");
        assert_eq!(labels(&found)[0], "today");
        let found = complete(&index, "- {{query (between created-at |}}");
        assert!(labels(&found).contains(&"now"));
        assert!(labels(&found).contains(&"today"));
        let found = complete(&index, "- {{query (between -7d today |}}");
        assert!(found.candidates.is_empty());
        let found = complete(&index, "- {{query (sample 1|}}");
        assert_eq!(labels(&found)[..3], ["1", "10", "11"]);
        assert!(
            complete(&index, "- {{query (and ta|}}")
                .candidates
                .is_empty()
        );
        assert_eq!(at("- {{query (task TODO)}} (ta|"), None);
        assert_eq!(
            at("- {{query (and /|").map(|context| context.kind),
            Some(CompletionKind::SlashCommand)
        );

        // A property's values as Logseq lists them: each named page on its own.
        let (_tagged, index_tagged) = garden(&[(
            "pages/Shelf.md",
            "genre:: #fiction
shelf:: [[Top]], [[Low shelf]]

- Hi
  tags:: blocktag
",
        )]);
        let found = complete(&index_tagged, "- {{query (property genre |}}");
        assert_eq!(labels(&found), ["fiction"]);
        let found = complete(&index_tagged, "- {{query (property shelf |}}");
        assert_eq!(labels(&found), ["\"Low shelf\"", "Top"]);
        // A block's `tags::` is not a page tag.
        let found = complete(&index_tagged, "- {{query (page-tags |}}");
        assert_eq!(labels(&found), ["Fruit", "sweet"]);
    }
}
