//! The spelling the Logseq 0.10.15 app gives a page title or alias that files write in
//! another spelling, after it first loads the garden.
//!
//! When Logseq's file parser reads a page's file, it merges the page with every page that
//! the file's blocks refer to, by lower-cased name, and the later references win
//! (`with-ref-pages` in `deps/graph-parser/src/logseq/graph_parser/extract.cljc`). So a file
//! `Solvespace.md` that holds `alias:: [[SolveSpace]]` gets the title `SolveSpace`. Each
//! reference takes the spelling of a page already in the database (`page-name->map` in
//! `deps/graph-parser/src/logseq/graph_parser/block.cljs`): one that Logseq creates in every
//! graph, such as `TODO`, or one that a file in an earlier batch refers to.
//!
//! The app saves the files in batches ([`crate::first_load`]). The page's own file saves its
//! title over the database's spelling, and each file read after it in its batch that refers
//! to the page saves its own spelling over that. So the last of those files spells the page;
//! when the page was in the database before the batch, each of them writes that spelling.
//! A file earlier in the batch is saved before the title, and a file in a later batch keeps
//! the database's spelling. A page that no file after its own refers to keeps the title of
//! its file name or `title::` property.
//!
//! Within a file, the last block that refers to the page gives the spelling. Within one
//! block, Logseq lists the names written in the text from the last to the first, then the
//! namespace parents, so a namespace parent wins, and otherwise the name written first. In the
//! properties before the first bullet, the name written last wins.
//!
//! A name in an `alias::` value that is no page's title is a page without a file: the first
//! file, in [`FirstLoad::spelling_order`], that refers to the name spells it, whether that
//! file lists the name as an alias or refers to it in a block. A property name, such as
//! `runtime::`, refers to the page of that name, spelled in lower case.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::ast::Block;
use crate::first_load::{FirstLoad, slash_path};
use crate::garden::{DocumentKind, GardenDocument};
use crate::graph::property_page;
use crate::page_names::{
    alias_names, built_in_page_title, has_outer_space, is_linkable_property,
    linkable_property_names, lookup_key, namespace_parent, reference_key,
};
use crate::page_titles::{FilenameFormat, page_title};
use crate::references::Contribution;

/// Record in each page's [`GardenDocument::title_spellings`] the spelling the Logseq app's
/// first load gives its title or an alias name when files write it in another spelling, for
/// both filename formats.
///
/// Reading a file's references costs far more than listing the names it writes, which the
/// parse that loading did already holds. So the pass reads the references of a file only
/// when it writes a page's title, and only for a title that some file writes in another
/// spelling or that Logseq spells as one of its own pages.
pub(crate) fn spell_titles_as_logseq(documents: &mut [GardenDocument], first_load: &FirstLoad) {
    // Each page's titles under the two filename formats, by lookup key.
    let titles: Vec<BTreeMap<String, String>> = documents
        .iter()
        .map(|document| {
            if document.kind != DocumentKind::Page {
                return BTreeMap::new();
            }
            [FilenameFormat::Legacy, FilenameFormat::TripleLowbar]
                .into_iter()
                .filter_map(|format| page_title(document, format).ok())
                .map(|title| (lookup_key(&title), title))
                .filter(|(key, _)| !key.is_empty())
                .collect()
        })
        .collect();
    let mut spellings: HashMap<&str, Vec<&str>> = HashMap::new();
    for (key, title) in titles.iter().flatten() {
        spellings.entry(key).or_default().push(title);
    }
    // A title that differs from Logseq's spelling of one of its own pages, and a title that
    // some file writes in another spelling.
    let mut respellable: HashSet<&str> = spellings
        .iter()
        .filter(|(key, titles)| {
            built_in_page_title(key).is_some_and(|name| titles.iter().any(|title| *title != name))
        })
        .map(|(key, _)| *key)
        .collect();
    // The names that the files list as aliases and that are no page's title, by lookup key.
    let alias_keys: HashSet<String> = documents
        .iter()
        .flat_map(alias_names)
        .map(|name| lookup_key(&name))
        .filter(|key| !key.is_empty() && !spellings.contains_key(key.as_str()))
        .collect();
    // The spelling in which each of those names is first written, and the names that some
    // file writes in another spelling.
    let mut alias_seen: HashMap<&str, String> = HashMap::new();
    let mut alias_respellable: HashSet<&str> = HashSet::new();
    // Per file, the page titles and alias names it writes, by lookup key.
    let mut written: Vec<HashSet<&str>> = Vec::with_capacity(documents.len());
    let mut written_aliases: Vec<HashSet<&str>> = Vec::with_capacity(documents.len());
    let mut buffer = String::new();
    for document in documents.iter() {
        let mut here = HashSet::new();
        let mut here_aliases = HashSet::new();
        let mut note_alias = |key: &'_ str, name: &str| {
            if let Some(key) = alias_keys.get(key) {
                here_aliases.insert(key.as_str());
                match alias_seen.get(key.as_str()) {
                    Some(seen) if seen != name => {
                        alias_respellable.insert(key.as_str());
                    }
                    Some(_) => {}
                    None => {
                        alias_seen.insert(key.as_str(), name.to_owned());
                    }
                }
            }
        };
        for_each_written_name(document, true, &mut |name| {
            let key = key_of(name, &mut buffer);
            if let Some((key, titles)) = spellings.get_key_value(key) {
                here.insert(*key);
                if titles.iter().any(|title| *title != name) {
                    respellable.insert(*key);
                }
            } else {
                note_alias(key, name);
            }
        });
        for_each_property_name(document, &mut |name| note_alias(name, name));
        written.push(here);
        written_aliases.push(here_aliases);
    }
    // Where each file falls in the app's first load, and the files that write each title
    // that may be spelled another way.
    let paths: Vec<String> = documents
        .iter()
        .map(|document| slash_path(&document.relative_path))
        .collect();
    let positions: Vec<(usize, usize)> =
        paths.iter().map(|path| first_load.position(path)).collect();
    let mut writers: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, keys) in written.iter().enumerate() {
        for key in keys.iter().filter(|key| respellable.contains(*key)) {
            writers.entry(key).or_default().push(index);
        }
    }
    // The spellings each file gives the titles it writes, read once per file.
    let mut read: HashMap<usize, HashMap<String, String>> = HashMap::new();
    let mut spelling_in = |index: usize, key: &str| -> Option<String> {
        read.entry(index)
            .or_insert_with(|| {
                let wanted: HashSet<&str> = written[index]
                    .iter()
                    .copied()
                    .filter(|key| respellable.contains(key))
                    .collect();
                last_spellings(&documents[index], &wanted, &|_| None)
            })
            .get(key)
            .cloned()
    };
    let ranked = |mut files: Vec<usize>| {
        files.sort_by(|a, b| first_load.spelling_order(&paths[*a], &paths[*b]));
        files
    };
    let mut respelled: Vec<(usize, String, String)> = Vec::new();
    for (index, document) in documents.iter().enumerate() {
        if document.kind != DocumentKind::Page {
            continue;
        }
        let (batch, place) = positions[index];
        for (key, title) in &titles[index] {
            let Some(files) = writers.get(key.as_str()) else {
                continue;
            };
            // The page's own file saves its title over the database's spelling, and the
            // files after it in its batch save theirs over the title. A file in a later
            // batch keeps the database's spelling, and a file earlier in the same batch is
            // saved before the title.
            let after: Vec<usize> = files
                .iter()
                .copied()
                .filter(|&file| {
                    file == index || positions[file].0 == batch && positions[file].1 > place
                })
                .collect();
            let Some(last) = ranked(after)
                .into_iter()
                .find_map(|file| spelling_in(file, key))
            else {
                continue;
            };
            // A page in the database before the batch keeps its spelling, so each of those
            // files writes that one: one that Logseq creates in every graph, such as `TODO`,
            // or one that a file in an earlier batch refers to.
            let before: Vec<usize> = files
                .iter()
                .copied()
                .filter(|&file| positions[file].0 < batch)
                .collect();
            let spelling = match built_in_page_title(key) {
                Some(spelling) => spelling.to_owned(),
                None => ranked(before)
                    .into_iter()
                    .find_map(|file| spelling_in(file, key))
                    .unwrap_or(last),
            };
            if spelling != *title {
                respelled.push((index, key.clone(), spelling));
            }
        }
    }
    for (index, key, spelling) in respelled {
        documents[index].title_spellings.insert(key, spelling);
    }
    // The first file Logseq reads that refers to each alias name written in more than one
    // spelling gives its spelling.
    let mut first_alias: HashMap<String, String> = HashMap::new();
    for index in first_load.ranked(documents.iter()) {
        if first_alias.len() == alias_respellable.len() {
            break;
        }
        let hits: HashSet<&str> = written_aliases[index]
            .iter()
            .copied()
            .filter(|key| alias_respellable.contains(key) && !first_alias.contains_key(*key))
            .collect();
        if hits.is_empty() {
            continue;
        }
        for (key, spelling) in last_spellings(&documents[index], &hits, &|name| {
            property_page(name).then(|| name.to_owned())
        }) {
            first_alias.entry(key).or_insert(spelling);
        }
    }
    for document in documents.iter_mut() {
        for name in alias_names(document) {
            let key = lookup_key(&name);
            // Logseq creates its own pages, such as `TODO`, before it reads any file.
            let spelling = match built_in_page_title(&key) {
                Some(spelling) if alias_keys.contains(&key) => Some(spelling.to_owned()),
                _ => first_alias.get(&key).cloned(),
            };
            if let Some(spelling) = spelling {
                document.title_spellings.insert(key, spelling);
            }
        }
    }
}

/// The [`reference_key`] of `name`, written into `buffer` without allocating for an ASCII
/// name.
fn key_of<'b>(name: &str, buffer: &'b mut String) -> &'b str {
    buffer.clear();
    if !name.is_ascii() {
        buffer.push_str(&reference_key(name));
        return buffer;
    }
    let name = if has_outer_space(name) {
        name
    } else {
        name.trim()
    };
    let name = name.strip_prefix('/').unwrap_or(name);
    let name = name.strip_suffix('/').unwrap_or(name);
    buffer.extend(name.chars().map(|letter| letter.to_ascii_lowercase()));
    buffer
}

/// Call `visit` with every name the file may refer to, from the parse that loading already
/// did: its page references and tags, the names in its `alias::`, `aliases::` and `tags::`
/// values, with `markers` its task markers and priorities, and the namespace parents of each.
/// Each name is visited without the slash Logseq drops from each end, and a blank name is not
/// visited. The names its blocks refer to are among them, in the order the file writes them.
pub(crate) fn for_each_written_name(
    document: &GardenDocument,
    markers: bool,
    visit: &mut dyn FnMut(&str),
) {
    let mut with_parents = |name: &str| {
        let mut rest = crate::page_names::remove_boundary_slashes(name);
        // Logseq makes no page for a block UUID or an asset path, so none for its folders
        // either: `[[../assets/a.pdf]]` names neither `../assets` nor `..`.
        if rest.trim().is_empty() || crate::graph::uuid_or_asset(rest) {
            return;
        }
        visit(rest);
        while let Some(parent) = namespace_parent(rest) {
            visit(parent);
            rest = parent;
        }
    };
    for name in &document.parsed.refs.page {
        with_parents(name);
    }
    for block in &document.parsed.blocks {
        match block {
            Block::Bullet {
                marker, priority, ..
            } if markers => {
                for name in marker.iter().chain(priority) {
                    with_parents(name);
                }
            }
            Block::Properties { props, .. } => {
                for prop in props.iter().filter(|prop| is_linkable_property(&prop.0)) {
                    for name in linkable_property_names(&prop.1) {
                        with_parents(&name);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Call `visit` with every property key the file writes, as written.
pub(crate) fn for_each_property_key(document: &GardenDocument, visit: &mut dyn FnMut(&str)) {
    for block in &document.parsed.blocks {
        if let Block::Properties { props, .. } = block {
            for prop in props {
                visit(&prop.0);
            }
        }
    }
}

/// Call `visit` with the lower-cased name of every property of the file that Logseq makes a
/// page of, such as `runtime` for `runtime::`.
fn for_each_property_name(document: &GardenDocument, visit: &mut dyn FnMut(&str)) {
    for block in &document.parsed.blocks {
        if let Block::Properties { props, .. } = block {
            for prop in props {
                let name = prop.0.trim().to_lowercase();
                if property_page(&name) {
                    visit(&name);
                }
            }
        }
    }
}

/// The spelling the file gives each name in `wanted` that its blocks refer to.
/// `property_page` gives the page Logseq makes for a block's property name, such as `author`
/// for `Author::`, or `None` when the name makes no page; such a page counts as a name the
/// block writes, ahead of the names in its text, as in Logseq's
/// [`get-page-ref-names-from-properties`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L165-L187).
pub(crate) fn last_spellings(
    document: &GardenDocument,
    wanted: &HashSet<&str>,
    property_page: &dyn Fn(&str) -> Option<String>,
) -> HashMap<String, String> {
    let names =
        Contribution::from_document(String::new(), document, &|name| Some(name.to_owned()), None);
    let mut spellings = HashMap::new();
    for (position, block) in names.blocks.iter().enumerate() {
        let start = block.anchor.unwrap_or(0);
        let end = names.blocks[position + 1..]
            .iter()
            .find_map(|next| next.anchor)
            .unwrap_or(document.source.len());
        let text = document.source.get(start..end).unwrap_or_default();
        let direct = &names.graph_refs()[position].direct;
        // The pages of the block's property names, which win over the names in its text.
        let pages: Vec<String> = names.graph_refs()[position]
            .property_names
            .iter()
            .filter_map(|name| property_page(name))
            .filter(|page| wanted.contains(page.as_str()))
            .collect();
        let mut by_key: HashMap<String, Vec<&String>> = HashMap::new();
        for name in &block.refs {
            let key = reference_key(name);
            if wanted.contains(key.as_str()) {
                by_key.entry(key).or_default().push(name);
            }
        }
        for page in &pages {
            by_key.entry(page.clone()).or_default().push(page);
        }
        for (key, names) in by_key {
            // A property key's page wins, even when the text writes the same name. Then a
            // namespace parent, which comes after the written names; among those, the first
            // written comes last.
            let spelling = names
                .iter()
                .find(|name| pages.contains(**name))
                .or_else(|| names.iter().rev().find(|name| !direct.contains(**name)))
                .or_else(|| match block.anchor {
                    // The properties before the first bullet: the last name written wins, as
                    // in `alias:: [[homebrew]], [[Homebrew]]`.
                    None => names
                        .iter()
                        .max_by_key(|name| text.rfind(name.as_str()).map_or(0, |at| at + 1)),
                    Some(_) => names
                        .iter()
                        .min_by_key(|name| text.find(name.as_str()).unwrap_or(usize::MAX)),
                })
                .map(|name| (*name).clone());
            if let Some(spelling) = spelling {
                spellings.insert(key, spelling);
            }
        }
    }
    spellings
}
