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
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::{GardenIndex, PageId, SourceRange, Target};
use crate::block_ids::read_order;
use crate::journals::JournalDate;
use crate::page_names::{lookup_key, reference_key, remove_boundary_slashes};
use crate::title_spellings::last_spellings;

/// A relative path with `/` separators, as [`read_order`] compares them, without copying a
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

impl GardenIndex {
    /// Each page name that a link, tag or page-valued property value writes, and each
    /// namespace parent of one, by its lookup key, in the spelling Logseq keeps: that of the
    /// first document in Logseq's read order that writes it or a property key of that name. A name with a space at either end is left out, as Logseq keeps it apart from
    /// every page.
    pub fn written_page_names(&self) -> BTreeMap<String, String> {
        self.written_names_in(self.page_links.iter())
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

    /// [`Self::link_only_pages`] as if the documents `without` wrote no page names.
    pub(super) fn link_only_pages_without(
        &self,
        without: &BTreeSet<PathBuf>,
    ) -> Arc<Vec<LinkOnlyPage>> {
        if without.is_empty() {
            return self.link_only_pages();
        }
        let others: BTreeMap<&String, BTreeSet<PathBuf>> = self
            .page_links
            .iter()
            .filter(|(_, writers)| writers.iter().any(|path| without.contains(path)))
            .map(|(key, writers)| (key, writers.difference(without).cloned().collect()))
            .collect();
        let links = self
            .page_links
            .iter()
            .map(|(key, writers)| (key, others.get(key).unwrap_or(writers)))
            .filter(|(_, writers)| !writers.is_empty());
        Arc::new(self.link_only_pages_in(self.written_names_in(links)))
    }

    fn find_link_only_pages(&self) -> Vec<LinkOnlyPage> {
        self.link_only_pages_in(self.written_page_names())
    }

    fn link_only_pages_in(&self, written: BTreeMap<String, String>) -> Vec<LinkOnlyPage> {
        let mut found = BTreeMap::new();
        for (key, name) in written {
            match self.page_id(&name) {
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
        let found: BTreeSet<String> = self
            .property_keys()
            .filter_map(|(key, _)| self.property_key_page(key))
            .filter(|name| matches!(self.page_id(name), PageId::Name(_)))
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

    /// The spelling Logseq gives the page name `key` that the documents `writers` write,
    /// without the slashes Logseq drops from its ends. As Logseq does, the first of them in
    /// Logseq's read order ([`crate::block_ids::read_order`]) spells the name, and so does a
    /// document that writes a property key whose page is `key`, such as `author::` for
    /// `author`: Logseq names that page with the key in lower case. Within a document that
    /// writes the name in several spellings, the spelling Logseq's parser keeps wins
    /// ([`crate::title_spellings::last_spellings`]). `None` for a name with a space at either
    /// end, which Logseq keeps apart from every page title.
    pub(super) fn link_spelling<'a>(
        &self,
        key: &str,
        writers: impl IntoIterator<Item = &'a PathBuf>,
    ) -> Option<String> {
        let by_property = self
            .property_writers
            .get(key)
            .filter(|_| self.property_key_page(key).as_deref() == Some(key));
        let earlier = |a: &&PathBuf, b: &&PathBuf| read_order(&order_key(a), &order_key(b));
        let linked_first: Option<&Path> = writers.into_iter().min_by(earlier).map(PathBuf::as_path);
        let property_first: Option<&Path> = by_property
            .and_then(|paths| paths.iter().min_by(earlier))
            .map(PathBuf::as_path);
        let first = match (linked_first, property_first) {
            (Some(a), Some(b)) if read_order(&order_key(b), &order_key(a)).is_lt() => b,
            (Some(a), _) => a,
            (None, b) => b?,
        };
        let document = self.documents.get(first)?;
        let linked = document.page_spellings.get(key);
        let property = by_property.is_some_and(|paths| paths.contains(first));
        match (linked, property) {
            (None, false) => None,
            (None, true) => Some(key.to_owned()),
            (Some(spelling), false) if !document.respelled.contains(key) => Some(spelling.clone()),
            (Some(spelling), _) => {
                last_spellings(&document.document, &HashSet::from([key]), &|name| {
                    self.property_key_page(name)
                })
                .remove(key)
                .or_else(|| Some(spelling.clone()))
            }
        }
    }

    /// The names of [`Self::written_page_names`] that the given entries of `page_links` write.
    pub(super) fn written_names_in<'a>(
        &self,
        links: impl Iterator<Item = (&'a String, &'a BTreeSet<PathBuf>)>,
    ) -> BTreeMap<String, String> {
        let mut found = BTreeMap::new();
        for (key, writers) in links {
            if found.contains_key(key) {
                continue;
            }
            let Some(spelling) = self.link_spelling(key, writers) else {
                continue;
            };
            // An ASCII key lower-cases each part of the spelling to the same bytes, so a part's
            // key is the start of the whole key.
            let ascii = spelling.is_ascii() && key.len() == spelling.len();
            let ends = spelling.match_indices('/').map(|(end, _)| end);
            for end in ends.chain([spelling.len()]) {
                let part = &spelling[..end];
                if part.trim().is_empty() {
                    continue;
                }
                if ascii {
                    if !found.contains_key(&key[..end]) {
                        found.insert(key[..end].to_owned(), part.to_owned());
                    }
                } else {
                    // A space before a slash stays in the parent's name, as in Logseq.
                    found
                        .entry(reference_key(part))
                        .or_insert_with(|| part.to_owned());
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
                    writers.iter().any(|writer| writer != path) || own.contains(written)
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
    use std::path::Path;

    use super::GardenIndex;
    use crate::reference_only;

    /// The publisher's reference-only pages of a garden that publishes every file, by key.
    fn published_keys(index: &GardenIndex) -> Vec<String> {
        let documents: Vec<_> = index
            .documents
            .values()
            .map(|document| &document.document)
            .collect();
        reference_only::find(
            &documents,
            &|name| {
                !matches!(
                    index.page_id(name),
                    super::PageId::Name(_) | super::PageId::Journal(_)
                )
            },
            &index.journal_formats,
            &[],
            &|_| None,
        )
        .into_iter()
        .map(|name| name.key)
        .collect()
    }

    #[test]
    fn the_language_server_and_the_publisher_agree_on_link_only_pages() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/lsp-garden");
        let index = GardenIndex::load(root).unwrap();
        let link_only: Vec<String> = index
            .link_only_pages()
            .iter()
            .map(|page| crate::page_names::reference_key(&page.name))
            .collect();
        assert!(
            link_only.contains(&"fruit/quince".to_owned()),
            "{link_only:?}"
        );
        assert!(link_only.contains(&"sweet".to_owned()), "{link_only:?}");
        assert_eq!(link_only, published_keys(&index));
    }

    /// The same agreement on a real garden: `LSG_AGREEMENT_GARDEN=<garden> cargo test --release
    /// -p logseq-gardener-sdk agree_on_a_real_garden -- --ignored`.
    #[test]
    #[ignore = "needs a garden named by LSG_AGREEMENT_GARDEN"]
    fn the_language_server_and_the_publisher_agree_on_a_real_garden() {
        let root =
            std::env::var("LSG_AGREEMENT_GARDEN").expect("LSG_AGREEMENT_GARDEN names a garden");
        let index = GardenIndex::load(root).unwrap();
        let link_only: std::collections::BTreeSet<String> = index
            .link_only_pages()
            .iter()
            .map(|page| crate::page_names::reference_key(&page.name))
            .collect();
        let published: std::collections::BTreeSet<String> =
            published_keys(&index).into_iter().collect();
        let only_server: Vec<_> = link_only.difference(&published).take(20).collect();
        let only_publisher: Vec<_> = published.difference(&link_only).take(20).collect();
        assert!(
            only_server.is_empty() && only_publisher.is_empty(),
            "{} link-only pages, {} published; only the server: {only_server:?}; only the publisher: {only_publisher:?}",
            link_only.len(),
            published.len()
        );
    }
}
