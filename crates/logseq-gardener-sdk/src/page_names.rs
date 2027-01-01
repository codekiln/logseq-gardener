//! Candidate lookup for stored page titles and leading Markdown aliases.

use std::collections::{BTreeMap, BTreeSet};

use unicode_normalization::UnicodeNormalization;

use crate::ast::{Block, Inline, Url};
use crate::garden::GardenDocument;
use crate::journals::{JournalDate, JournalFormats, parse_journal_reference};

/// Lookup spelling shared by titles, aliases and queries.
///
/// Surrounding whitespace and one boundary slash on each end are removed before
/// lowercasing and NFC normalization. Display titles and filenames are unchanged.
pub fn lookup_key(name: &str) -> String {
    let name = name.trim();
    let name = name.strip_prefix('/').unwrap_or(name);
    let name = name.strip_suffix('/').unwrap_or(name);
    name.to_lowercase().nfc().collect()
}

/// A page name without the one slash Logseq drops from each end: `[[a/b/]]` names `a/b`.
/// Spaces are kept, so `a /` becomes `a `.
pub fn remove_boundary_slashes(name: &str) -> &str {
    let name = name.strip_prefix('/').unwrap_or(name);
    name.strip_suffix('/').unwrap_or(name)
}

/// The namespace parent of a page name, as Logseq's file parser splits it: the text before
/// the last `/`. A space before that slash stays, so the parent of
/// `MacOS /Applications Folder` is `MacOS `, which Logseq keeps apart from `MacOS`.
pub fn namespace_parent(name: &str) -> Option<&str> {
    name.rsplit_once('/').map(|(parent, _)| parent)
}

/// Each namespace parent of a page title, shortest first, as Logseq's file parser makes a
/// page for each one (`split-namespace-pages` in Logseq 0.10.15's
/// `deps/graph-parser/src/logseq/graph_parser/util.cljs`): `a` and `a/b` for `a/b/c`. A blank
/// parent, such as the one before a leading slash, is left out.
pub fn title_parents(title: &str) -> impl Iterator<Item = &str> {
    title
        .match_indices('/')
        .map(move |(end, _)| &title[..end])
        .filter(|parent| !parent.trim().is_empty())
}

/// Whether a name starts or ends with a space. Logseq keeps those spaces in a page
/// reference, so `[[Release Notes ]]` names `Release Notes `, and in a
/// [`namespace_parent`]. A page title has none, so such a name never names a garden page.
pub fn has_outer_space(name: &str) -> bool {
    name.len() != name.trim().len()
}

/// The lookup key Logseq gives a name as written: [`lookup_key`] without trimming the
/// spaces at its ends, so `Release Notes `, ` Release Notes` and `Release Notes` get three
/// different keys. For a name without such spaces it is [`lookup_key`].
pub fn reference_key(name: &str) -> String {
    if !has_outer_space(name) {
        return lookup_key(name);
    }
    let name = name.strip_prefix('/').unwrap_or(name);
    let name = name.strip_suffix('/').unwrap_or(name);
    name.to_lowercase().nfc().collect()
}

/// Extract aliases from the last leading `alias` property.
///
/// The value's names are [`linkable_property_names`]. Quoted values remain literal,
/// including the quotes, and a value with no names, such as one formatted span, remains
/// one literal name. Nested properties and `aliases` metadata do not supply aliases.
/// Returned names are sorted, normalized and deduplicated, omitting blanks and the page
/// itself.
pub fn page_aliases(document: &GardenDocument, title: &str) -> Vec<String> {
    let title = lookup_key(title);
    alias_names(document)
        .into_iter()
        .map(|name| lookup_key(&name))
        .filter(|name| !name.is_empty() && name != &title)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Aliases as the author spelled them, one per lookup key.
///
/// Uses the same property rules as [`page_aliases`], omitting blanks and the page itself.
/// An alias written twice in different case keeps its first position and, as in Logseq, its
/// last spelling: `alias:: [[homebrew]], [[Homebrew]]` gives `Homebrew`.
///
/// When the garden's files write the name in another case, the spelling is the one Logseq
/// gives the name, which [`crate::garden::load_garden`] records in
/// [`GardenDocument::title_spellings`]: that of the first file Logseq reads that refers to the
/// name.
pub fn page_alias_spellings(document: &GardenDocument, title: &str) -> Vec<String> {
    let title = lookup_key(title);
    let mut spellings: Vec<String> = Vec::new();
    for name in alias_names(document) {
        let name = name.trim().to_owned();
        let key = lookup_key(&name);
        if key.is_empty() || key == title {
            continue;
        }
        match spellings.iter().position(|seen| lookup_key(seen) == key) {
            Some(position) => spellings[position] = name,
            None => spellings.push(name),
        }
    }
    for spelling in &mut spellings {
        if let Some(respelled) = document.title_spellings.get(&lookup_key(spelling)) {
            spelling.clone_from(respelled);
        }
    }
    spellings
}

/// The names of the leading `alias` value as written, in written order.
pub(crate) fn alias_names(document: &GardenDocument) -> Vec<String> {
    leading_names(document, "alias")
}

/// The names of the leading `tags` value as written, in written order: the page's tags, as
/// Logseq reads them. A `tags::` on a later block tags that block, not the page.
pub(crate) fn tag_names(document: &GardenDocument) -> Vec<String> {
    leading_names(document, "tags")
}

/// The names of the last `key` property of the page's first block, read as Logseq reads an
/// `alias::` or `tags::` value. A value with no names, such as a quoted one, is one literal
/// name.
fn leading_names(document: &GardenDocument, key: &str) -> Vec<String> {
    let Some(Block::Properties { props, .. }) = document.parsed.blocks.first() else {
        return Vec::new();
    };
    let Some(property) = props
        .iter()
        .rev()
        .find(|property| property.0.eq_ignore_ascii_case(key))
    else {
        return Vec::new();
    };
    let value = property.1.trim();
    let names = linkable_property_names(value);
    if names.is_empty() && !value.is_empty() {
        return vec![value.to_owned()];
    }
    names
}

/// The pages Logseq creates in every graph, spelled as Logseq spells them: the task
/// markers, the priorities and three pages of its own (`built-in-pages-names` in
/// Logseq's `logseq.db.default`).
const BUILT_IN_PAGE_TITLES: [&str; 16] = [
    "NOW",
    "LATER",
    "DOING",
    "DONE",
    "CANCELED",
    "CANCELLED",
    "IN-PROGRESS",
    "TODO",
    "WAIT",
    "WAITING",
    "A",
    "B",
    "C",
    "Favorites",
    "Contents",
    "card",
];

/// The pages Logseq creates in every graph, in Logseq's spelling: the task markers, the
/// priorities `A`, `B` and `C`, `Favorites`, `Contents` and `card`
/// ([`built-in-pages-names` in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/default.cljs#L12-L16)).
pub fn built_in_page_titles() -> &'static [&'static str] {
    &BUILT_IN_PAGE_TITLES
}

/// Logseq's own spelling of a page it creates in every graph, such as `C` for `c` or
/// `TODO` for `todo`, when `name` names one of them in any case.
///
/// Logseq creates these pages before it reads a file, so a reference keeps that spelling
/// whatever the reference's case.
pub fn built_in_page_title(name: &str) -> Option<&'static str> {
    // A name such as `A ` for `A /Notes` or `[[A ]]` is a page of its own, not `A`.
    let key = reference_key(name);
    BUILT_IN_PAGE_TITLES
        .iter()
        .copied()
        .find(|title| lookup_key(title) == key)
}

/// Whether Logseq reads a property's value as a list of page names: `alias`, `aliases`
/// and `tags`, in any case.
pub fn is_linkable_property(name: &str) -> bool {
    ["alias", "aliases", "tags"]
        .iter()
        .any(|linkable| name.trim().eq_ignore_ascii_case(linkable))
}

/// The page names in an `alias::`, `aliases::` or `tags::` value, as Logseq's file
/// parser reads them, in written order without repeats.
///
/// A page reference `[[Name]]`, a tag `#name` or `#[[Name]]`, and a nested reference
/// `[[Outer [[Inner]] Name]]`, which names `Outer [[Inner]] Name` only, each supply one
/// name, and plain text between them supplies its comma-separated parts, split on ASCII
/// or full-width commas. Code, formatted spans and other links supply nothing, and a
/// value in double quotes supplies nothing.
pub fn linkable_property_names(value: &str) -> Vec<String> {
    let value = value.trim();
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        return Vec::new();
    }
    let mut names: Vec<String> = Vec::new();
    let mut push = |name: &str| {
        let name = name.trim();
        if !name.is_empty() && !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    };
    for inline in lsdoc::inline(value, "markdown") {
        match &inline {
            Inline::Plain { text, .. } => text.split([',', '，']).for_each(&mut push),
            Inline::Tag { children, .. } => {
                // Logseq takes a tag's first part: its text, or the reference it wraps.
                match children.first() {
                    Some(Inline::Plain { text, .. }) => push(text),
                    Some(other) => {
                        if let Some(name) = reference_name(other) {
                            push(&name);
                        }
                    }
                    None => {}
                }
            }
            other => {
                if let Some(name) = reference_name(other) {
                    push(&name);
                }
            }
        }
    }
    names
}

/// The page a direct or nested page reference names.
fn reference_name(inline: &Inline) -> Option<String> {
    match inline {
        Inline::Link {
            url: Url::PageRef { v },
            image: false,
            ..
        } => Some(v.clone()),
        Inline::NestedLink { content, .. } => content
            .strip_prefix("[[")
            .and_then(|inner| inner.strip_suffix("]]"))
            .map(str::to_owned),
        _ => None,
    }
}

/// Deterministic lookup over caller-supplied stored-page identifiers.
///
/// A caller controls which documents enter the index. Publishing inserts only
/// visible selected pages. A name that is a page's title names that page, even when other
/// pages list it as an alias, because Logseq keeps one page per name and records the alias
/// on that page. When that page holds no text and one other page lists the name as an
/// alias, the name names the other page, as Logseq's links open the alias's source page
/// (`get-redirect-page-name` in Logseq's `frontend.db.model`). Pages that share a title, or
/// that share an alias no page has as its title, remain distinct candidates; repeated
/// claims by one identifier are unique.
///
/// Pages with no source file, generated namespace pages and reference-only pages, form a
/// second layer that only [`Self::link`] reads, so page references, tags and page-valued
/// properties reach them while alias, embed, block reference and homepage lookups, which use
/// [`Self::candidates`], keep to pages with a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageNameIndex<T> {
    titles: BTreeMap<String, Vec<T>>,
    aliases: BTreeMap<String, Vec<T>>,
    /// Pages that hold no text.
    empty: BTreeSet<T>,
    journals: BTreeMap<JournalDate, Vec<T>>,
    journal_formats: JournalFormats,
    /// Pages with no file, by [`reference_key`] of their title: identifier, kind and title.
    generated: BTreeMap<String, (T, Generated, String)>,
    /// Reference-only journals, by date: the key of their entry in `generated`.
    generated_journals: BTreeMap<JournalDate, String>,
}

impl<T> Default for PageNameIndex<T> {
    fn default() -> Self {
        Self {
            titles: BTreeMap::new(),
            aliases: BTreeMap::new(),
            empty: BTreeSet::new(),
            journals: BTreeMap::new(),
            journal_formats: JournalFormats::default(),
            generated: BTreeMap::new(),
            generated_journals: BTreeMap::new(),
        }
    }
}

/// What a page with no source file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Generated {
    /// A namespace page for a prefix of published titles.
    Namespace,
    /// A page that exists because published blocks name it.
    Reference,
}

/// Where a page reference, tag or page-valued property leads.
#[derive(Debug, PartialEq, Eq)]
pub enum Link<'a, T> {
    /// A page with a file, by its title, alias or journal date.
    Page(&'a T),
    /// A page with no file, with its kind and title.
    Generated(&'a T, Generated, &'a str),
    /// Two or more pages with a file answer to the name.
    Ambiguous,
    /// No published page answers to the name.
    Missing,
}

impl<T> Clone for Link<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Link<'_, T> {}

impl<'a, T> Link<'a, T> {
    /// The page the name leads to, when exactly one does.
    pub fn target(self) -> Option<&'a T> {
        match self {
            Self::Page(id) | Self::Generated(id, _, _) => Some(id),
            Self::Ambiguous | Self::Missing => None,
        }
    }
}

impl<T: Ord + Clone> PageNameIndex<T> {
    /// An empty index that reads journal references with the garden's formats.
    pub fn with_journal_formats(journal_formats: JournalFormats) -> Self {
        Self {
            journal_formats,
            ..Self::default()
        }
    }

    /// Insert the title and leading aliases for one stored page.
    pub fn insert(&mut self, id: T, title: &str, document: &GardenDocument) {
        let key = lookup_key(title);
        if !key.is_empty() {
            insert_sorted(self.titles.entry(key).or_default(), id.clone());
        }
        if is_empty_page(document) {
            self.empty.insert(id.clone());
        }
        for name in page_aliases(document, title) {
            insert_sorted(self.aliases.entry(name).or_default(), id.clone());
        }
    }

    /// Take out what [`Self::insert`] and [`Self::insert_journal`] added for one page, given
    /// the title, document and journal date they were called with.
    pub fn remove(
        &mut self,
        id: &T,
        title: &str,
        document: &GardenDocument,
        journal: Option<JournalDate>,
    ) {
        fn take<K: Ord, T: Ord>(map: &mut BTreeMap<K, Vec<T>>, key: K, id: &T) {
            if let Some(ids) = map.get_mut(&key) {
                if let Ok(position) = ids.binary_search(id) {
                    ids.remove(position);
                }
                if ids.is_empty() {
                    map.remove(&key);
                }
            }
        }
        take(&mut self.titles, lookup_key(title), id);
        self.empty.remove(id);
        for name in page_aliases(document, title) {
            take(&mut self.aliases, name, id);
        }
        if let Some(date) = journal {
            take(&mut self.journals, date, id);
        }
    }

    /// Let references written as `date` in any accepted journal format find `id`.
    ///
    /// Insert the journal's title and aliases with [`Self::insert`] as well.
    pub fn insert_journal(&mut self, id: T, date: JournalDate) {
        insert_sorted(self.journals.entry(date).or_default(), id);
    }

    /// Return sorted distinct candidates: empty means unavailable, one is unique,
    /// and multiple candidates are ambiguous. The pages titled with the query come first:
    /// when there are any, the pages that list the query as an alias are left out, unless
    /// the titled page holds no text and exactly one page lists the query as an alias. A
    /// query that names no title or alias falls back to the journal with the date it
    /// spells, as Logseq resolves `[[Feb 1st, 2025]]`. No filesystem access is performed.
    pub fn candidates(&self, query: &str) -> &[T] {
        let key = lookup_key(query);
        let aliases = self.aliases.get(&key).map(Vec::as_slice);
        if let Some(titled) = self.titles.get(&key) {
            return match (titled.as_slice(), aliases) {
                ([page], Some(source @ [_])) if self.empty.contains(page) => source,
                _ => titled,
            };
        }
        if let Some(candidates) = aliases {
            return candidates;
        }
        parse_journal_reference(query, &self.journal_formats)
            .and_then(|date| self.journals.get(&date))
            .map_or(&[], Vec::as_slice)
    }

    /// [`Self::candidates`] among the pages `keep` accepts, as if the index held no other.
    pub fn candidates_where(&self, query: &str, keep: impl Fn(&T) -> bool) -> Vec<&T> {
        fn kept<'a, T>(ids: Option<&'a Vec<T>>, keep: &impl Fn(&T) -> bool) -> Vec<&'a T> {
            ids.map_or_else(Vec::new, |ids| ids.iter().filter(|id| keep(id)).collect())
        }
        let kept = |ids| kept(ids, &keep);
        let key = lookup_key(query);
        let aliases = kept(self.aliases.get(&key));
        let titled = kept(self.titles.get(&key));
        if !titled.is_empty() {
            return match (titled.as_slice(), aliases.as_slice()) {
                ([page], [_]) if self.empty.contains(*page) => aliases,
                _ => titled,
            };
        }
        if !aliases.is_empty() {
            return aliases;
        }
        kept(
            parse_journal_reference(query, &self.journal_formats)
                .and_then(|date| self.journals.get(&date)),
        )
    }

    /// [`Self::link`] among the pages with a file that `keep` accepts, as if the index held
    /// no other.
    pub fn link_where(&self, query: &str, keep: impl Fn(&T) -> bool) -> Link<'_, T> {
        let candidates = if has_outer_space(query) {
            Vec::new()
        } else {
            self.candidates_where(query, keep)
        };
        match candidates.as_slice() {
            [page] => Link::Page(page),
            [] => self.generated_link(query),
            _ => Link::Ambiguous,
        }
    }

    fn generated_link(&self, query: &str) -> Link<'_, T> {
        let found = self.generated.get(&reference_key(query)).or_else(|| {
            let date = parse_journal_reference(query, &self.journal_formats)?;
            self.generated.get(self.generated_journals.get(&date)?)
        });
        match found {
            Some((id, kind, title)) => Link::Generated(id, *kind, title),
            None => Link::Missing,
        }
    }

    /// Let page references find a page with no file by `title`, and a reference-only journal
    /// by its date when `date` is given.
    pub fn insert_generated(
        &mut self,
        id: T,
        title: &str,
        kind: Generated,
        date: Option<JournalDate>,
    ) {
        let key = reference_key(title);
        if key.is_empty() {
            return;
        }
        if let Some(date) = date {
            self.generated_journals
                .entry(date)
                .or_insert_with(|| key.clone());
        }
        self.generated
            .entry(key)
            .or_insert_with(|| (id, kind, title.to_owned()));
    }

    /// Take out the page with no file that [`Self::insert_generated`] added for `title`, and
    /// its date.
    pub fn remove_generated(&mut self, title: &str) {
        let key = reference_key(title);
        if self.generated.remove(&key).is_some() {
            self.generated_journals.retain(|_, journal| *journal != key);
        }
    }

    /// Forget every page with no file that `keep` rejects.
    pub fn retain_generated(&mut self, mut keep: impl FnMut(&T) -> bool) {
        self.generated.retain(|_, (id, _, _)| keep(id));
        let generated = &self.generated;
        self.generated_journals
            .retain(|_, key| generated.contains_key(key));
    }

    /// The pages with no file: identifier, kind and title, by lookup key.
    pub fn generated(&self) -> impl Iterator<Item = (&T, Generated, &str)> {
        self.generated
            .values()
            .map(|(id, kind, title)| (id, *kind, title.as_str()))
    }

    /// Where a page reference, tag or page-valued property written as `query` leads: a page
    /// with a file as [`Self::candidates`] finds it, else a page with no file by
    /// [`reference_key`] or, for a name that spells a date, by that date. A name with a space
    /// at either end names no page with a file, as in Logseq.
    pub fn link(&self, query: &str) -> Link<'_, T> {
        let candidates = if has_outer_space(query) {
            &[]
        } else {
            self.candidates(query)
        };
        match candidates {
            [page] => Link::Page(page),
            [] => self.generated_link(query),
            _ => Link::Ambiguous,
        }
    }
}

/// Whether a page holds no text, as Logseq's `page-empty-or-dummy?` decides: its file is
/// empty, or holds one bullet with nothing after the dash.
pub(crate) fn is_empty_page(document: &GardenDocument) -> bool {
    let mut lines = document
        .source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());
    matches!((lines.next(), lines.next()), (None, _) | (Some("-"), None))
}

fn insert_sorted<T: Ord>(candidates: &mut Vec<T>, id: T) {
    if let Err(position) = candidates.binary_search(&id) {
        candidates.insert(position, id);
    }
}

/// One name in a page's alias row: the name as shown, the page it opens, and whether the
/// page's own `alias::` value wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasEntry<T> {
    /// The name as the author wrote it, or the title of the page it names.
    pub name: String,
    /// The page the name opens.
    pub page: T,
    /// True when the page's own `alias::` value holds the name; false when the name comes
    /// from another page's `alias::` value.
    pub authored: bool,
}

/// Logseq's alias relation among caller-supplied pages, for the `alias` row of a page's
/// properties.
///
/// Logseq links a page to each of its aliases, and each alias to the page and to the
/// page's other aliases. A page's alias group holds every name one or two links away in
/// either direction (`page-alias-set` and the `alias` rule in Logseq's `frontend.db.model`
/// and `logseq.db.rules`), so it also holds the pages that name this page as their alias.
/// Only the pages the caller inserts take part, so a withheld page adds no name.
#[derive(Debug, Clone)]
pub struct AliasGroups<T> {
    /// Lookup key of a title to the page's identifier and title.
    pages: BTreeMap<String, (T, String)>,
    /// Identifier to the lookup key of the page's title.
    keys: BTreeMap<T, String>,
    /// Identifier to the names of the page's own `alias::` value, in property order.
    own: BTreeMap<T, Vec<String>>,
    /// Lookup key of an alias to its first spelling.
    spellings: BTreeMap<String, String>,
    /// Lookup key of an alias to the sorted identifiers of the pages that claim it.
    claims: BTreeMap<String, Vec<T>>,
    /// Alias links, by lookup key, in both directions.
    out: BTreeMap<String, BTreeSet<String>>,
    into: BTreeMap<String, BTreeSet<String>>,
}

impl<T> Default for AliasGroups<T> {
    fn default() -> Self {
        Self {
            pages: BTreeMap::new(),
            keys: BTreeMap::new(),
            own: BTreeMap::new(),
            spellings: BTreeMap::new(),
            claims: BTreeMap::new(),
            out: BTreeMap::new(),
            into: BTreeMap::new(),
        }
    }
}

impl<T: Ord + Clone> AliasGroups<T> {
    /// Add one page with its title and leading `alias::` value.
    pub fn insert(&mut self, id: T, title: &str, document: &GardenDocument) {
        let page = lookup_key(title);
        if page.is_empty() {
            return;
        }
        self.pages
            .entry(page.clone())
            .or_insert_with(|| (id.clone(), title.to_owned()));
        self.keys.insert(id.clone(), page.clone());
        let spellings = page_alias_spellings(document, title);
        let aliases: Vec<String> = spellings.iter().map(|name| lookup_key(name)).collect();
        // Logseq lists every name the value holds once, in any case, including the page's
        // own title; it links only the other names to the page.
        let mut seen = BTreeSet::new();
        let shown = alias_names(document)
            .into_iter()
            .map(|name| name.trim().to_owned())
            .filter(|name| !lookup_key(name).is_empty() && seen.insert(lookup_key(name)))
            .collect();
        for (alias, spelling) in aliases.iter().zip(&spellings) {
            self.spellings
                .entry(alias.clone())
                .or_insert_with(|| spelling.clone());
            insert_sorted(self.claims.entry(alias.clone()).or_default(), id.clone());
            self.link(&page, alias);
            self.link(alias, &page);
            for other in aliases.iter().filter(|other| *other != alias) {
                self.link(alias, other);
            }
        }
        self.own.insert(id, shown);
    }

    /// The lookup keys of the names Logseq's file parser records as the page's aliases, its
    /// `:block/alias` (`extract-page-alias-and-tags` in Logseq's
    /// `logseq.graph-parser.extract`), sorted: the names of the page's own `alias::` value,
    /// and for each page whose `alias::` value names this page, that page and the other
    /// names of its value. So `pages/brew.md` with `alias:: [[Homebrew]]` gives the page
    /// `Homebrew` the alias `brew`.
    pub fn stored_aliases(&self, id: &T) -> Vec<String> {
        let Some(page) = self.keys.get(id) else {
            return Vec::new();
        };
        self.out
            .get(page)
            .into_iter()
            .flatten()
            .filter(|key| *key != page)
            .cloned()
            .collect()
    }

    /// The other inserted pages in the page's alias group, by identifier: the pages whose
    /// titles are names one or two alias links away, as Logseq's `page-alias-set` finds
    /// them. Logseq lists the blocks that refer to any of them among the page's linked
    /// references.
    pub fn group_pages(&self, id: &T) -> Vec<T> {
        let Some(page) = self.keys.get(id) else {
            return Vec::new();
        };
        let mut pages: Vec<T> = self
            .group(page)
            .into_iter()
            .filter_map(|key| self.pages.get(key))
            .map(|(other, _)| other.clone())
            .filter(|other| other != id)
            .collect();
        pages.sort();
        pages.dedup();
        pages
    }

    /// Every name one or two alias links away from the page's lookup key, in either
    /// direction, without the key itself (the `alias` rule in Logseq's `logseq.db.rules`).
    fn group(&self, page: &String) -> BTreeSet<&String> {
        let out = |key: &str| self.out.get(key).into_iter().flatten();
        let into = |key: &str| self.into.get(key).into_iter().flatten();
        let mut group: BTreeSet<&String> = out(page).chain(into(page)).collect();
        group.extend(out(page).flat_map(|key| out(key)));
        group.extend(into(page).flat_map(|key| into(key)));
        group.remove(page);
        group
    }

    fn link(&mut self, from: &str, to: &str) {
        self.out
            .entry(from.to_owned())
            .or_default()
            .insert(to.to_owned());
        self.into
            .entry(to.to_owned())
            .or_default()
            .insert(from.to_owned());
    }

    /// The names Logseq lists in the `alias` row of page `id`: the names of the page's own
    /// `alias::` value as written, in property order and once in any case, then the other
    /// names in its alias group, by lookup key. A name that spells the page's own title opens
    /// the page.
    ///
    /// A name opens the page with that title when one was inserted. Otherwise it opens the
    /// page that claims it as an alias: page `id` itself when it does, or else the first
    /// claiming page in the alias group. Two pages that claim the same alias are both in
    /// each other's group, so neither page drops the name.
    pub fn entries(&self, id: &T) -> Vec<AliasEntry<T>> {
        let Some(page) = self.keys.get(id) else {
            return Vec::new();
        };
        let group = self.group(page);
        let target = |key: &str| -> Option<T> {
            if let Some((target, _)) = self.pages.get(key) {
                return Some(target.clone());
            }
            let claims = self.claims.get(key)?;
            if claims.contains(id) {
                return Some(id.clone());
            }
            claims
                .iter()
                .find(|claim| self.keys.get(*claim).is_some_and(|key| group.contains(key)))
                .or(claims.first())
                .cloned()
        };
        let mut seen = BTreeSet::new();
        let mut entries = Vec::new();
        for name in self.own.get(id).into_iter().flatten() {
            let key = lookup_key(name);
            let target = if &key == page {
                Some(id.clone())
            } else {
                target(&key)
            };
            if seen.insert(key)
                && let Some(target) = target
            {
                entries.push(AliasEntry {
                    name: name.clone(),
                    page: target,
                    authored: true,
                });
            }
        }
        seen.insert(page.clone());
        for key in &group {
            if !seen.insert((*key).clone()) {
                continue;
            }
            let name = self
                .pages
                .get(*key)
                .map(|(_, title)| title)
                .or_else(|| self.spellings.get(*key));
            if let (Some(name), Some(target)) = (name, target(key)) {
                entries.push(AliasEntry {
                    name: name.clone(),
                    page: target,
                    authored: false,
                });
            }
        }
        entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(source: &str) -> GardenDocument {
        GardenDocument {
            relative_path: "pages/x.md".into(),
            kind: crate::garden::DocumentKind::Page,
            source: source.to_owned(),
            parsed: lsdoc::parse_to_projection(source),
            title_spellings: BTreeMap::new(),
        }
    }

    #[test]
    fn links_reach_pages_with_no_file_while_candidates_keep_to_files() {
        let mut names = PageNameIndex::default();
        names.insert("p-deno.html".to_owned(), "Deno", &page("- text\n"));
        names.insert_generated("p-ai.html".to_owned(), "AI", Generated::Namespace, None);
        names.insert_generated(
            "p-deploy.html".to_owned(),
            "Deno Deploy",
            Generated::Reference,
            None,
        );
        names.insert_generated(
            "p-macos.html".to_owned(),
            "MacOS ",
            Generated::Reference,
            None,
        );
        names.insert_generated(
            "p-nov.html".to_owned(),
            "Nov 18th, 2024",
            Generated::Reference,
            JournalDate::new(2024, 11, 18),
        );
        assert_eq!(names.link("deno").target().unwrap(), "p-deno.html");
        assert_eq!(
            names.link("deno deploy"),
            Link::Generated(
                &"p-deploy.html".to_owned(),
                Generated::Reference,
                "Deno Deploy"
            )
        );
        assert_eq!(
            names.link("ai"),
            Link::Generated(&"p-ai.html".to_owned(), Generated::Namespace, "AI")
        );
        // A space at an end keeps the name apart; another date spelling finds the journal.
        assert_eq!(names.link("MacOS ").target().unwrap(), "p-macos.html");
        assert_eq!(names.link("MacOS"), Link::Missing);
        assert_eq!(names.link("2024-11-18").target().unwrap(), "p-nov.html");
        // Homepage, alias and embed lookups see files only.
        assert!(names.candidates("AI").is_empty() && names.candidates("Deno Deploy").is_empty());
        names.retain_generated(|id| id != "p-nov.html");
        assert_eq!(names.link("2024-11-18"), Link::Missing);
    }
}
