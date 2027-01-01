//! Renaming a page or a property key across the garden: which text to replace and which
//! files to rename.
//!
//! [`GardenIndex::rename_page`] follows Logseq's `rename!` and `merge-pages!` in
//! `src/main/frontend/handler/page.cljs`. [`GardenIndex::rename_property`] renames a key on
//! every `key::` line, matching keys as Logseq stores them. Each returns a [`RenamePlan`]
//! and changes nothing; the caller applies the plan, as an editor does with a workspace
//! edit.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use unicode_normalization::UnicodeNormalization;

use super::{
    CONFIG_PATH, GardenIndex, IndexedDocument, OccurrenceKind, PageId, SourceRange, Subject,
    Target, slashes,
};
use crate::ast::{Block, Inline};
use crate::file_names::{page_file_name, title_needs_property};
use crate::garden_config::{self, ConfigSetting};
use crate::inline_references::tag_page_name;
use crate::journals::parse_journal_reference;
use crate::page_names::{has_outer_space, lookup_key, reference_key, remove_boundary_slashes};
use crate::page_titles::title_property;
use crate::property_names::{is_built_in_property, logseq_property_key, valid_property_name};

/// One range of a file's text and the text that takes its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replacement {
    /// The range to replace. An empty range inserts.
    pub range: SourceRange,
    pub text: String,
}

/// One file rename, with both paths relative to the garden root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMove {
    pub from: PathBuf,
    pub to: PathBuf,
}

/// What a rename does to one file: replace text, then rename the file, or delete the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentChange<'a> {
    /// The file's current path, relative to the garden root.
    pub path: PathBuf,
    /// The text the ranges of `replacements` count in: an open buffer's text, else the
    /// file's.
    pub source: Cow<'a, str>,
    /// Replacements in source order, none overlapping another.
    pub replacements: Vec<Replacement>,
    /// File renames to apply in order after the replacements. A rename that changes only
    /// letter case, or only the Unicode normalization form, takes two: to a temporary name
    /// and from there to the new name, because many file systems and editors treat the old
    /// and the new name as one file.
    pub moves: Vec<FileMove>,
    /// Whether to delete the file, as a merge deletes the file of the page whose blocks go
    /// to another page. A file to delete has no replacements and no renames.
    pub delete: bool,
}

impl DocumentChange<'_> {
    /// The file's text after the replacements.
    pub fn text(&self) -> String {
        let mut text = String::with_capacity(self.source.len());
        let mut at = 0;
        for replacement in &self.replacements {
            text.push_str(&self.source[at..replacement.range.start]);
            text.push_str(&replacement.text);
            at = replacement.range.end;
        }
        text.push_str(&self.source[at..]);
        text
    }

    /// The file's path after the renames.
    pub fn new_path(&self) -> &Path {
        self.moves.last().map_or(&self.path, |last| &last.to)
    }
}

/// A page with a file that a rename gives a new title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRename {
    /// The file's current path, relative to the garden root.
    pub path: PathBuf,
    pub from: String,
    pub to: String,
}

/// A page with a file whose blocks a rename adds to the end of another page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageMerge {
    /// The file the rename deletes, relative to the garden root.
    pub path: PathBuf,
    pub from: String,
    /// The file that gets the blocks, relative to the garden root.
    pub into_path: PathBuf,
    pub into: String,
}

/// Everything a rename changes. An empty plan changes nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenamePlan<'a> {
    /// The pages with a file that get a new title: the renamed page, its namespace
    /// children and the pages whose title links to it.
    pub pages: Vec<PageRename>,
    /// The merge, when the new name is the title of another page.
    pub merges: Vec<PageMerge>,
    /// The files to change, by path, with `logseq/config.edn` among them when it names a
    /// renamed page as the home page.
    pub documents: Vec<DocumentChange<'a>>,
}

impl RenamePlan<'_> {
    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }

    /// How many ranges of text the plan replaces.
    pub fn replacement_count(&self) -> usize {
        self.documents
            .iter()
            .map(|document| document.replacements.len())
            .sum()
    }

    /// How many files the plan gives a new name.
    pub fn renamed_file_count(&self) -> usize {
        self.documents
            .iter()
            .filter(|document| !document.moves.is_empty())
            .count()
    }

    /// How many files the plan deletes.
    pub fn deleted_file_count(&self) -> usize {
        self.documents
            .iter()
            .filter(|document| document.delete)
            .count()
    }

    /// Carry out the plan on the files beneath `root`, the garden the plan was made for:
    /// write each file's new text, then rename the files, then delete the files a merge
    /// empties. Before it writes anything, it checks that every file still holds the text
    /// the plan was made from and that no file is in the way of a rename, so a garden that
    /// changed since it was read is left as it is. A failure part way leaves the files
    /// written so far.
    pub fn apply(&self, root: &Path) -> Result<(), ApplyError> {
        let error = |path: &Path, source: io::Error| ApplyError {
            path: path.to_path_buf(),
            source,
        };
        for document in &self.documents {
            let path = root.join(&document.path);
            let text = fs::read_to_string(&path).map_err(|source| error(&path, source))?;
            if text != document.source {
                return Err(error(
                    &path,
                    io::Error::other("the file changed after the garden was read"),
                ));
            }
            for file in &document.moves {
                let to = root.join(&file.to);
                if fs::symlink_metadata(&to).is_ok() {
                    return Err(error(
                        &to,
                        io::Error::new(io::ErrorKind::AlreadyExists, "a file is in the way"),
                    ));
                }
            }
        }
        for document in self.documents.iter().filter(|document| !document.delete) {
            if !document.replacements.is_empty() {
                let path = root.join(&document.path);
                fs::write(&path, document.text()).map_err(|source| error(&path, source))?;
            }
        }
        for document in &self.documents {
            for file in &document.moves {
                let from = root.join(&file.from);
                fs::rename(&from, root.join(&file.to)).map_err(|source| error(&from, source))?;
            }
        }
        for document in self.documents.iter().filter(|document| document.delete) {
            let path = root.join(&document.path);
            fs::remove_file(&path).map_err(|source| error(&path, source))?;
        }
        Ok(())
    }
}

/// A file that [`RenamePlan::apply`] could not read, write, rename or delete.
#[derive(Debug)]
pub struct ApplyError {
    /// The file's path, beneath the garden root.
    pub path: PathBuf,
    pub source: io::Error,
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.source)
    }
}

impl std::error::Error for ApplyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// What a rename at a place in a document is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameTarget {
    /// The page or the property key to rename.
    pub subject: Subject,
    /// The name under the cursor, or an empty range at the cursor when the rename is about
    /// the document's own page.
    pub range: SourceRange,
    /// The current name: the page's title, the name as written for a page with no file, or
    /// the property key as written.
    pub name: String,
}

/// Why a rename cannot be done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenameRefusal {
    /// The index holds no document at the path.
    NoDocument { path: PathBuf },
    /// The document has no page title, such as a journal file whose name is not a date.
    NoTitle { path: PathBuf },
    /// The cursor is on a block reference or a block id.
    Block,
    /// The property key has a built-in meaning in Logseq.
    BuiltInKey { key: String },
    /// Logseq would not read the new property key as a key.
    InvalidKey { key: String },
    /// A block writes both the old and the new property key. `line` counts from 1.
    KeyOnSameBlock {
        key: String,
        new_key: String,
        path: PathBuf,
        line: usize,
    },
    /// Several files answer to the name to rename.
    Ambiguous { name: String },
    /// The name is a journal date and the journal has no file.
    JournalWithoutFile { name: String },
    /// The new name is empty after trimming.
    EmptyName,
    /// The new name holds a line break.
    LineBreak,
    /// A new name already belongs to the page at `path`.
    NameTaken { name: String, path: PathBuf },
    /// A new name spells a journal date.
    JournalDate { name: String },
    /// The page's title is written in a form the rename cannot rewrite, such as front matter.
    TitleNotEditable { path: PathBuf },
    /// A new title gives an empty file name.
    NoFileName { name: String },
    /// A file is already at a new path, or two pages would get it.
    FileExists { path: PathBuf },
}

impl fmt::Display for RenameRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDocument { path } => {
                write!(
                    f,
                    "{} is not a page or journal of the garden",
                    slashes(path)
                )
            }
            Self::NoTitle { path } => write!(f, "{} has no page title", slashes(path)),
            Self::Block => f.write_str("a block reference has no name to rename"),
            Self::BuiltInKey { key } => {
                write!(f, "the property key {key} has a built-in meaning in Logseq")
            }
            Self::InvalidKey { key } if key.is_empty() => f.write_str("the new key is empty"),
            Self::InvalidKey { key } => write!(
                f,
                "Logseq would not read {key} as a property key; use a name without spaces, colons, quotes or brackets that does not start with #"
            ),
            Self::KeyOnSameBlock {
                key,
                new_key,
                path,
                line,
            } => write!(
                f,
                "the block at line {line} of {} writes both {key} and {new_key}, and Logseq reads one value for a key on a block; remove one of the two lines first",
                slashes(path)
            ),
            Self::Ambiguous { name } => write!(
                f,
                "several files answer to the name {name}; rename one of them from inside its file after giving the others another title"
            ),
            Self::JournalWithoutFile { name } => {
                write!(f, "the journal {name} has no file to rename")
            }
            Self::EmptyName => f.write_str("the new name is empty"),
            Self::LineBreak => f.write_str("the new name holds a line break"),
            Self::NameTaken { name, path } => write!(
                f,
                "the name {name} already belongs to the page in {}",
                slashes(path)
            ),
            Self::JournalDate { name } => {
                write!(f, "the name {name} is a journal date")
            }
            Self::TitleNotEditable { path } => write!(
                f,
                "cannot rewrite the title of {}, which is written outside a title:: property line",
                slashes(path)
            ),
            Self::NoFileName { name } => {
                write!(f, "the name {name} gives an empty file name")
            }
            Self::FileExists { path } => {
                write!(f, "a file already exists at {}", slashes(path))
            }
        }
    }
}

impl std::error::Error for RenameRefusal {}

/// Turns a written page name into its name after the rename.
struct Names<'a> {
    /// The lookup key of the page to rename.
    old: &'a str,
    /// The new name as typed, trimmed, or the title of the page a merge adds to.
    new: &'a str,
    /// Whether namespace children follow. In a merge they keep their names.
    children: bool,
}

impl Names<'_> {
    /// The new name of the page itself and of a namespace child: `old` gives `new` and
    /// `old/x` gives `new/x`, keeping the rest as written.
    fn direct(&self, name: &str) -> Option<String> {
        if reference_key(name) == self.old {
            return Some(self.new.to_owned());
        }
        if !self.children {
            return None;
        }
        name.match_indices('/').find_map(|(slash, _)| {
            let parent = &name[..slash];
            (!parent.is_empty() && reference_key(parent) == self.old)
                .then(|| format!("{}{}", self.new, &name[slash..]))
        })
    }

    /// [`Self::direct`], or the name with each `[[old]]` and `[[old/x]]` inside it
    /// renamed, as Logseq renames a page titled `[[old]] is a tool`.
    fn renamed(&self, name: &str) -> Option<String> {
        if let Some(direct) = self.direct(name) {
            return Some(direct);
        }
        let mut result = String::new();
        let mut rest = name;
        let mut changed = false;
        while let Some(open) = rest.find("[[") {
            let inner_start = open + 2;
            let Some(length) = rest[inner_start..].find("]]") else {
                break;
            };
            let inner = &rest[inner_start..inner_start + length];
            result.push_str(&rest[..inner_start]);
            match self.direct(inner) {
                Some(renamed) => {
                    changed = true;
                    result.push_str(&renamed);
                }
                None => result.push_str(inner),
            }
            rest = &rest[inner_start + length..];
        }
        result.push_str(rest);
        changed.then_some(result)
    }

    /// Whether a lookup key can be a name [`Self::renamed`] changes, without the cost of
    /// trying.
    fn may_rename(&self, key: &str) -> bool {
        key.contains("[[")
            || key
                .strip_prefix(self.old)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            // One boundary slash, which a lookup key of a written name can keep.
            || key.starts_with('/')
    }
}

/// Whether `#name` reads back as a tag of that name, so the name needs no brackets.
fn can_be_bare_tag(name: &str) -> bool {
    if name.is_empty() || name.contains(char::is_whitespace) {
        return false;
    }
    let text = format!("#{name}");
    matches!(
        lsdoc::inline(&text, "markdown").as_slice(),
        [Inline::Tag { children, span: Some(span) }]
            if span.0 == 0 && span.1 == text.len() && tag_page_name(children) == name
    )
}

/// A path as a file system that ignores letter case and Unicode normalization compares it.
fn folded(path: &Path) -> String {
    slashes(path).to_lowercase().nfc().collect()
}

/// An EDN string literal.
fn edn_string(text: &str) -> String {
    let mut literal = String::with_capacity(text.len() + 2);
    literal.push('"');
    for c in text.chars() {
        if matches!(c, '"' | '\\') {
            literal.push('\\');
        }
        literal.push(c);
    }
    literal.push('"');
    literal
}

/// The replacements that give the page names in `logseq/config.edn` their new names.
///
/// - `:default-home {:page "old"}` follows the rename, as in Logseq's `rename-page-aux`,
///   and so do the pages under it: `old/x` becomes `new/x`.
/// - An entry of `:favorites` that names a renamed page gets the page's new name, in its
///   place. Logseq's `rename-page-aux` also drops the old entry and adds the new name, but
///   at the front of the list and in lower case; keeping the entry's place keeps the order
///   a person chose when many pages are renamed. A merge leaves `:favorites` alone, as
///   Logseq's `merge-pages!` does.
/// - A target of `:lsg/redirects` that names a renamed page gets the page's new name, so an
///   old name keeps leading straight to the page. Logseq has no such setting.
fn config_replacements(text: &str, names: &Names) -> Vec<Replacement> {
    let mut found: Vec<(String, usize, usize)> = garden_config::renamable_names(text)
        .into_iter()
        .filter(|name| names.children || name.setting != ConfigSetting::Favorites)
        .map(|name| (name.name, name.start, name.end))
        .collect();
    found.extend(garden_config::default_home_page(text));
    let mut replacements: Vec<Replacement> = found
        .into_iter()
        .filter_map(|(name, start, end)| {
            let literal = edn_string(&names.renamed(&name)?);
            (text[start..end] != literal).then(|| Replacement {
                range: SourceRange::new(start, end),
                text: literal,
            })
        })
        .collect();
    replacements.sort_by_key(|replacement| replacement.range.start);
    replacements.dedup_by_key(|replacement| replacement.range.start);
    replacements
}

/// The `title::` line of a document's leading properties, when it has one.
pub(crate) fn title_line(document: &IndexedDocument) -> Option<SourceRange> {
    let Some(Block::Properties {
        span: Some(span), ..
    }) = document.document.parsed.blocks.first()
    else {
        return None;
    };
    document
        .properties
        .iter()
        .rev()
        .find(|line| line.key == "title" && line.value_range.end <= span.1)
        .map(|line| line.value_range)
}

/// Whether a document starts with `key:: value` lines.
fn has_leading_properties(document: &IndexedDocument) -> bool {
    matches!(
        document.document.parsed.blocks.first(),
        Some(Block::Properties { span: Some(span), .. })
            if document.properties.iter().any(|line| line.value_range.end <= span.1)
    )
}

/// The replacements that give each written name of `keys` in a document its new name.
fn reference_replacements(
    document: &IndexedDocument,
    keys: &BTreeSet<&str>,
    names: &Names,
) -> Vec<Replacement> {
    let source = document.source();
    let mut replacements = Vec::new();
    for occurrence in &document.occurrences {
        let Target::Page(written) = &occurrence.target else {
            continue;
        };
        if !keys.contains(reference_key(written).as_str()) {
            continue;
        }
        let Some(to) = names.renamed(written) else {
            continue;
        };
        let bare_tag = occurrence.kind == OccurrenceKind::Tag
            && !occurrence.range.text(source).starts_with("#[[");
        let replacement = if bare_tag {
            let text = if can_be_bare_tag(&to) {
                format!("#{to}")
            } else {
                format!("#[[{to}]]")
            };
            Replacement {
                range: occurrence.range,
                text,
            }
        } else if occurrence.kind == OccurrenceKind::PropertyValue && to.contains([',', '，']) {
            // A bare name with a comma would read as two names.
            Replacement {
                range: occurrence.name_range,
                text: format!("[[{to}]]"),
            }
        } else {
            Replacement {
                range: occurrence.name_range,
                text: to,
            }
        };
        replacements.push(replacement);
    }
    replacements
}

/// Put replacements in source order and drop one that overlaps an earlier one or changes
/// nothing.
fn settle(source: &str, replacements: &mut Vec<Replacement>) {
    replacements.sort_by_key(|replacement| (replacement.range.start, replacement.range.end));
    let mut end = 0;
    replacements.retain(|replacement| {
        let keep =
            replacement.range.start >= end && replacement.range.text(source) != replacement.text;
        if keep {
            end = replacement.range.end;
        }
        keep
    });
}

/// Where a document's leading `key:: value` lines end, or 0 when it has none.
fn leading_properties_end(document: &IndexedDocument) -> usize {
    match document.document.parsed.blocks.first() {
        Some(Block::Properties {
            span: Some(span), ..
        }) if has_leading_properties(document) && document.source().is_char_boundary(span.1) => {
            span.1
        }
        _ => 0,
    }
}

/// The text a merge adds to the end of the other page: the document's leading properties
/// other than `title::` as the properties of one block, then its blocks. `replacements` are
/// the settled replacements of the document.
fn moved_blocks(document: &IndexedDocument, replacements: &[Replacement]) -> String {
    let source = document.source();
    let split = leading_properties_end(document);
    let replaced = |from: usize, to: usize| {
        let mut text = String::new();
        let mut at = from;
        for replacement in replacements
            .iter()
            .filter(|replacement| replacement.range.start >= from && replacement.range.end <= to)
        {
            text.push_str(&source[at..replacement.range.start]);
            text.push_str(&replacement.text);
            at = replacement.range.end;
        }
        text.push_str(&source[at..to]);
        text
    };
    let head = replaced(0, split);
    let mut lines = head.lines().map(str::trim).filter(|line| {
        !line.is_empty()
            && !line
                .split_once("::")
                .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("title"))
    });
    let mut text = String::new();
    if let Some(first) = lines.next() {
        text.push_str("- ");
        text.push_str(first);
        for line in lines {
            text.push_str("\n  ");
            text.push_str(line);
        }
    }
    let body = replaced(split, source.len());
    let body = body.trim_end().trim_start_matches(['\n', '\r']);
    if !body.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(body);
    }
    text
}

/// The replacement that adds `blocks` to the end of a document, after a line break when the
/// document's last line has none and after an empty line when the document holds only
/// properties. The document keeps the line break at its end, or keeps none.
pub(super) fn append(document: &IndexedDocument, blocks: &str) -> Replacement {
    let source = document.source();
    let mut text = String::new();
    if !source.is_empty() && !source.ends_with('\n') {
        text.push('\n');
    }
    let properties = leading_properties_end(document);
    if properties > 0 && properties >= source.trim_end().len() && !source.ends_with("\n\n") {
        text.push('\n');
    }
    text.push_str(blocks);
    if source.ends_with('\n') {
        text.push('\n');
    }
    Replacement {
        range: SourceRange::new(source.len(), source.len()),
        text,
    }
}

impl GardenIndex {
    /// What a rename at an offset of a document is about: the page that the link, tag, embed
    /// or page name in a property value there leads to, following an alias to its page, the
    /// property key of a `key::` line, and the document's own page anywhere else.
    pub fn rename_target_at(
        &self,
        path: &Path,
        offset: usize,
    ) -> Result<RenameTarget, RenameRefusal> {
        let document = self
            .documents
            .get(path)
            .ok_or_else(|| RenameRefusal::NoDocument {
                path: path.to_path_buf(),
            })?;
        let Some(occurrence) = document.occurrence_at(offset) else {
            let name = document
                .title
                .clone()
                .ok_or_else(|| RenameRefusal::NoTitle {
                    path: path.to_path_buf(),
                })?;
            let range = title_line(document)
                .filter(|range| range.start <= offset && offset <= range.end)
                .unwrap_or(SourceRange::new(offset, offset));
            return Ok(RenameTarget {
                subject: Subject::Page(PageId::Document(path.into())),
                range,
                name,
            });
        };
        let written = match &occurrence.target {
            Target::Page(name) => name,
            Target::Block(_) => return Err(RenameRefusal::Block),
            Target::Property(key) => {
                let written = occurrence.name_range.text(document.source());
                if is_built_in_property(key) {
                    return Err(RenameRefusal::BuiltInKey {
                        key: written.to_owned(),
                    });
                }
                return Ok(RenameTarget {
                    subject: Subject::Property(key.clone()),
                    range: occurrence.name_range,
                    name: written.to_owned(),
                });
            }
        };
        let page = self.page_id(written);
        let shown = || remove_boundary_slashes(written.trim()).to_owned();
        let name = match &page {
            PageId::Document(target) => self
                .documents
                .get(&**target)
                .and_then(|document| document.title.clone())
                .ok_or_else(|| RenameRefusal::NoTitle {
                    path: target.to_path_buf(),
                })?,
            PageId::Name(_) => shown(),
            PageId::Ambiguous(_) => return Err(RenameRefusal::Ambiguous { name: shown() }),
            PageId::Journal(_) => return Err(RenameRefusal::JournalWithoutFile { name: shown() }),
        };
        Ok(RenameTarget {
            subject: Subject::Page(page),
            range: occurrence.name_range,
            name,
        })
    }

    /// Whether a page with no file answers to `key`, a [`reference_key`]: a page link, tag,
    /// embed or property value names it, or a page's title has it as a namespace parent,
    /// such as `lsg/How To` for `lsg/How To/Install with mise`.
    pub fn has_page_without_file(&self, key: &str) -> bool {
        if self.page_links.contains_key(key) {
            return true;
        }
        let prefix = format!("{key}/");
        self.documents.values().any(|document| {
            document
                .title
                .as_deref()
                .is_some_and(|title| lookup_key(title).starts_with(&prefix))
        })
    }

    /// Whether a lookup key names a page by its title, or names a page with no file. A key
    /// that reaches a page only through an alias or a journal date does neither.
    fn names_by_title(&self, key: &str) -> bool {
        let candidates = if has_outer_space(key) {
            &[]
        } else {
            self.names.candidates(key)
        };
        candidates.is_empty()
            || candidates.iter().any(|path| {
                self.documents
                    .get(path)
                    .and_then(|document| document.title.as_deref())
                    .is_some_and(|title| lookup_key(title) == key)
            })
    }

    /// Refuse a new name that another page answers to or that spells a journal date. `own`
    /// is the file that gets the name, when one does.
    fn check_new_name(&self, name: &str, own: Option<&Path>) -> Result<(), RenameRefusal> {
        let own_date = own
            .and_then(|path| self.documents.get(path))
            .and_then(|document| document.journal);
        let date = parse_journal_reference(name, &self.journal_formats);
        if date.is_some() && date != own_date {
            return Err(RenameRefusal::JournalDate {
                name: name.to_owned(),
            });
        }
        match self
            .names
            .candidates(name)
            .iter()
            .find(|path| Some(path.as_path()) != own)
        {
            Some(path) => Err(RenameRefusal::NameTaken {
                name: name.to_owned(),
                path: path.clone(),
            }),
            None => Ok(()),
        }
    }

    /// The page a rename to `name` merges into: the one other page whose title is `name` in
    /// any letter case. `own` is the file of the page to rename, when it has one. A journal
    /// takes no part in a merge.
    fn merge_target(&self, name: &str, own: Option<&Path>) -> Option<&PathBuf> {
        if parse_journal_reference(name, &self.journal_formats).is_some() {
            return None;
        }
        let journal = |path: &Path| {
            self.documents
                .get(path)
                .is_some_and(|document| document.journal.is_some())
        };
        if own.is_some_and(journal) {
            return None;
        }
        let mut others = self
            .names
            .candidates(name)
            .iter()
            .filter(|path| Some(path.as_path()) != own);
        let path = others.next()?;
        if others.next().is_some() || journal(path) {
            return None;
        }
        let title = self.documents.get(path)?.title.as_deref()?;
        (lookup_key(title) == lookup_key(name)).then_some(path)
    }

    /// Plan the rename of a page to `new_name`, reading `logseq/config.edn` from disk.
    pub fn rename_page(
        &self,
        page: &PageId,
        new_name: &str,
    ) -> Result<RenamePlan<'_>, RenameRefusal> {
        let config = garden_config::read_text(&self.root).ok().flatten();
        self.rename_page_with_config(page, new_name, config)
    }

    /// Plan the rename of a page to `new_name`, as Logseq's `rename!` does it.
    ///
    /// The plan replaces every page link, tag, page embed and page name in a property value
    /// that names the page by its title, in any letter case, with the new name as typed. A
    /// name written with one of the page's aliases, or as a journal date in another format,
    /// stays. Namespace children follow: `old/x` becomes `new/x` in titles, references and
    /// file names, and so does a page whose title holds `[[old]]`. Each page file gets the
    /// name [`page_file_name`] gives its new title, in the folder it is in; a journal keeps
    /// its file name. A page keeps an existing `title::` property with the new title, and
    /// gets one when its file name cannot carry the title. `config` is the text of
    /// `logseq/config.edn`; its `:default-home` page follows the rename.
    ///
    /// A new name that is the title of another page, in any letter case, merges the two as
    /// Logseq's `merge-pages!` does. The references get the other page's title as that page
    /// writes it. The renamed page's blocks go to the end of the other page's file, after its
    /// leading properties other than `title::` as the properties of one block, and its file
    /// is deleted. Its namespace children keep their names. A name with no file merges by
    /// its references alone. A journal takes no part in a merge, and a name that reaches
    /// another page through an alias is refused.
    ///
    /// A new name equal to the page's title gives an empty plan.
    pub fn rename_page_with_config(
        &self,
        page: &PageId,
        new_name: &str,
        config: Option<String>,
    ) -> Result<RenamePlan<'_>, RenameRefusal> {
        let new = remove_boundary_slashes(new_name.trim()).trim();
        if new.is_empty() {
            return Err(RenameRefusal::EmptyName);
        }
        if new.contains(['\n', '\r']) {
            return Err(RenameRefusal::LineBreak);
        }
        let old = match page {
            PageId::Document(path) => {
                let document =
                    self.documents
                        .get(&**path)
                        .ok_or_else(|| RenameRefusal::NoDocument {
                            path: path.to_path_buf(),
                        })?;
                let title = document
                    .title
                    .as_deref()
                    .ok_or_else(|| RenameRefusal::NoTitle {
                        path: path.to_path_buf(),
                    })?;
                if self.names.candidates(title).len() > 1 {
                    return Err(RenameRefusal::Ambiguous {
                        name: title.to_owned(),
                    });
                }
                if title == new {
                    return Ok(RenamePlan::default());
                }
                lookup_key(title)
            }
            PageId::Name(key) => key.to_string(),
            PageId::Ambiguous(key) => {
                return Err(RenameRefusal::Ambiguous {
                    name: key.to_string(),
                });
            }
            PageId::Journal(_) => {
                return Err(RenameRefusal::JournalWithoutFile {
                    name: new_name.trim().to_owned(),
                });
            }
        };
        let own_path = match page {
            PageId::Document(path) => Some(path.to_path_buf()),
            _ => None,
        };
        let own = own_path.as_ref();
        let into = self.merge_target(new, own.map(PathBuf::as_path));
        let new = into
            .and_then(|path| self.documents.get(path))
            .and_then(|document| document.title.as_deref())
            .unwrap_or(new);
        let names = Names {
            old: &old,
            new,
            children: into.is_none(),
        };

        // The pages with a file that get a new title.
        let mut pages = Vec::new();
        for (path, document) in &self.documents {
            let Some(title) = document.title.as_deref() else {
                continue;
            };
            if !names.may_rename(&lookup_key(title)) {
                continue;
            }
            if let Some(to) = names.renamed(title).filter(|to| to != title) {
                if into.is_some() && Some(path) == own {
                    continue;
                }
                self.check_new_name(&to, Some(path))?;
                pages.push(PageRename {
                    path: path.clone(),
                    from: title.to_owned(),
                    to,
                });
            }
        }

        // The written names to replace, and the files that write them.
        let mut keys = BTreeSet::new();
        let mut writers = BTreeSet::new();
        for (key, paths) in &self.page_links {
            if !names.may_rename(key) || !self.names_by_title(key) {
                continue;
            }
            let Some(to) = names.renamed(key) else {
                continue;
            };
            // A name that only references carry may take the title of the page a merge adds
            // to, and no other name a page answers to.
            if self.names.candidates(key).is_empty() && !(into.is_some() && to == new) {
                self.check_new_name(&to, None)?;
            }
            keys.insert(key.as_str());
            // The index's own path for each writer, which the changes below copy.
            writers.extend(
                paths
                    .iter()
                    .filter_map(|path| self.documents.get_key_value(&**path))
                    .map(|(path, _)| path),
            );
        }
        writers.extend(pages.iter().map(|page| &page.path));

        // The blocks a merge adds to the other page.
        let mut merges = Vec::new();
        let mut moved = None;
        if let (Some(into), Some(own)) = (into, own)
            && let Some(document) = self.documents.get(own)
        {
            if title_line(document).is_none() && title_property(&document.document).is_some() {
                return Err(RenameRefusal::TitleNotEditable { path: own.clone() });
            }
            let mut replacements = reference_replacements(document, &keys, &names);
            settle(document.source(), &mut replacements);
            moved = Some(moved_blocks(document, &replacements));
            merges.push(PageMerge {
                path: own.clone(),
                from: document.title.clone().unwrap_or_default(),
                into_path: into.clone(),
                into: new.to_owned(),
            });
            writers.insert(own);
            writers.insert(into);
        }

        let format = self.settings.filename_format;
        let mut targets = BTreeSet::new();
        let mut temporary = 0;
        let mut documents = Vec::new();
        for path in writers {
            let Some(document) = self.documents.get(path) else {
                continue;
            };
            let source = document.source();
            if moved.is_some() && Some(path) == own {
                documents.push(DocumentChange {
                    path: path.clone(),
                    source: Cow::Borrowed(source),
                    replacements: Vec::new(),
                    moves: Vec::new(),
                    delete: true,
                });
                continue;
            }
            let mut replacements = reference_replacements(document, &keys, &names);
            if Some(path) == into
                && let Some(blocks) = moved.as_deref().filter(|blocks| !blocks.is_empty())
            {
                replacements.push(append(document, blocks));
            }

            let mut moves = Vec::new();
            if let Some(renamed) = pages.iter().find(|page| &page.path == path) {
                let to = &renamed.to;
                if let Some(range) = title_line(document) {
                    replacements.push(Replacement {
                        range,
                        text: to.clone(),
                    });
                } else if title_property(&document.document).is_some() {
                    return Err(RenameRefusal::TitleNotEditable { path: path.clone() });
                } else if document.journal.is_some() || title_needs_property(to, format) {
                    let gap = if has_leading_properties(document) {
                        "\n"
                    } else {
                        "\n\n"
                    };
                    replacements.push(Replacement {
                        range: SourceRange::new(0, 0),
                        text: format!("title:: {to}{gap}"),
                    });
                }
                if document.journal.is_none() {
                    let file_name = page_file_name(to, format);
                    if file_name.trim().is_empty() {
                        return Err(RenameRefusal::NoFileName { name: to.clone() });
                    }
                    let folder = path.parent().unwrap_or(Path::new(""));
                    let new_path = folder.join(format!("{file_name}.md"));
                    if &new_path != path {
                        let same_file = folded(&new_path) == folded(path);
                        let taken = self.documents.contains_key(&new_path)
                            || fs::symlink_metadata(self.root.join(&new_path)).is_ok();
                        if !targets.insert(folded(&new_path)) || (taken && !same_file) {
                            return Err(RenameRefusal::FileExists { path: new_path });
                        }
                        if same_file {
                            let through = loop {
                                temporary += 1;
                                let name = format!(".lsg-rename-{temporary}.tmp");
                                let candidate = folder.join(name);
                                if fs::symlink_metadata(self.root.join(&candidate)).is_err() {
                                    break candidate;
                                }
                            };
                            moves.push(FileMove {
                                from: path.clone(),
                                to: through.clone(),
                            });
                            moves.push(FileMove {
                                from: through,
                                to: new_path,
                            });
                        } else {
                            moves.push(FileMove {
                                from: path.clone(),
                                to: new_path,
                            });
                        }
                    }
                }
            }

            settle(source, &mut replacements);
            if !replacements.is_empty() || !moves.is_empty() {
                documents.push(DocumentChange {
                    path: path.clone(),
                    source: Cow::Borrowed(source),
                    replacements,
                    moves,
                    delete: false,
                });
            }
        }

        if let Some(text) = config {
            let replacements = config_replacements(&text, &names);
            if !replacements.is_empty() {
                documents.push(DocumentChange {
                    path: PathBuf::from(CONFIG_PATH),
                    replacements,
                    source: Cow::Owned(text),
                    moves: Vec::new(),
                    delete: false,
                });
            }
        }
        documents.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(RenamePlan {
            pages,
            merges,
            documents,
        })
    }

    /// Plan the rename of a property key to `new_key` on every `key::` line of the garden.
    ///
    /// A line is renamed when its key equals `key` as Logseq stores keys
    /// ([`logseq_property_key`]): in any letter case, with `_` counting as `-`. The new key
    /// is written as typed, without the spaces around it and without one `::` at its end.
    /// Values and all other text stay, and so does the page of the same name with the links
    /// to it. Blocks that already write the new key keep their line, so the two keys become
    /// one.
    ///
    /// The rename is refused when either key has a built-in meaning in Logseq, when Logseq
    /// would not read the new key as a key, and when a block writes both keys, since Logseq
    /// reads one value for a key on a block. A key no line writes gives an empty plan.
    pub fn rename_property(
        &self,
        key: &str,
        new_key: &str,
    ) -> Result<RenamePlan<'_>, RenameRefusal> {
        let new = new_key.trim();
        let new = new.strip_suffix("::").unwrap_or(new).trim_end();
        if new.is_empty()
            || new.contains(char::is_whitespace)
            || new.contains(':')
            || !valid_property_name(new)
        {
            return Err(RenameRefusal::InvalidKey {
                key: new.to_owned(),
            });
        }
        for name in [key.trim(), new] {
            if is_built_in_property(name) {
                return Err(RenameRefusal::BuiltInKey {
                    key: name.to_owned(),
                });
            }
        }
        let old_stored = logseq_property_key(key);
        let new_stored = logseq_property_key(new);
        let mut documents = Vec::new();
        for (path, document) in &self.documents {
            let source = document.source();
            let lines = || {
                document
                    .properties
                    .iter()
                    .filter(|line| logseq_property_key(&line.key) == old_stored)
            };
            if new_stored != old_stored
                && let Some(line) = lines().find(|line| {
                    document.properties.iter().any(|other| {
                        other.block_start == line.block_start
                            && logseq_property_key(&other.key) == new_stored
                    })
                })
            {
                let before = source.get(..line.block_start).unwrap_or_default();
                return Err(RenameRefusal::KeyOnSameBlock {
                    key: line.key_range.text(source).to_owned(),
                    new_key: new.to_owned(),
                    path: path.clone(),
                    line: before.matches('\n').count() + 1,
                });
            }
            let replacements: Vec<Replacement> = lines()
                .filter(|line| line.key_range.text(source) != new)
                .map(|line| Replacement {
                    range: line.key_range,
                    text: new.to_owned(),
                })
                .collect();
            if !replacements.is_empty() {
                documents.push(DocumentChange {
                    path: path.clone(),
                    source: Cow::Borrowed(source),
                    replacements,
                    moves: Vec::new(),
                    delete: false,
                });
            }
        }
        Ok(RenamePlan {
            pages: Vec::new(),
            merges: Vec::new(),
            documents,
        })
    }
}

#[cfg(test)]
mod tests;
