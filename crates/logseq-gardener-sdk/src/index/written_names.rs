//! The page names a garden writes in links, tags and page-valued property values.
//!
//! Logseq makes a page for every name a block links, tags or lists in a page-valued property,
//! and for each namespace parent of such a name, whether or not a file holds it
//! ([`page-name->map` in Logseq 0.10.15's graph parser](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L295-L318)).
//! [`GardenIndex::written_page_names`] is that set for the language server: completion and the
//! `{{namespace}}` hover both list pages from it, and the publisher's reference-only pages in
//! [`crate::reference_only`] name the same pages.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::{GardenIndex, PageId, SourceRange, Target};
use crate::first_load::FirstLoad;
use crate::journals::JournalDate;
use crate::page_names::{built_in_page_title, lookup_key, reference_key, remove_boundary_slashes};

/// The entries of `map` whose keys start with `prefix`.
fn under<'m, V>(
    map: &'m BTreeMap<String, V>,
    prefix: &'m str,
) -> impl Iterator<Item = (&'m String, &'m V)> + 'm {
    map.range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
        .take_while(move |(name, _)| name.starts_with(prefix))
}

/// A relative path with `/` separators, as [`FirstLoad`] compares them, without copying a
/// path that has them already.
fn order_key(path: &Path) -> Cow<'_, str> {
    match path.to_string_lossy() {
        Cow::Borrowed(text) if !text.contains('\\') => Cow::Borrowed(text),
        text => Cow::Owned(text.replace('\\', "/")),
    }
}

/// A page that no file holds and that a link, tag or page-valued property value names, or a
/// namespace parent of such a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkOnlyPage {
    /// The spelling Logseq keeps, or the journal title for a name that spells a date.
    pub name: String,
    /// The date, for a journal without a file.
    pub journal: Option<JournalDate>,
}

/// The last answer of [`GardenIndex::link_only_pages`], which the index clears when a
/// document's title, aliases or written names change. Two caches always compare equal, as
/// the cache holds nothing the rest of the index does not.
#[derive(Debug, Default)]
pub(super) struct LinkOnlyCache(Mutex<Option<Arc<Vec<LinkOnlyPage>>>>);

impl LinkOnlyCache {
    pub(super) fn clear(&self) {
        *self.0.lock().unwrap_or_else(|poison| poison.into_inner()) = None;
    }
}

impl PartialEq for LinkOnlyCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// The garden's [`FirstLoad`], which the index lists again after a file it holds was
/// created or deleted. Two caches always compare equal, as the cache holds nothing the
/// garden's files do not.
#[derive(Debug, Default)]
pub(super) struct FirstLoadCache(Mutex<Option<Arc<FirstLoad>>>);

impl FirstLoadCache {
    pub(super) fn clear(&self) {
        *self.0.lock().unwrap_or_else(|poison| poison.into_inner()) = None;
    }
}

impl PartialEq for FirstLoadCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl GardenIndex {
    /// Each page name that a link, tag or page-valued property value writes, and each
    /// namespace parent of one, by its lookup key, in the spelling Logseq keeps, as
    /// `link_spelling` gives it. A name with a space at either end is left out, as Logseq
    /// keeps it apart from every page.
    pub fn written_page_names(&self) -> BTreeMap<String, String> {
        self.written_names_in(self.page_links.keys(), &BTreeSet::new())
    }

    /// The written page names that no file answers to: no page title, alias or journal file
    /// has the name. A name that spells a date takes the garden's journal title for that
    /// date, as Logseq titles the journal. Sorted by lookup key, one per page.
    pub fn link_only_pages(&self) -> Arc<Vec<LinkOnlyPage>> {
        let mut cached = self
            .link_only
            .0
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        cached
            .get_or_insert_with(|| Arc::new(self.find_link_only_pages()))
            .clone()
    }

    /// [`Self::link_only_pages`] as if the documents `without` were not in the garden: they
    /// write no page names and give no page a title or an alias.
    pub(super) fn link_only_pages_without(
        &self,
        without: &BTreeSet<PathBuf>,
    ) -> Arc<Vec<LinkOnlyPage>> {
        if without.is_empty() {
            return self.link_only_pages();
        }
        let keys = self
            .page_links
            .iter()
            .filter(|(_, writers)| writers.iter().any(|path| !without.contains(&**path)))
            .map(|(key, _)| key);
        Arc::new(self.link_only_pages_in(self.written_names_in(keys, without), without))
    }

    fn find_link_only_pages(&self) -> Vec<LinkOnlyPage> {
        self.link_only_pages_in(self.written_page_names(), &BTreeSet::new())
    }

    fn link_only_pages_in(
        &self,
        written: BTreeMap<String, String>,
        without: &BTreeSet<PathBuf>,
    ) -> Vec<LinkOnlyPage> {
        let mut found = BTreeMap::new();
        for (key, name) in written {
            match self.page_id_without(&name, without) {
                PageId::Journal(date) => {
                    let title = self.journal_title(date);
                    found.entry(lookup_key(&title)).or_insert(LinkOnlyPage {
                        name: title,
                        journal: Some(date),
                    });
                }
                PageId::Name(_) => {
                    found.entry(key).or_insert(LinkOnlyPage {
                        name,
                        journal: None,
                    });
                }
                _ => {}
            }
        }
        found.into_values().collect()
    }

    /// The pages Logseq makes for property keys that no file, alias or link answers to: one
    /// for each key a property line writes, named as [`Self::property_page`] names it,
    /// leaving out Logseq's built-in keys, such as `id`, `alias` and `collapsed`, and the keys
    /// `:property-pages/excludelist` names
    /// ([`get-page-refs-from-property-names` in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L134-L149)).
    /// Empty when `:property-pages/enabled?` is false. Sorted by name.
    pub fn property_key_pages(&self) -> Vec<String> {
        self.property_key_pages_without(&BTreeSet::new())
    }

    /// [`Self::property_key_pages`] as if the documents `without` gave no page a title or an
    /// alias.
    pub(super) fn property_key_pages_without(&self, without: &BTreeSet<PathBuf>) -> Vec<String> {
        let found: BTreeSet<String> = self
            .property_keys()
            .filter_map(|(key, _)| self.property_key_page(key))
            .filter(|name| matches!(self.page_id_without(name, without), PageId::Name(_)))
            .collect();
        found.into_iter().collect()
    }

    /// The page Logseq makes for a property key and gives each block that writes the key a
    /// reference to: `None` for a built-in key, a key or page in
    /// `:property-pages/excludelist`, and every key when property pages are off.
    pub fn property_key_page(&self, key: &str) -> Option<String> {
        let excluded = &self.settings.property_pages_excluded;
        if !crate::graph::property_page(key) || excluded.iter().any(|name| name == key) {
            return None;
        }
        let name = self.property_page(key)?;
        (!excluded.contains(&name)).then_some(name)
    }

    /// The property keys whose [`Self::property_key_page`] is `page`.
    pub fn property_keys_of(&self, page: &PageId) -> Vec<String> {
        self.property_keys()
            .filter(|(key, _)| {
                self.property_key_page(key)
                    .is_some_and(|name| &self.page_id(&name) == page)
            })
            .map(|(key, _)| key.to_owned())
            .collect()
    }

    /// Where each file falls in the Logseq app's first load of the garden.
    pub(super) fn first_load(&self) -> Arc<FirstLoad> {
        let mut cached = self
            .first_load
            .0
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        cached
            .get_or_insert_with(|| Arc::new(FirstLoad::read(&self.root, &self.hidden)))
            .clone()
    }

    /// Forget the garden's first load when the file at `path` now exists and the load left it
    /// out, or the load read it and it is gone.
    pub(super) fn first_load_saw(&self, path: &Path) {
        let mut cached = self
            .first_load
            .0
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if let Some(load) = cached.as_ref()
            && load.reads(&order_key(path)) != self.root.join(path).is_file()
        {
            *cached = None;
        }
    }

    /// The spelling Logseq gives the page name `key`, without the slashes Logseq drops from
    /// its ends, leaving out what the documents `without` write. As in the Logseq app's first
    /// load of the garden, of the documents that refer to the page, the one in the earliest
    /// batch, and within that batch the last one read, spells it ([`FirstLoad::spelling_order`]).
    /// A document refers to the page when it writes the name, a longer name
    /// under it, such as `Zsh/Init/File` for `zsh`, a property key whose page it is, such
    /// as `author::` for `author`, which Logseq names in lower case, or when its own title
    /// sits under the name, as `pages/zsh___Init.md` does for `zsh`. That
    /// document gives the spelling its parser keeps, which the index records when it reads
    /// the document ([`super::IndexedDocument::kept_spellings`]). `None` when no document refers to
    /// the page, and for a name with a space at either end, which Logseq keeps apart from
    /// every page title. A page Logseq creates in every graph, such as `NOW`, keeps Logseq's
    /// spelling.
    pub(super) fn link_spelling(&self, key: &str, without: &BTreeSet<PathBuf>) -> Option<String> {
        let child = format!("{key}/");
        let by_property = self
            .property_writers
            .get(key)
            .filter(|_| self.property_key_page(key).as_deref() == Some(key));
        let first = self
            .page_links
            .get(key)
            .into_iter()
            .chain(under(&self.page_links, &child).map(|(_, writers)| writers))
            .chain(self.title_parents.get(key))
            .chain(by_property)
            .flatten()
            .filter(|path| !without.contains(&***path));
        let load = self.first_load();
        let first = first.min_by(|a, b| load.spelling_order(&order_key(a), &order_key(b)))?;
        let document = self.documents.get(&**first)?;
        // Logseq creates its own pages, such as `NOW`, before it reads any file.
        if let Some(title) = built_in_page_title(key) {
            return Some(title.to_owned());
        }
        document.kept_spellings.get(key).map(str::to_owned)
    }

    /// The spelling Logseq gives `parent`, a namespace parent of a page title that no file
    /// holds: [`Self::link_spelling`], which takes the titles under it as references, or else the parent as
    /// written, leaving out what the documents `without` write.
    pub(super) fn parent_spelling(&self, parent: &str, without: &BTreeSet<PathBuf>) -> String {
        self.link_spelling(&reference_key(parent), without)
            .unwrap_or_else(|| parent.to_owned())
    }

    /// The names of [`Self::written_page_names`] among the page names `keys` and their
    /// namespace parents, leaving out what the documents `without` write.
    pub(super) fn written_names_in<'a>(
        &self,
        keys: impl Iterator<Item = &'a String>,
        without: &BTreeSet<PathBuf>,
    ) -> BTreeMap<String, String> {
        let mut found = BTreeMap::new();
        let mut tried = HashSet::new();
        for key in keys {
            // Lower-casing keeps each slash, so a parent's key is the start of the key. A
            // space before a slash stays in the parent's name, as in Logseq.
            let ends = key.match_indices('/').map(|(end, _)| end);
            for end in ends.chain([key.len()]) {
                let part = &key[..end];
                if part.trim().is_empty() || !tried.insert(part) {
                    continue;
                }
                if let Some(spelling) = self.link_spelling(part, without) {
                    found.insert(part.to_owned(), spelling);
                }
            }
        }
        found
    }

    /// The lookup keys of the written page names, among the name of the link, tag or property
    /// value at `range` of the document at `path` and its namespace parents, that nothing else
    /// in the garden writes. A person typing `#fru` has written the name `fru` only where the
    /// cursor is, and completion leaves such a name out.
    pub(super) fn written_only_at(&self, path: &Path, range: &SourceRange) -> BTreeSet<String> {
        let mut only = BTreeSet::new();
        let Some(document) = self.documents.get(path) else {
            return only;
        };
        let Some((at, name)) =
            document
                .occurrences
                .iter()
                .enumerate()
                .find_map(|(at, occurrence)| match &occurrence.target {
                    Target::Page(name)
                        if occurrence.range.start <= range.end
                            && range.start <= occurrence.range.end =>
                    {
                        Some((at, name))
                    }
                    _ => None,
                })
        else {
            return only;
        };
        // The keys the document writes elsewhere than at the cursor.
        let own: BTreeSet<String> = document
            .occurrences
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .filter_map(|(_, occurrence)| match &occurrence.target {
                Target::Page(name) => Some(reference_key(name)),
                _ => None,
            })
            .collect();
        let name = remove_boundary_slashes(name);
        let ends = name.match_indices('/').map(|(end, _)| end);
        for end in ends.chain([name.len()]) {
            let key = lookup_key(&name[..end]);
            let child = format!("{key}/");
            let elsewhere = self
                .page_links
                .range(key.clone()..)
                .take_while(|(written, _)| written.starts_with(&key))
                .filter(|(written, _)| **written == key || written.starts_with(&child))
                .any(|(written, writers)| {
                    writers.iter().any(|writer| &**writer != path) || own.contains(written)
                });
            if !elsewhere {
                only.insert(key);
            }
        }
        only
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use super::GardenIndex;
    use crate::page_names::reference_key;
    use crate::reference_only;

    /// The publisher's reference-only pages of a garden that publishes every file, by key,
    /// with their titles. With `property_pages`, the property keys make pages too.
    fn published(index: &GardenIndex, property_pages: bool) -> BTreeMap<String, String> {
        let documents: Vec<_> = index
            .documents
            .values()
            .map(|document| &document.document)
            .collect();
        reference_only::find(
            &documents,
            &documents,
            &index.first_load(),
            &|name| {
                !matches!(
                    index.page_id(name),
                    super::PageId::Name(_) | super::PageId::Journal(_)
                )
            },
            &index.journal_formats,
            &[],
            &|key| {
                property_pages
                    .then(|| index.property_key_page(key))
                    .flatten()
            },
        )
        .into_iter()
        .map(|name| (name.key, name.title))
        .collect()
    }

    /// The language server's link-only pages, by key, with their names.
    fn link_only(index: &GardenIndex) -> BTreeMap<String, String> {
        index
            .link_only_pages()
            .iter()
            .map(|page| (reference_key(&page.name), page.name.clone()))
            .collect()
    }

    /// The pages the language server and the publisher both list, spelled differently.
    fn spelled_apart(index: &GardenIndex) -> Vec<(String, String)> {
        let titles = published(index, true);
        link_only(index)
            .into_iter()
            .filter_map(|(key, name)| {
                let title = titles.get(&key)?;
                (*title != name).then(|| (name, title.clone()))
            })
            .collect()
    }

    #[test]
    fn the_language_server_and_the_publisher_agree_on_link_only_pages() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/lsp-garden");
        let index = GardenIndex::load(root).unwrap();
        let link_only: Vec<String> = link_only(&index).into_keys().collect();
        assert!(
            link_only.contains(&"fruit/quince".to_owned()),
            "{link_only:?}"
        );
        assert!(link_only.contains(&"sweet".to_owned()), "{link_only:?}");
        let published: Vec<String> = published(&index, false).into_keys().collect();
        assert_eq!(link_only, published);
        assert_eq!(spelled_apart(&index), Vec::<(String, String)>::new());
    }

    /// The same agreement on a real garden: `LSG_AGREEMENT_GARDEN=<garden> cargo test --release
    /// -p logseq-gardener-sdk agree_on_a_real_garden -- --ignored`.
    #[test]
    #[ignore = "needs a garden named by LSG_AGREEMENT_GARDEN"]
    fn the_language_server_and_the_publisher_agree_on_a_real_garden() {
        let root =
            std::env::var("LSG_AGREEMENT_GARDEN").expect("LSG_AGREEMENT_GARDEN names a garden");
        let index = GardenIndex::load(root).unwrap();
        let link_only: std::collections::BTreeSet<String> = link_only(&index).into_keys().collect();
        let published: std::collections::BTreeSet<String> =
            published(&index, false).into_keys().collect();
        let only_server: Vec<_> = link_only.difference(&published).take(20).collect();
        let only_publisher: Vec<_> = published.difference(&link_only).take(20).collect();
        assert!(
            only_server.is_empty() && only_publisher.is_empty(),
            "{} link-only pages, {} published; only the server: {only_server:?}; only the publisher: {only_publisher:?}",
            link_only.len(),
            published.len()
        );
        let apart = spelled_apart(&index);
        assert!(apart.is_empty(), "spelled apart: {apart:?}");
    }
}
