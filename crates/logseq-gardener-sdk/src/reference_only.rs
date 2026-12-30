//! The pages that exist only because published blocks name them.
//!
//! Logseq makes a page for every name a block links, tags or lists in a page-valued
//! property, and for each namespace parent of such a name, whether or not a file holds it
//! (`with-page-refs` in Logseq's `deps/graph-parser/src/logseq/graph_parser/block.cljs`).
//! [`find`] returns those names for a publication: the names that published blocks write and
//! that no page with a file, alias, journal or generated namespace page answers to. A name
//! that a withheld or unselected file has as its title, alias or date is left out, so a reader
//! never sees a page for a name only a private file holds.
//!
//! [`crate::publication::select`] gives each name a route and adds it to the page-name index,
//! so the CLI, the language server and the publisher resolve `[[Deno Deploy]]` alike. The
//! reference index answers what refers to each page, as for a page with a file.
//!
//! ```
//! use logseq_gardener_sdk::garden::{DocumentKind, GardenDocument};
//! use logseq_gardener_sdk::journals::JournalFormats;
//! use logseq_gardener_sdk::first_load::FirstLoad;
//! use logseq_gardener_sdk::reference_only::find;
//!
//! let deno = GardenDocument {
//!     relative_path: "pages/Deno.md".into(),
//!     kind: DocumentKind::Page,
//!     source: "- Deploy with [[Deno Deploy]]\n- TODO try [[Deno]]\n".to_owned(),
//!     parsed: lsdoc::parse_to_projection("- Deploy with [[Deno Deploy]]\n- TODO try [[Deno]]\n"),
//!     title_spellings: Default::default(),
//! };
//! let pages = find(
//!     &[&deno],
//!     &[&deno],
//!     &FirstLoad::default(),
//!     &|name| name.eq_ignore_ascii_case("deno"),
//!     &JournalFormats::default(),
//!     &[],
//!     &|_| None,
//! );
//! // `Deno` has a file and the task marker `TODO` makes no page.
//! assert_eq!(pages.len(), 1);
//! assert_eq!(pages[0].title, "Deno Deploy");
//! ```

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use crate::first_load::FirstLoad;
use crate::garden::GardenDocument;
use crate::journals::{JournalDate, JournalFormats, parse_journal_reference};
use crate::page_names::{built_in_page_title, lookup_key, reference_key};
use crate::title_spellings::{for_each_property_key, for_each_written_name, last_spellings};

/// A page that exists only because published blocks name it, before it has a route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceOnlyName {
    /// The [`reference_key`] of the title.
    pub key: String,
    /// The title Logseq gives the page: the spelling of the file that spells it on the app's
    /// first load.
    pub title: String,
    /// The date, when the name spells one; the title is then the journal title.
    pub journal: Option<JournalDate>,
    /// The published file that gives the name its spelling.
    pub source: PathBuf,
}

/// A published page that exists only because published blocks name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceOnlyPage {
    /// The title the page shows.
    pub title: String,
    /// The generated file, relative to the output root.
    pub route: String,
    /// The date, for a reference-only journal.
    pub journal: Option<JournalDate>,
    /// The published file that gives the name its spelling.
    pub source: PathBuf,
}

/// The names that the `published` documents write as page references, tags or page-valued
/// property values, with their namespace parents, for which `answered` is false, sorted by
/// key. `answered` says whether a page with a file, an alias, a journal or a generated
/// namespace page answers to a name, published or not. Task markers and priorities add no
/// name, and neither do block UUIDs and asset paths, which Logseq makes no page for. A name a
/// file writes only in the values of `hidden` properties (`:block-hidden-properties`, lower-cased)
/// adds no name either, so no page shows what readers cannot see.
///
/// `loaded` holds every file the Logseq app loads, published or not, such as a journal the
/// publication leaves out; `published` should be among them. A name takes the spelling of the
/// file in `loaded` that spells it on the app's first load ([`FirstLoad::spelling_order`]),
/// and within that file the spelling Logseq's parser keeps (see [`crate::title_spellings`]),
/// because the app spells a page from every file it reads. A name that only `published`
/// writes takes the spelling of the published file that spells it. One of the pages Logseq
/// creates in every graph keeps Logseq's spelling. A name that spells a date takes the journal
/// title format's title for that date.
pub fn find(
    published: &[&GardenDocument],
    loaded: &[&GardenDocument],
    first_load: &FirstLoad,
    answered: &dyn Fn(&str) -> bool,
    formats: &JournalFormats,
    hidden: &[String],
    property_key: &dyn Fn(&str) -> Option<String>,
) -> Vec<ReferenceOnlyName> {
    let mut checked: HashMap<String, bool> = HashMap::new();
    let mut missing = |name: &str| {
        *checked
            .entry(name.to_owned())
            .or_insert_with(|| !answered(name) && !crate::graph::uuid_or_asset(name))
    };
    let found = first_spellings(
        published,
        first_load,
        &mut missing,
        formats,
        hidden,
        property_key,
        None,
    );
    let wanted: HashSet<&str> = found.keys().map(String::as_str).collect();
    let spelled = first_spellings(
        loaded,
        first_load,
        &mut missing,
        formats,
        &[],
        property_key,
        Some(&wanted),
    );
    let mut names: Vec<ReferenceOnlyName> = found
        .iter()
        .map(|(key, (index, title, journal))| ReferenceOnlyName {
            key: key.clone(),
            title: spelled
                .get(key)
                .map_or(title, |(_, title, _)| title)
                .clone(),
            journal: *journal,
            source: published[*index].relative_path.clone(),
        })
        .collect();
    names.sort_by(|left, right| left.key.cmp(&right.key));
    names
}

/// For each name that `documents` write and `missing` accepts, by key, the document that
/// spells it on the Logseq app's first load, the title it gives the name and the date the
/// name spells. With `wanted`, only those keys. See [`find`].
fn first_spellings(
    documents: &[&GardenDocument],
    first_load: &FirstLoad,
    missing: &mut dyn FnMut(&str) -> bool,
    formats: &JournalFormats,
    hidden: &[String],
    property_key: &dyn Fn(&str) -> Option<String>,
    wanted: Option<&HashSet<&str>>,
) -> HashMap<String, (usize, String, Option<JournalDate>)> {
    // Per key: the file that spells it, its first spelling there, the date it spells,
    // and whether that file writes it in another spelling too.
    let mut found: HashMap<String, (usize, String, Option<JournalDate>, bool)> = HashMap::new();
    for index in first_load.ranked(documents.iter().copied()) {
        if wanted.is_some_and(|wanted| found.len() == wanted.len()) {
            break;
        }
        let only_hidden = names_only_in_hidden_values(documents[index], hidden);
        let mut visit = |name: &str| {
            if only_hidden.contains(&reference_key(name)) || !missing(name) {
                return;
            }
            let journal = parse_journal_reference(name, formats);
            let key = match journal {
                Some(date) => lookup_key(&formats.title.format(date)),
                None => reference_key(name),
            };
            if key.is_empty() || wanted.is_some_and(|wanted| !wanted.contains(key.as_str())) {
                return;
            }
            match found.get_mut(&key) {
                Some((first, spelling, _, several)) => {
                    if *first == index && spelling != name {
                        *several = true;
                    }
                }
                None => {
                    found.insert(key, (index, name.to_owned(), journal, false));
                }
            }
        };
        for_each_written_name(documents[index], false, &mut visit);
        // Logseq makes a page for each property key a block writes, unless the garden's
        // property-page settings leave the key out.
        for_each_property_key(documents[index], &mut |key| {
            if let Some(name) = property_key(key) {
                visit(&name);
            }
        });
    }
    // A file that writes a name in several spellings: Logseq's parser keeps one of them.
    let mut respell: BTreeMap<usize, HashSet<String>> = BTreeMap::new();
    for (key, (index, _, journal, several)) in &found {
        if *several && journal.is_none() && built_in_page_title(key).is_none() {
            respell.entry(*index).or_default().insert(key.clone());
        }
    }
    let mut respelled: HashMap<String, String> = HashMap::new();
    for (index, keys) in respell {
        let wanted: HashSet<&str> = keys.iter().map(String::as_str).collect();
        respelled.extend(last_spellings(documents[index], &wanted, property_key));
    }
    found
        .into_iter()
        .map(|(key, (index, spelling, journal, _))| {
            let title = match journal {
                Some(date) => formats.title.format(date),
                None => built_in_page_title(&key)
                    .map(str::to_owned)
                    .or_else(|| respelled.remove(&key))
                    .unwrap_or(spelling),
            };
            (key, (index, title, journal))
        })
        .collect()
}

/// The spelling Logseq keeps for each namespace parent in `wanted`, by [`lookup_key`], among
/// the `published` documents, each with its page title, or `None` for a journal.
///
/// Logseq's file parser makes a page for each namespace parent of a file's title and of each
/// name its blocks write, and keeps the spelling of a page that already exists
/// ([`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306)).
/// So of the files that refer to the parent, the one that spells it on the Logseq app's first
/// load ([`FirstLoad::spelling_order`]) gives the spelling. A file
/// refers to the parent when its title sits under it
/// ([`extract-pages-and-blocks`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L194-L200))
/// or when it writes the parent or a name under it. Logseq saves the file's blocks after its
/// pages, so a name a block writes gives the spelling ahead of the title, and among blocks the
/// spelling Logseq's parser keeps ([`crate::title_spellings`]). A parent no document refers to
/// is left out.
pub fn parent_spellings(
    published: &[(Option<&str>, &GardenDocument)],
    first_load: &FirstLoad,
    wanted: &HashSet<String>,
    property_key: &dyn Fn(&str) -> Option<String>,
) -> HashMap<String, String> {
    let mut found: HashMap<String, String> = HashMap::new();
    let documents = published.iter().map(|(_, document)| *document);
    for index in first_load.ranked(documents) {
        if found.len() == wanted.len() {
            break;
        }
        let (title, document) = published[index];
        // The spellings the file's blocks give each wanted parent it has not yet been given.
        let mut written: HashMap<String, Vec<String>> = HashMap::new();
        let mut visit = |name: &str| {
            let key = lookup_key(name);
            if wanted.contains(&key) && !found.contains_key(&key) {
                let spellings = written.entry(key).or_default();
                if !spellings.iter().any(|spelling| spelling == name) {
                    spellings.push(name.to_owned());
                }
            }
        };
        for_each_written_name(document, false, &mut visit);
        for_each_property_key(document, &mut |key| {
            if let Some(name) = property_key(key) {
                visit(&name);
            }
        });
        let contested: HashSet<&str> = written
            .iter()
            .filter(|(_, spellings)| spellings.len() > 1)
            .map(|(key, _)| key.as_str())
            .collect();
        let mut kept = if contested.is_empty() {
            HashMap::new()
        } else {
            last_spellings(document, &contested, property_key)
        };
        for (key, spellings) in &written {
            let spelling = kept.remove(key).unwrap_or_else(|| spellings[0].clone());
            found.insert(key.clone(), spelling);
        }
        for parent in title.into_iter().flat_map(crate::page_names::title_parents) {
            let key = lookup_key(parent);
            if wanted.contains(&key) {
                found.entry(key).or_insert_with(|| parent.to_owned());
            }
        }
    }
    found
}

/// The [`reference_key`]s of the names a file writes in the values of `hidden` properties and
/// nowhere else.
fn names_only_in_hidden_values(document: &GardenDocument, hidden: &[String]) -> HashSet<String> {
    if hidden.is_empty() {
        return HashSet::new();
    }
    let mut in_hidden = HashSet::new();
    let mut visible = String::with_capacity(document.source.len());
    for line in document.source.split_inclusive('\n') {
        let property = line
            .trim_start()
            .trim_start_matches("- ")
            .split_once("::")
            .filter(|(key, _)| hidden.contains(&key.trim().to_lowercase()));
        match property {
            Some((_, value)) => {
                in_hidden.extend(lsdoc::refs(value, "markdown").page);
                visible.push('\n');
            }
            None => visible.push_str(line),
        }
    }
    if in_hidden.is_empty() {
        return HashSet::new();
    }
    let shown: HashSet<String> = lsdoc::refs(&visible, "markdown")
        .page
        .iter()
        .map(|name| reference_key(name))
        .collect();
    in_hidden
        .iter()
        .map(|name| reference_key(name))
        .filter(|key| !shown.contains(key))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::DocumentKind;

    fn document(path: &str, source: &str) -> GardenDocument {
        GardenDocument {
            relative_path: path.into(),
            kind: if path.starts_with("journals/") {
                DocumentKind::Journal
            } else {
                DocumentKind::Page
            },
            source: source.to_owned(),
            parsed: lsdoc::parse_to_projection(source),
            title_spellings: BTreeMap::new(),
        }
    }

    fn titles(documents: &[GardenDocument], known: &[&str]) -> Vec<String> {
        let known: Vec<String> = known.iter().map(|name| lookup_key(name)).collect();
        let published: Vec<&GardenDocument> = documents.iter().collect();
        find(
            &published,
            &published,
            &FirstLoad::default(),
            &|name| known.contains(&reference_key(name)),
            &JournalFormats::default(),
            &[],
            &|_| None,
        )
        .into_iter()
        .map(|name| name.title)
        .collect()
    }

    #[test]
    fn links_tags_and_page_valued_properties_make_pages() {
        let documents = [
            document(
                "pages/Deno.md",
                "- Deploy with [[Deno Deploy]]\n- (pytest issue #10977)\n",
            ),
            document(
                "pages/Sourcegraph.md",
                "tags:: company, [[Search]]\n\n- Code search\n",
            ),
        ];
        assert_eq!(
            titles(&documents, &["Deno", "Sourcegraph", "Search"]),
            ["10977)", "company", "Deno Deploy"]
        );
    }

    #[test]
    fn namespace_parents_make_pages_unless_a_page_answers() {
        let documents = [document(
            "pages/1Password___Dev.md",
            "- See [[1Password/Desktop/Settings/Developer/SSH Agent/Advanced]]\n",
        )];
        assert_eq!(
            titles(
                &documents,
                &["1Password/Dev", "1Password", "1Password/Desktop"]
            ),
            [
                "1Password/Desktop/Settings",
                "1Password/Desktop/Settings/Developer",
                "1Password/Desktop/Settings/Developer/SSH Agent",
                "1Password/Desktop/Settings/Developer/SSH Agent/Advanced",
            ]
        );
    }

    #[test]
    fn task_markers_priorities_uuids_and_assets_make_no_page() {
        let documents = [document(
            "pages/Work.md",
            "- TODO [#A] ship\n- [[6add3ffb-e52b-4e8f-908a-9958186e4dfb]] [[../assets/x.png]]\n",
        )];
        assert!(titles(&documents, &["Work"]).is_empty());
    }

    #[test]
    fn a_written_task_marker_name_makes_a_page_in_logseqs_spelling() {
        let documents = [document("pages/Work.md", "- see [[todo]] and #card\n")];
        assert_eq!(titles(&documents, &["Work"]), ["card", "TODO"]);
    }

    #[test]
    fn the_last_file_logseq_reads_in_a_batch_spells_the_title() {
        // Journals come first in Logseq's parse order, newest first, then pages by path. The
        // files share one batch of the app's first load, so the last one read wins.
        let documents = [
            document("pages/a.md", "- [[TypeScript]]\n"),
            document("journals/2024_01_01.md", "- [[Typescript]] [[macOS]]\n"),
            document("journals/2024_01_02.md", "- [[MacOS]]\n"),
        ];
        assert_eq!(
            titles(&documents, &["a", "2024-01-01", "2024-01-02"]),
            ["macOS", "TypeScript"]
        );
    }

    #[test]
    fn several_spellings_in_one_file_follow_logseqs_parser() {
        // Within a file the last block wins; within the leading properties the last name.
        let documents = [document("pages/a.md", "- [[langgraph]]\n- [[LangGraph]]\n")];
        assert_eq!(titles(&documents, &["a"]), ["LangGraph"]);
    }

    #[test]
    fn a_property_key_names_its_page_in_lower_case() {
        // Logseq lower-cases a property key and makes a page of it. In one file the last
        // block that names the page wins, and within a block the property key wins.
        let key = |name: &str| Some(crate::property_names::logseq_property_key(name));
        let published = |documents: &[GardenDocument]| -> Vec<String> {
            let published: Vec<&GardenDocument> = documents.iter().collect();
            find(
                &published,
                &published,
                &FirstLoad::default(),
                &|_| false,
                &JournalFormats::default(),
                &[],
                &key,
            )
            .into_iter()
            .map(|name| name.title)
            .collect()
        };
        let later_block = [document("pages/a.md", "- #Author\n- note\n  Author:: x\n")];
        assert_eq!(published(&later_block), ["author"]);
        let same_block = [document("pages/a.md", "- Uses [[Gadget]]\n  gadget:: 1\n")];
        assert_eq!(published(&same_block), ["gadget"]);
        let earlier_block = [document("pages/a.md", "- note\n  author:: x\n- #Author\n")];
        assert_eq!(published(&earlier_block), ["Author"]);
    }

    #[test]
    fn boundary_slashes_spaces_and_dates() {
        let documents = [document(
            "pages/Mac.md",
            "- (C#/D♭) [[MacOS /Applications Folder]] [[Nov 18th, 2024]] [[2024-11-18]]\n",
        )];
        let published: Vec<&GardenDocument> = documents.iter().collect();
        let names = find(
            &published,
            &published,
            &FirstLoad::default(),
            &|name| lookup_key(name) == "mac",
            &JournalFormats::default(),
            &[],
            &|_| None,
        );
        let titles: Vec<&str> = names.iter().map(|name| name.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "D♭)",
                "MacOS ",
                "MacOS /Applications Folder",
                "Nov 18th, 2024"
            ]
        );
        let journal = names.iter().find(|name| name.journal.is_some()).unwrap();
        assert_eq!(journal.title, "Nov 18th, 2024");
        assert_eq!(journal.source, PathBuf::from("pages/Mac.md"));
    }

    #[test]
    fn an_asset_path_names_no_folder_page() {
        let documents = [document(
            "pages/a.md",
            "- [[../assets/report.pdf]] and [[Kept/Name]]\n",
        )];
        assert_eq!(titles(&documents, &["a"]), ["Kept", "Kept/Name"]);
    }

    #[test]
    fn names_only_hidden_properties_write_make_no_page() {
        let documents = [document(
            "pages/a.md",
            "entity:: [[Hidden Type]], [[Shown Type]]\n\n- [[Shown Type]]\n",
        )];
        let published: Vec<&GardenDocument> = documents.iter().collect();
        let names = find(
            &published,
            &published,
            &FirstLoad::default(),
            &|name| lookup_key(name) == "a",
            &JournalFormats::default(),
            &["entity".to_owned()],
            &|_| None,
        );
        let titles: Vec<&str> = names.iter().map(|name| name.title.as_str()).collect();
        assert_eq!(titles, ["Shown Type"]);
    }

    #[test]
    fn answered_names_make_no_page() {
        let documents = [document(
            "pages/a.md",
            "- [[Secret]] [[Alias Name]] [[Nov 18th, 2024]]\n",
        )];
        assert!(titles(&documents, &["a", "Secret", "Alias Name", "Nov 18th, 2024"]).is_empty());
    }
}
