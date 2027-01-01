use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

use super::*;
use crate::page_titles::FilenameFormat;

const FIRST: &str = "66f1a2b0-0000-4000-8000-000000000001";
const SHARED: &str = "66f1a2b0-0000-4000-8000-000000000002";

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A garden in a temporary folder, removed when the value drops.
struct Garden(PathBuf);

impl Garden {
    fn new(files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-index-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, AtomicOrdering::Relaxed)
        ));
        let garden = Self(root);
        garden.write(
            CONFIG_PATH,
            "{:file/name-format :triple-lowbar\n :hidden [\"/pages/private\"]}\n",
        );
        for (path, text) in files {
            garden.write(path, text);
        }
        garden
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn delete(&self, path: &str) {
        fs::remove_file(self.0.join(path)).unwrap();
    }

    fn load(&self) -> GardenIndex {
        GardenIndex::load(&self.0).unwrap()
    }
}

impl Drop for Garden {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sample() -> Garden {
    Garden::new(&[
        (
            "pages/Fruit___Apple.md",
            &format!(
                "alias:: Malus\ntags:: [[Fruit]], recipes\n\n- Red and round\n  id:: {FIRST}\n- Shared\n  id:: {SHARED}\n"
            ),
        ),
        (
            "pages/Fruit.md",
            "type:: food\n\n- [[Fruit/Apple]] is one\n",
        ),
        (
            "pages/Notes.md",
            &format!(
                "type:: food\n\n- See [[malus]] and (({FIRST})) and [[Jan 2nd, 2026]]\n\t- #[[Not Yet Written]] {{{{embed (({SHARED}))}}}}\n"
            ),
        ),
        (
            "journals/2026_01_02.md",
            &format!("- Ate an [[fruit/apple]]\n  id:: {SHARED}\n  type:: meal\n"),
        ),
        ("journals/notes.md", "- no date in this file name\n"),
        ("pages/.trash/old.md", "- [[Fruit]]\n"),
        ("pages/private/secret.md", "- [[Fruit]]\n"),
        ("pages/blank.md", "\n  \n"),
        ("README.md", "- [[Fruit]]\n"),
    ])
}

fn path(text: &str) -> &Path {
    Path::new(text)
}

fn document(text: &str) -> PageId {
    PageId::Document(Path::new(text).into())
}

/// The paths and written texts of occurrences.
fn written<'a>(found: &[(&'a IndexedDocument, &Occurrence)]) -> Vec<(String, &'a str)> {
    found
        .iter()
        .map(|(document, occurrence)| {
            (
                slashes(document.path()),
                occurrence.range.text(document.source()),
            )
        })
        .collect()
}

#[test]
fn loads_pages_and_journals_and_skips_hidden_paths() {
    let garden = sample();
    let mut calls = Vec::new();
    let index =
        GardenIndex::load_with_progress(&garden.0, &mut |done, total| calls.push((done, total)))
            .unwrap();
    let paths: Vec<_> = index.documents().map(|d| slashes(d.path())).collect();
    // Logseq reads `README.md` too, since it is a Markdown file in the graph folder.
    assert_eq!(
        paths,
        [
            "README.md",
            "journals/2026_01_02.md",
            "journals/notes.md",
            "pages/Fruit.md",
            "pages/Fruit___Apple.md",
            "pages/Notes.md",
        ]
    );
    // `pages/blank.md` is read and holds no page.
    assert_eq!(calls.first(), Some(&(0, 7)));
    assert_eq!(calls.last(), Some(&(7, 7)));
    assert_eq!(
        index.settings().filename_format,
        FilenameFormat::TripleLowbar
    );
    let apple = index.document(path("pages/Fruit___Apple.md")).unwrap();
    assert_eq!(apple.title.as_deref(), Some("Fruit/Apple"));
    assert_eq!(apple.aliases, ["malus"]);
    let journal = index.document(path("journals/2026_01_02.md")).unwrap();
    assert_eq!(journal.title.as_deref(), Some("Jan 2nd, 2026"));
    assert_eq!(journal.journal, JournalDate::new(2026, 1, 2));
    assert_eq!(
        index.document(path("journals/notes.md")).unwrap().title,
        None
    );
}

#[test]
fn keeps_the_outline_of_a_parse_without_its_inline_content() {
    use crate::ast::Block;
    let garden = Garden::new(&[(
        "pages/Notes.md",
        "tags:: fruit\n\n- TODO See [[Apple]] and {{cards [[Fruit]]}}\n  - A list:\n    * an [[item]]\n",
    )]);
    let index = garden.load();
    let document = index.document(path("pages/Notes.md")).unwrap();
    let kept = &document.document.parsed;
    assert!(
        matches!(kept.blocks.first(), Some(Block::Properties { props, .. }) if props.len() == 1)
    );
    let bullets: Vec<_> = kept
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Bullet { marker, inline, .. } => Some((marker.clone(), inline.clone())),
            _ => None,
        })
        .collect();
    // Each bullet's text is one empty code span, which says only that the bullet has text.
    let some_text = vec![crate::ast::Inline::Code {
        text: String::new(),
        span: None,
    }];
    assert_eq!(
        bullets,
        [
            (Some("TODO".to_owned()), some_text.clone()),
            (None, some_text)
        ]
    );
    let whole = document.parse();
    assert_eq!(whole.blocks.len(), kept.blocks.len());
    assert!(
        whole
            .blocks
            .iter()
            .any(|block| matches!(block, Block::Bullet { inline, .. } if !inline.is_empty()))
    );
    assert_eq!(document.deck_arguments, ["[[Fruit]]"]);
}

#[test]
fn the_kept_parse_gives_the_outline_of_the_whole_parse() {
    use crate::outline::Outline;
    let page = format!(
        "title:: Notes\n\n\
         - text\n  > quoted\n\n  collapsed:: true\n  - child\n\
         - text\n  #+BEGIN_QUOTE\n  q\n  #+END_QUOTE\n  id:: {FIRST}\n\
         - > a quote that is the bullet\n  heading:: true\n\
         - TODO\n\
         - TODO [[a task]]\n  - \n\
         -\n  collapsed:: true\n\
         - **bold** and `code`\n\n  more text\n\n  ---\n"
    );
    let garden = Garden::new(&[("pages/Notes.md", page.as_str())]);
    let index = garden.load();
    let document = index.document(path("pages/Notes.md")).unwrap();
    assert_eq!(
        Outline::from_blocks(&document.document.parsed.blocks),
        Outline::from_blocks(&document.parse().blocks)
    );
}

#[test]
fn finds_the_occurrence_at_an_offset() {
    let garden = sample();
    let index = garden.load();
    let notes = index.document(path("pages/Notes.md")).unwrap();
    let at = |text: &str| notes.source().find(text).unwrap();
    let (_, link) = index
        .occurrence_at(path("pages/Notes.md"), at("malus"))
        .unwrap();
    assert_eq!(link.kind, OccurrenceKind::PageLink);
    assert_eq!(link.target, Target::Page("malus".into()));
    let (_, reference) = index
        .occurrence_at(path("pages/Notes.md"), at(FIRST) + 3)
        .unwrap();
    assert_eq!(reference.kind, OccurrenceKind::BlockReference);
    assert_eq!(reference.target, Target::Block(FIRST.into()));
    // Just after the closing brackets still finds the link; plain words find nothing.
    assert!(notes.occurrence_at(at("[[malus]]") + 9).is_some());
    assert!(notes.occurrence_at(at("See") + 1).is_none());
    assert!(index.occurrence_at(path("pages/Missing.md"), 0).is_none());
}

#[test]
fn resolves_titles_aliases_journal_dates_and_missing_pages() {
    let garden = sample();
    let index = garden.load();
    let apple = document("pages/Fruit___Apple.md");
    assert_eq!(index.page_id("FRUIT/apple"), apple);
    assert_eq!(index.page_id("malus"), apple);
    assert_eq!(
        index.page_id("Jan 2nd, 2026"),
        document("journals/2026_01_02.md")
    );
    assert_eq!(
        index.page_id("2026-01-02"),
        document("journals/2026_01_02.md")
    );
    assert_eq!(
        index.page_id("2026-01-03"),
        PageId::Journal(JournalDate::new(2026, 1, 3).unwrap())
    );
    assert_eq!(
        index.page_id("Not Yet Written"),
        PageId::Name("not yet written".into())
    );
    assert_eq!(
        written(&index.occurrences_of_page(&apple)),
        [
            ("journals/2026_01_02.md".to_owned(), "[[fruit/apple]]"),
            ("pages/Fruit.md".to_owned(), "[[Fruit/Apple]]"),
            // The alias the page gives itself.
            ("pages/Fruit___Apple.md".to_owned(), "Malus"),
            ("pages/Notes.md".to_owned(), "[[malus]]"),
        ]
    );
    assert_eq!(
        written(&index.occurrences_of_page(&index.page_id("not yet written"))),
        [("pages/Notes.md".to_owned(), "#[[Not Yet Written]]")]
    );
    assert_eq!(
        written(&index.occurrences_of_page(&document("journals/2026_01_02.md"))),
        [("pages/Notes.md".to_owned(), "[[Jan 2nd, 2026]]")]
    );
    match index.resolve(&Target::Property("type".into())) {
        Resolved::Property { count, .. } => assert_eq!(count, 3),
        other => panic!("{other:?}"),
    }
}

#[test]
fn several_documents_with_one_alias_are_ambiguous() {
    let garden = Garden::new(&[
        ("pages/A.md", "alias:: shared\n\n- a\n"),
        ("pages/B.md", "alias:: shared\n\n- b\n"),
    ]);
    let index = garden.load();
    assert_eq!(index.page_id("Shared"), PageId::Ambiguous("shared".into()));
    assert_eq!(index.page_documents("shared").len(), 2);
}

#[test]
fn a_duplicated_block_id_names_the_block_logseq_reads_first() {
    let garden = sample();
    let index = garden.load();
    let sites: Vec<_> = index
        .block_id_sites(SHARED)
        .iter()
        .map(|location| slashes(location.document.path()))
        .collect();
    assert_eq!(sites, ["journals/2026_01_02.md", "pages/Fruit___Apple.md"]);
    let kept = index.block(&SHARED.to_uppercase()).unwrap();
    assert_eq!(kept.document.path(), path("journals/2026_01_02.md"));
    assert_eq!(kept.site.block_start, 0);
    assert_eq!(index.duplicated_block_ids().collect::<Vec<_>>(), [SHARED]);
    assert!(
        index
            .block("66f1a2b0-0000-4000-8000-00000000ffff")
            .is_none()
    );
    assert_eq!(
        written(&index.occurrences_of_block(SHARED)),
        [(
            "pages/Notes.md".to_owned(),
            &*format!("{{{{embed (({SHARED}))}}}}")
        )]
    );
}

#[test]
fn counts_property_keys_and_values() {
    let garden = sample();
    let index = garden.load();
    let keys: Vec<_> = index.property_keys().collect();
    assert_eq!(keys, [("alias", 1), ("id", 3), ("tags", 1), ("type", 3)]);
    let values: Vec<_> = index.property_values("Type").collect();
    assert_eq!(values, [("food", 2), ("meal", 1)]);
}

#[test]
fn a_page_without_a_file_takes_the_spelling_logseq_keeps() {
    let garden = Garden::new(&[
        // Logseq reads the journals first, the newest first, then the pages by path. The
        // garden fits in one batch of the app's first load, so the last file read that
        // refers to a page spells it.
        ("journals/2025_01_01.md", "- [[Gadget]] [[zsh]]\n"),
        // A longer name refers to its namespace parent too.
        (
            "journals/2026_01_01.md",
            "- [[gadget]] [[Zsh/Init/File]] [[Now/Page]]\n",
        ),
        // Logseq names a property key's page in lower case.
        ("pages/A.md", "- #Author\n"),
        ("pages/B.md", "author:: [[Someone]]\n"),
        // In one file the last block that names the page wins.
        ("pages/C.md", "- [[Lever]]\n- [[lever]]\n"),
        // In one block the property key wins.
        ("pages/D.md", "- Uses [[Sprocket]]\n  sprocket:: 1\n"),
        // A page-valued property value names its page as written.
        ("pages/E.md", "tags:: [[Pulley]]\n"),
        ("pages/F.md", "- [[pulley]]\n"),
    ]);
    let mut index = garden.load();
    let spellings = |index: &GardenIndex| -> BTreeMap<String, String> {
        index
            .link_only_pages()
            .iter()
            .map(|page| (page.name.to_lowercase(), page.name.clone()))
            .collect()
    };
    let found = spellings(&index);
    for name in ["zsh", "author", "lever", "sprocket", "pulley"] {
        assert_eq!(found[name], name, "{found:?}");
    }
    assert_eq!(found["gadget"], "Gadget");
    // Logseq creates `NOW` in every graph, in its own spelling.
    assert_eq!(found["now"], "NOW");
    // The publisher spells the same pages alike.
    let documents: Vec<_> = index
        .documents()
        .map(|document| &document.document)
        .collect();
    let published: BTreeMap<String, String> = crate::reference_only::find(
        &documents,
        &documents,
        &index.first_load(),
        &|name| !matches!(index.page_id(name), PageId::Name(_)),
        &index.journal_formats,
        &[],
        &|key| index.property_key_page(key),
    )
    .into_iter()
    .map(|name| (name.key, name.title))
    .collect();
    for name in ["zsh", "author", "lever", "sprocket", "pulley"] {
        assert_eq!(published[name], name, "{published:?}");
    }
    assert_eq!(published["gadget"], "Gadget");
    assert_eq!(published["now"], "NOW");
    // A name with a space at either end names no page.
    index.set_buffer(path("pages/G.md"), "- [[Release Notes ]]\n".to_owned());
    assert!(!spellings(&index).contains_key("release notes "));
    // An edit that only reorders the blocks of a file can change the spelling it keeps.
    index.set_buffer(
        path("pages/C.md"),
        "- [[Lever]]\n- [[lever]]\n- [[Lever]]\n".to_owned(),
    );
    assert_eq!(spellings(&index)["lever"], "Lever");
    index.set_buffer(
        path("pages/C.md"),
        "- [[Lever]]\n- [[Lever]]\n- [[lever]]\n".to_owned(),
    );
    assert_eq!(spellings(&index)["lever"], "lever");
    // In one block a property key wins, even when the text writes the key's name too.
    index.set_buffer(
        path("pages/D.md"),
        "- [[Sprocket]] [[sprocket]]\n  sprocket:: 1\n".to_owned(),
    );
    assert_eq!(spellings(&index)["sprocket"], "sprocket");
    // An edit that removes the property key gives the page back the tag's spelling.
    index.set_buffer(path("pages/B.md"), "- [[Someone]]\n".to_owned());
    assert_eq!(spellings(&index)["author"], "Author");
}

/// Logseq makes a page for each namespace parent of a title. Within one batch of the app's
/// first load, the last file it reads that refers to the parent, with its title or its
/// blocks, spells it; in that file a block that names the parent wins over the title.
#[test]
fn a_namespace_parent_without_a_file_takes_the_spelling_logseq_keeps() {
    let garden = Garden::new(&[
        // Logseq reads the journals before the pages.
        ("journals/2026_01_02.md", "- see [[Rulesync/Skill/B]]\n"),
        ("pages/rulesync___Skill___A.md", "- body\n"),
        // In a file whose title sits under the parent, a block that names it wins.
        ("pages/Foo___Bar.md", "- see [[foo/Baz]]\n"),
        // A later title wins over an earlier file that links a name under the parent.
        ("pages/aaa.md", "- see [[Zed/x]]\n"),
        ("pages/zed___Y.md", "- body\n"),
        // A later link wins over an earlier title.
        ("pages/abc___One.md", "- body\n"),
        ("pages/bbb.md", "- see [[ABC/Two]]\n"),
        // Between titles, the file Logseq reads last wins.
        ("pages/Mmm___One.md", "- body\n"),
        ("pages/mmm___Two.md", "- body\n"),
        // A parent with a file keeps its file's title.
        ("pages/kit.md", "- body\n"),
        ("pages/Kit___Part.md", "- body\n"),
        // A tag and a page-valued property value refer to the parent as a link does.
        ("pages/ccc.md", "- #[[Tagged/x]]\n"),
        ("pages/tagged___Y.md", "- body\n"),
        ("pages/ddd.md", "tags:: [[Valued/x]]\n"),
        ("pages/valued___Y.md", "- body\n"),
    ]);
    let mut index = garden.load();
    // The names completion offers, the open buffers' among them.
    let namespace_names = |index: &GardenIndex| -> BTreeMap<String, String> {
        let cached = index.page_names();
        let added = index.buffer_names(&index.buffers, &cached, &BTreeSet::new());
        added
            .with(&cached)
            .map(|name| (name.lower.clone(), name.name.clone()))
            .collect()
    };
    let expected = [
        ("rulesync", "rulesync"),
        ("rulesync/skill", "rulesync/Skill"),
        ("foo", "foo"),
        ("zed", "zed"),
        ("abc", "ABC"),
        ("mmm", "mmm"),
        ("kit", "kit"),
        ("tagged", "tagged"),
        ("valued", "valued"),
    ];
    let names = namespace_names(&index);
    for (key, spelling) in expected {
        assert_eq!(names[key], spelling, "{key}");
    }
    // The `{{namespace}}` hover lists the parents in the same spelling; a page with a file
    // keeps its title.
    let tree = index.namespace_tree("Rulesync");
    let rows: Vec<&str> = tree.pages.iter().map(|page| page.name.as_str()).collect();
    assert_eq!(
        rows,
        ["rulesync/Skill", "rulesync/Skill/A", "Rulesync/Skill/B"]
    );
    // The publisher gives the namespace pages the same titles.
    let titled: Vec<(Option<&str>, &crate::garden::GardenDocument)> = index
        .documents()
        .map(|document| {
            let title = document
                .title
                .as_deref()
                .filter(|_| document.journal.is_none());
            (title, &document.document)
        })
        .collect();
    let wanted: std::collections::HashSet<String> = expected
        .iter()
        .filter(|(key, _)| *key != "kit")
        .map(|(key, _)| (*key).to_owned())
        .collect();
    let published =
        crate::reference_only::parent_spellings(&titled, &index.first_load(), &wanted, &|key| {
            index.property_key_page(key)
        });
    for (key, spelling) in expected.iter().filter(|(key, _)| *key != "kit") {
        assert_eq!(published[*key], *spelling, "{key}");
    }
    // An edit to the file that spells the parent changes its spelling.
    index.set_buffer(
        path("pages/rulesync___Skill___A.md"),
        "- see [[RULESYNC/SKILL/C]]\n".to_owned(),
    );
    assert_eq!(namespace_names(&index)["rulesync/skill"], "RULESYNC/SKILL");
    index.set_buffer(
        path("pages/rulesync___Skill___A.md"),
        "- nothing\n".to_owned(),
    );
    assert_eq!(namespace_names(&index)["rulesync/skill"], "rulesync/Skill");
}

/// An advanced query reads a namespace parent without a file in the spelling Logseq keeps.
#[test]
fn an_advanced_query_spells_a_title_parent_as_logseq_keeps_it() {
    let garden = Garden::new(&[
        (
            CONFIG_PATH,
            r#"{:file/name-format :triple-lowbar
 :default-queries {:journals [
  {:title "Parent" :query [:find ?n :where [?p :block/name "rulesync"] [?p :block/original-name ?n]]}
]}}"#,
        ),
        // The title, which Logseq reads after the journal in the same batch, spells it.
        ("journals/2026_01_02.md", "- see [[Rulesync/Skill/B]]\n"),
        ("pages/rulesync___Skill___A.md", "- body\n"),
    ]);
    let found = journal_queries(&garden.load(), "2026-12-28");
    assert_eq!(
        found,
        [("Parent".to_owned(), Ok(vec!["rulesync".to_owned()]))]
    );
}

/// The `{{namespace}}` hover labels a namespace parent without a file by the spelling
/// Logseq keeps, here from the title, which Logseq reads after a journal link in the same
/// batch.
#[test]
fn the_namespace_hover_spells_a_title_parent_as_logseq_keeps_it() {
    let garden = Garden::new(&[
        ("pages/Claude___Code___How To___Install.md", "- body\n"),
        (
            "journals/2026_01_02.md",
            "- [[Claude/Code/How to/Install]]\n",
        ),
    ]);
    let index = garden.load();
    let tree = index.namespace_tree("Claude/Code");
    let rows: Vec<(&str, usize)> = tree
        .pages
        .iter()
        .map(|page| (page.label.as_str(), page.depth))
        .collect();
    assert_eq!(rows, [("How To", 0), ("Install", 1)]);
}

/// The Logseq app saves its first load in batches of 100 files. A page an earlier batch made
/// keeps its spelling; within a batch the last file read wins. Each file `f<n>` writes
/// `[[Pair <n>]]` and `[[pair <n-1>]]`, as a garden checked in the Logseq 0.10.15 app did:
/// its `[[` menu showed `pair <n>` except across the boundary between two batches.
#[test]
fn an_earlier_batch_of_the_first_load_spells_a_page() {
    let files: Vec<(String, String)> = (0..150usize)
        .map(|n| {
            let earlier = n
                .checked_sub(1)
                .map(|m| format!("- [[pair {m:03}]]\n"))
                .unwrap_or_default();
            (
                format!("pages/f{n:03}.md"),
                format!("- [[Pair {n:03}]]\n{earlier}"),
            )
        })
        .collect();
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let garden = Garden::new(&borrowed);
    let mut index = garden.load();
    let spelling = |index: &GardenIndex, n: usize| -> String {
        let key = format!("pair {n:03}");
        index
            .link_only_pages()
            .iter()
            .find(|page| page.name.to_lowercase() == key)
            .map(|page| page.name.clone())
            .unwrap()
    };
    // `logseq/config.edn` is the first file read, so `f098.md` ends the first batch.
    assert_eq!(spelling(&index, 97), "pair 097");
    assert_eq!(spelling(&index, 98), "Pair 098");
    assert_eq!(spelling(&index, 99), "pair 099");
    // The publisher spells the same pages alike.
    let documents: Vec<_> = index
        .documents()
        .map(|document| &document.document)
        .collect();
    let published: BTreeMap<String, String> = crate::reference_only::find(
        &documents,
        &documents,
        &index.first_load(),
        &|name| !matches!(index.page_id(name), PageId::Name(_)),
        &index.journal_formats,
        &[],
        &|_| None,
    )
    .into_iter()
    .map(|name| (name.key, name.title))
    .collect();
    assert_eq!(published["pair 098"], "Pair 098");
    assert_eq!(published["pair 099"], "pair 099");
    // A file read before them moves the boundary, as it does in Logseq.
    garden.write("pages/e.md", "- body\n");
    index.refresh_file(path("pages/e.md")).unwrap();
    assert_eq!(spelling(&index, 97), "Pair 097");
    assert_eq!(spelling(&index, 98), "pair 098");
    garden.delete("pages/e.md");
    index.refresh_file(path("pages/e.md")).unwrap();
    assert_eq!(spelling(&index, 98), "Pair 098");
}

#[test]
fn stays_equal_to_a_fresh_load_after_files_change() {
    let garden = sample();
    let mut index = garden.load();
    let change = |index: &mut GardenIndex, path_text: &str, text: Option<&str>| {
        match text {
            Some(text) => garden.write(path_text, text),
            None => garden.delete(path_text),
        }
        index.refresh_file(path(path_text)).unwrap();
        assert!(
            *index == garden.load(),
            "differs from a fresh load after changing {path_text}"
        );
    };
    // Add a page that takes over an alias and writes a namespace child.
    change(
        &mut index,
        "pages/Fruit___Pear.md",
        Some(&format!(
            "alias:: Pyrus\n\n- Like an [[Fruit/Apple]]\n  id:: {SHARED}\n"
        )),
    );
    assert_eq!(index.page_id("pyrus"), document("pages/Fruit___Pear.md"));
    // Edit: change the alias, the links and the properties.
    change(
        &mut index,
        "pages/Fruit___Apple.md",
        Some("alias:: Pomme\ncolour:: red\n\n- Now links [[Notes]] and #recipes\n"),
    );
    assert_eq!(index.page_id("malus"), PageId::Name("malus".into()));
    assert_eq!(index.page_id("pomme"), document("pages/Fruit___Apple.md"));
    // Edit without changing the page's names.
    change(
        &mut index,
        "pages/Notes.md",
        Some("type:: note\n\n- Only [[pomme]] now\n"),
    );
    // Rename: the old path goes and the new one appears.
    garden.write("pages/Fruit___Quince.md", "alias:: Pyrus\n\n- Renamed\n");
    garden.delete("pages/Fruit___Pear.md");
    index.refresh_file(path("pages/Fruit___Quince.md")).unwrap();
    index.refresh_file(path("pages/Fruit___Pear.md")).unwrap();
    assert!(index == garden.load(), "differs from a fresh load");
    assert_eq!(index.page_id("pyrus"), document("pages/Fruit___Quince.md"));
    // Delete, empty a file, and add a journal.
    change(&mut index, "pages/Fruit.md", None);
    change(&mut index, "pages/Notes.md", Some("  \n"));
    change(&mut index, "journals/2026_01_03.md", Some("- [[Fruit]]\n"));
    // A file outside the note folders gives a page only when no note has its title.
    change(&mut index, "README.md", Some("- About\n"));
    change(&mut index, "pages/Readme.md", Some("- A note\n"));
    change(&mut index, "pages/Readme.md", None);
    change(&mut index, "README.md", Some("alias:: About\n\n- About\n"));
    // Paths the garden leaves out change nothing.
    change(&mut index, "pages/private/more.md", Some("- [[Fruit]]\n"));
    change(
        &mut index,
        "node_modules/elsewhere.md",
        Some("- [[Fruit]]\n"),
    );
    assert_eq!(index.len(), 6);
}

#[test]
fn a_markdown_file_outside_the_note_folders_is_a_page() {
    let garden = Garden::new(&[
        ("pages/Fruit.md", "- [[Report]] and [[README]]\n"),
        ("README.md", "- About\n"),
        ("assets/Report.md", "- Findings\n"),
        ("docs/Fruit.md", "- Another fruit\n"),
        ("node_modules/tool/Tool.md", "- Not read\n"),
        ("logseq/bak/pages/Old.md", "- Not read\n"),
        ("pages/private/Kept.md", "- Hidden\n"),
    ]);
    let index = garden.load();
    assert_eq!(index.page_id("readme"), document("README.md"));
    assert_eq!(index.page_id("Report"), document("assets/Report.md"));
    // The page in a note folder keeps its title, as `lsg publish` keeps it.
    assert_eq!(index.page_id("fruit"), document("pages/Fruit.md"));
    assert_eq!(index.page_id("Tool"), PageId::Name("tool".into()));
    assert_eq!(index.page_id("Old"), PageId::Name("old".into()));
    assert!(index.holds(path("README.md")));
    assert!(!index.holds(path("node_modules/tool/Tool.md")));
    assert_eq!(
        index.outside_folders().into_iter().collect::<Vec<_>>(),
        [PathBuf::new(), "assets".into(), "docs".into()]
    );
    // Logseq's `[[` menu offers the file's page.
    let text = "- [[READ";
    let context = completion_context(text, text.len()).unwrap();
    let found = index.completions(&context, 100);
    assert!(
        found
            .candidates
            .iter()
            .any(|candidate| candidate.label == "README"),
        "{found:?}"
    );
}

#[test]
fn files_outside_the_note_folders_that_share_a_title_give_one_page() {
    let garden = Garden::new(&[
        ("pages/Fruit.md", "- [[README]]\n"),
        ("tools/b/README.md", "- Read second\n"),
        ("tools/a/README.md", "- Read first\n"),
    ]);
    let mut index = garden.load();
    // Logseq keeps the file it reads first and skips the other, as `lsg publish` does.
    assert_eq!(index.page_id("readme"), document("tools/a/README.md"));
    // When that file goes, the other one gives the page.
    garden.delete("tools/a/README.md");
    index.refresh_outside().unwrap();
    assert_eq!(index.page_id("readme"), document("tools/b/README.md"));
    assert!(index == garden.load(), "differs from a fresh load");
}

#[test]
fn a_file_git_ignores_is_no_page_and_a_new_file_joins_on_refresh() {
    let garden = Garden::new(&[
        ("pages/Fruit.md", "- [[Fruit]]\n"),
        (".gitignore", "ignored/\n"),
        ("ignored/Ignored.md", "- Not in a fresh checkout\n"),
        ("docs/Untracked.md", "- Not yet committed\n"),
    ]);
    let status = std::process::Command::new("git")
        .arg("-C")
        .arg(&garden.0)
        .args(["init", "-q"])
        .status()
        .unwrap();
    assert!(status.success());
    let mut index = garden.load();
    assert_eq!(index.page_id("untracked"), document("docs/Untracked.md"));
    assert_eq!(index.page_id("ignored"), PageId::Name("ignored".into()));
    // A new file is unknown until the list is read again.
    garden.write("docs/Later.md", "- Written later\n");
    assert!(!index.holds(path("docs/Later.md")));
    index.refresh_outside().unwrap();
    assert_eq!(index.page_id("later"), document("docs/Later.md"));
    assert!(index == garden.load(), "differs from a fresh load");
    // A folder refresh outside the note folders reads the list again too.
    fs::rename(garden.0.join("docs"), garden.0.join("notes")).unwrap();
    index.refresh_folder(path("docs")).unwrap();
    index.refresh_folder(path("notes")).unwrap();
    assert!(index == garden.load(), "differs from a fresh load");
    assert_eq!(index.page_id("later"), document("notes/Later.md"));
}

#[test]
fn a_folder_refresh_follows_a_renamed_folder() {
    let garden = sample();
    let mut index = garden.load();
    fs::create_dir_all(garden.0.join("pages/old")).unwrap();
    garden.write("pages/old/Inner.md", "- [[Fruit]]\n");
    index.refresh_folder(path("pages/old")).unwrap();
    assert!(index == garden.load(), "differs from a fresh load");
    fs::rename(garden.0.join("pages/old"), garden.0.join("pages/new")).unwrap();
    index.refresh_folder(path("pages/old")).unwrap();
    index.refresh_folder(path("pages/new")).unwrap();
    assert!(index == garden.load(), "differs from a fresh load");
    assert!(index.document(path("pages/new/Inner.md")).is_some());
}

#[test]
fn an_open_buffer_takes_the_place_of_the_file() {
    let garden = sample();
    let mut index = garden.load();
    let notes = path("pages/Notes.md");
    assert!(index.set_buffer(notes, "alias:: Jottings\n\n- [[Fruit]] only\n".into()));
    assert_eq!(index.page_id("jottings"), document("pages/Notes.md"));
    assert_eq!(index.buffers().collect::<Vec<_>>(), [notes]);
    // A change on disk, and a reload of the settings, keep the buffer's text.
    garden.write("pages/Notes.md", "- from disk [[Fruit/Apple]]\n");
    index.refresh_file(notes).unwrap();
    assert!(index.document(notes).unwrap().source().contains("only"));
    garden.write(CONFIG_PATH, "{}");
    index.reload(&mut |_, _| {}).unwrap();
    assert_eq!(index.settings().filename_format, FilenameFormat::Legacy);
    assert!(index.document(notes).unwrap().source().contains("only"));
    assert_eq!(
        index
            .document(path("pages/Fruit___Apple.md"))
            .unwrap()
            .title
            .as_deref(),
        Some("Fruit___Apple")
    );
    // Closing reads the file again.
    index.close_buffer(notes).unwrap();
    assert!(index == garden.load(), "differs from a fresh load");
    // A buffer for a page with no file is a document until it closes.
    let new = path("pages/Brand New.md");
    assert!(index.set_buffer(new, "- draft\n".into()));
    assert!(index.document(new).is_some());
    index.close_buffer(new).unwrap();
    assert!(index.document(new).is_none());
    assert!(!index.set_buffer(path("node_modules/README.md"), "- text\n".into()));
    assert!(index == garden.load(), "differs from a fresh load");
}

/// The path and written text of each place.
fn places(index: &GardenIndex, found: &[Reference]) -> Vec<(String, String)> {
    found
        .iter()
        .map(|reference| {
            let document = index.document(&reference.path).unwrap();
            (
                slashes(&reference.path),
                reference.range.text(document.source()).to_owned(),
            )
        })
        .collect()
}

fn offset_of(index: &GardenIndex, file: &str, needle: &str) -> usize {
    let source = index.document(path(file)).unwrap().source();
    source.find(needle).unwrap() + 2
}

#[test]
fn a_target_leads_to_a_file_and_a_range() {
    let garden = sample();
    let index = garden.load();
    let start = |file: &str, exists| Destination {
        path: file.into(),
        range: SourceRange::new(0, 0),
        exists,
    };
    let page = |name: &str| index.destinations(&Target::Page(name.into()));
    assert_eq!(page("fruit/apple"), [start("pages/Fruit___Apple.md", true)]);
    assert_eq!(page("MALUS"), [start("pages/Fruit___Apple.md", true)]);
    assert_eq!(page("2026-01-02"), [start("journals/2026_01_02.md", true)]);
    // A page and a journal without a file lead to the file Logseq would create.
    assert_eq!(
        page("Fruit/Not Yet: Written?"),
        [start("pages/Fruit___Not Yet%3A Written%3F.md", false)]
    );
    assert_eq!(
        page("Jan 3rd, 2026"),
        [start("journals/2026_01_03.md", false)]
    );
    assert_eq!(page("/"), []);
    // A date's journal, with a file and without one.
    let journal = |day| index.journal_destination(JournalDate::new(2026, 1, day).unwrap());
    assert_eq!(journal(2), start("journals/2026_01_02.md", true));
    assert_eq!(journal(3), start("journals/2026_01_03.md", false));
    // The date a journal's path names, with a file and without one.
    for (file, day) in [
        ("journals/2026_01_02.md", Some(2)),
        ("journals/2026_01_09.md", Some(9)),
    ] {
        assert_eq!(
            index.journal_date_of(Path::new(file)),
            day.map(|day| JournalDate::new(2026, 1, day).unwrap())
        );
    }
    for other in [
        "pages/2026_01_02.md",
        "journals/notes.md",
        "journals/2026_01_02.org",
    ] {
        assert_eq!(index.journal_date_of(Path::new(other)), None, "{other}");
    }
    assert_eq!(
        index.journal_title(JournalDate::new(2026, 1, 3).unwrap()),
        "Jan 3rd, 2026"
    );
    assert_eq!(
        index.new_page_path("Fruit/Quince"),
        Some("pages/Fruit___Quince.md".into())
    );

    // A block id leads to the first line of the block Logseq gives the id, from its dash.
    let journal = index.document(path("journals/2026_01_02.md")).unwrap();
    let found = index.destinations(&Target::Block(SHARED.into()));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, path("journals/2026_01_02.md"));
    assert_eq!(
        found[0].range.text(journal.source()),
        "- Ate an [[fruit/apple]]"
    );
    assert_eq!(index.destinations(&Target::Block("no-such-id".into())), []);
    // A property key leads to the page named after it.
    assert_eq!(
        index.destinations(&Target::Property("type".into())),
        [start("pages/type.md", false)]
    );

    let at = offset_of(&index, "pages/Notes.md", "[[malus]]");
    let (occurrence, found) = index.definition_at(path("pages/Notes.md"), at).unwrap();
    assert_eq!(occurrence.kind, OccurrenceKind::PageLink);
    assert_eq!(found, [start("pages/Fruit___Apple.md", true)]);
    assert!(index.definition_at(path("pages/Notes.md"), 9).is_none());
}

#[test]
fn a_property_key_leads_to_its_page_unless_property_pages_are_off() {
    let notes = "- Plan\n  Due_Date:: soon\n  custom_id:: x\n  fruit:: red\n";
    let garden = Garden::new(&[("pages/Notes.md", notes), ("pages/Fruit.md", "- f\n")]);
    let index = garden.load();
    let file = Path::new("pages/Notes.md");
    let at = |needle: &str| notes.find(needle).unwrap() + 1;
    let leads = |offset| {
        let (occurrence, found) = index.definition_at(file, offset).unwrap();
        assert_eq!(occurrence.kind, OccurrenceKind::PropertyKey);
        found
            .into_iter()
            .map(|found| (slashes(&found.path), found.exists))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        leads(at("Due_Date")),
        [("pages/due-date.md".to_owned(), false)]
    );
    assert_eq!(leads(at("custom_id")), [("pages/id.md".to_owned(), false)]);
    assert_eq!(leads(at("fruit::")), [("pages/Fruit.md".to_owned(), true)]);
    let (range, summary) = index.summary_at(file, at("Due_Date")).unwrap();
    assert_eq!(range.text(notes), "Due_Date");
    assert!(
        summary
            .markdown()
            .starts_with("**due-date**\n\nThis page has no file.")
    );

    let garden = Garden::new(&[
        ("pages/Notes.md", notes),
        ("logseq/config.edn", "{:property-pages/enabled? false}\n"),
    ]);
    let index = garden.load();
    assert_eq!(index.definition_at(file, at("Due_Date")).unwrap().1, []);
    assert_eq!(index.summary_at(file, at("Due_Date")), None);
}

#[test]
fn a_name_several_pages_answer_to_leads_to_each_of_them() {
    let garden = Garden::new(&[
        ("pages/A.md", "alias:: shared\n\n- a\n"),
        ("pages/B.md", "alias:: shared\n\n- b [[Shared]]\n"),
    ]);
    let index = garden.load();
    let found = index.destinations(&Target::Page("Shared".into()));
    let paths: Vec<_> = found.iter().map(|found| slashes(&found.path)).collect();
    assert_eq!(paths, ["pages/A.md", "pages/B.md"]);
    match index.page_summary("shared") {
        Summary::Ambiguous(pages) => assert_eq!(pages.len(), 2),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_legacy_format_and_the_journal_file_format_name_new_files() {
    let garden = Garden::new(&[("pages/Notes.md", "- [[Fruit/Quince]]\n")]);
    garden.write(CONFIG_PATH, "{:journal/file-name-format \"yyyy-MM-dd\"}\n");
    let index = garden.load();
    assert_eq!(
        index.new_page_path("Fruit/Quince"),
        Some("pages/Fruit%2FQuince.md".into())
    );
    assert_eq!(
        index.new_page_path("Jan 4th, 2026"),
        Some("journals/2026-01-04.md".into())
    );
}

#[test]
fn page_references_say_which_name_each_place_writes() {
    let garden = sample();
    let index = garden.load();
    let apple = document("pages/Fruit___Apple.md");
    let found: Vec<_> = index
        .page_references(&apple)
        .into_iter()
        .map(|reference| {
            (
                reference.occurrence.range.text(reference.document.source()),
                reference.named_by,
                reference.declaration,
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("[[fruit/apple]]", NamedBy::Title, false),
            ("[[Fruit/Apple]]", NamedBy::Title, false),
            ("Malus", NamedBy::Alias, true),
            ("[[malus]]", NamedBy::Alias, false),
        ]
    );

    // A journal: its title, its date in another format, and a date with no file.
    let garden = Garden::new(&[
        ("journals/2026_01_02.md", "- a day\n"),
        (
            "pages/Notes.md",
            "- [[Jan 2nd, 2026]] [[2026-01-02]] [[2026-01-03]]\n",
        ),
    ]);
    let index = garden.load();
    let named = |name: &str| -> Vec<_> {
        index
            .page_references(&index.page_id(name))
            .into_iter()
            .map(|reference| {
                (
                    reference
                        .occurrence
                        .name_range
                        .text(reference.document.source()),
                    reference.named_by,
                )
            })
            .collect()
    };
    assert_eq!(
        named("2026_01_02"),
        [
            ("Jan 2nd, 2026", NamedBy::Title),
            ("2026-01-02", NamedBy::Date),
        ]
    );
    assert_eq!(named("Jan 3rd, 2026"), [("2026-01-03", NamedBy::Date)]);
}

#[test]
fn references_follow_the_subject_at_an_offset() {
    let garden = sample();
    let index = garden.load();
    let notes = path("pages/Notes.md");
    let apple = Subject::Page(document("pages/Fruit___Apple.md"));
    let linked = [
        (
            "journals/2026_01_02.md".to_owned(),
            "[[fruit/apple]]".to_owned(),
        ),
        ("pages/Fruit.md".to_owned(), "[[Fruit/Apple]]".to_owned()),
        ("pages/Notes.md".to_owned(), "[[malus]]".to_owned()),
    ];

    // On a link, and in the plain text of the page itself.
    let at = offset_of(&index, "pages/Notes.md", "[[malus]]");
    assert_eq!(index.subject_at(notes, at), Some(apple.clone()));
    let own = offset_of(&index, "pages/Fruit___Apple.md", "Red and round");
    assert_eq!(
        index.subject_at(path("pages/Fruit___Apple.md"), own),
        Some(apple.clone())
    );
    assert_eq!(index.subject_at(path("pages/Missing.md"), 0), None);
    assert_eq!(places(&index, &index.references(&apple, false)), linked);

    // The declaration: the start of the page's file and the alias it gives itself.
    let mut declared = vec![
        ("pages/Fruit___Apple.md".to_owned(), String::new()),
        ("pages/Fruit___Apple.md".to_owned(), "Malus".to_owned()),
    ];
    declared.extend(linked);
    assert_eq!(places(&index, &index.references(&apple, true)), declared);

    // A page without a file has no declaration.
    let missing = Subject::Page(index.page_id("not yet written"));
    assert_eq!(
        places(&index, &index.references(&missing, true)),
        [(
            "pages/Notes.md".to_owned(),
            "#[[Not Yet Written]]".to_owned()
        )]
    );

    // A block: its references and embeds, and the `id::` value of the block Logseq gives
    // the id as the declaration.
    let block = Subject::Block(SHARED.into());
    let embed = format!("{{{{embed (({SHARED}))}}}}");
    assert_eq!(
        index.subject_at(notes, offset_of(&index, "pages/Notes.md", &embed)),
        Some(block.clone())
    );
    assert_eq!(
        places(&index, &index.references(&block, true)),
        [
            ("journals/2026_01_02.md".to_owned(), SHARED.to_owned()),
            ("pages/Notes.md".to_owned(), embed),
        ]
    );

    // A property key: every line that writes it.
    let key = Subject::Property("type".into());
    assert_eq!(index.subject_at(notes, 1), Some(key.clone()));
    assert_eq!(index.references(&key, true).len(), 3);
    assert!(index.occurrences_of_property("no such key").is_empty());
}

#[test]
fn references_to_a_journal_include_its_planning_dates() {
    let garden = Garden::new(&[
        ("journals/2026_12_04.md", "- [[Dec 5th, 2026]]\n"),
        (
            "pages/Tasks.md",
            "- TODO Call\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>\n- DONE Pay\n  DEADLINE: <2026-12-04 Fri>\n- TODO Later\n  SCHEDULED: <2026-12-05 Sat>\n- ```\n  SCHEDULED: <2026-12-04 Fri>\n  ```\n- Not planned <2026-12-04 Fri>\n",
        ),
    ]);
    let index = garden.load();

    // A journal with a file: the planning dates of its day, in path and then source order.
    let day = Subject::Page(document("journals/2026_12_04.md"));
    assert_eq!(
        places(&index, &index.references(&day, false)),
        [
            (
                "pages/Tasks.md".to_owned(),
                "<2026-12-04 Fri 10:00 .+1d>".to_owned()
            ),
            ("pages/Tasks.md".to_owned(), "<2026-12-04 Fri>".to_owned()),
        ]
    );
    assert_eq!(index.references(&day, true).len(), 3);

    // A journal without a file: its links and its planning dates.
    let next = Subject::Page(index.page_id("Dec 5th, 2026"));
    assert_eq!(
        places(&index, &index.references(&next, false)),
        [
            (
                "journals/2026_12_04.md".to_owned(),
                "[[Dec 5th, 2026]]".to_owned()
            ),
            ("pages/Tasks.md".to_owned(), "<2026-12-05 Sat>".to_owned()),
        ]
    );

    // A page that is no journal has none.
    let tasks = Subject::Page(document("pages/Tasks.md"));
    assert!(index.references(&tasks, false).is_empty());
}

#[test]
fn the_subject_at_a_planning_date_is_the_journal_of_its_day() {
    let tasks = "- TODO Call\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>\n- TODO Later\n  DEADLINE: <2026-12-05 Sat>\n- Not planned <2026-12-04 Fri>\n";
    let garden = Garden::new(&[
        ("journals/2026_12_04.md", "- A Friday.\n"),
        ("pages/Tasks.md", tasks),
    ]);
    let index = garden.load();
    let path = Path::new("pages/Tasks.md");
    let at = |needle: &str| tasks.find(needle).unwrap();

    // A journal with a file, from `<` through just after `>`.
    let start = at("<2026-12-04 Fri 10:00");
    let end = start + "<2026-12-04 Fri 10:00 .+1d>".len();
    for offset in [start, start + 5, end] {
        assert_eq!(
            index.subject_at(path, offset),
            Some(Subject::Page(document("journals/2026_12_04.md")))
        );
    }
    // A journal without a file.
    assert_eq!(
        index.subject_at(path, at("<2026-12-05") + 3),
        Some(Subject::Page(index.page_id("Dec 5th, 2026")))
    );
    // The keyword and a date in a block's text name the document's own page.
    for offset in [at("SCHEDULED"), at("<2026-12-04 Fri>") + 3] {
        assert_eq!(
            index.subject_at(path, offset),
            Some(Subject::Page(document("pages/Tasks.md")))
        );
    }
}

#[test]
fn the_summary_at_a_planning_date_is_the_journal_of_its_day() {
    let tasks = "- TODO Call\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>\n- TODO Later\n  DEADLINE: <2026-12-05 Sat>\n- Not planned <2026-12-04 Fri>\n";
    let garden = Garden::new(&[
        ("journals/2026_12_04.md", "- A Friday.\n"),
        ("pages/Notes.md", "- See [[Dec 4th, 2026]]\n"),
        ("pages/Tasks.md", tasks),
    ]);
    let index = garden.load();
    let path = Path::new("pages/Tasks.md");
    let at = |needle: &str| tasks.find(needle).unwrap();

    // A journal with a file, from `<` through just after `>`.
    let date = "<2026-12-04 Fri 10:00 .+1d>";
    let start = at(date);
    for offset in [start, start + 5, start + date.len()] {
        let (range, summary) = index.summary_at(path, offset).unwrap();
        assert_eq!(range.text(tasks), date);
        assert_eq!(summary, index.page_summary("Dec 4th, 2026"));
        assert_eq!(
            summary.markdown(),
            "**Dec 4th, 2026**\n\n2 references\n\n---\n\n- A Friday."
        );
    }
    // A journal without a file.
    let (range, summary) = index.summary_at(path, at("<2026-12-05") + 3).unwrap();
    assert_eq!(range.text(tasks), "<2026-12-05 Sat>");
    assert_eq!(
        summary.markdown(),
        "**Dec 5th, 2026**\n\nThis page has no file. Go to definition opens `journals/2026_12_05.md`.\n\n1 reference"
    );
    // The keyword and a date in a block's text have no summary.
    for offset in [at("SCHEDULED"), at("<2026-12-04 Fri>") + 3] {
        assert_eq!(index.summary_at(path, offset), None);
    }
}

#[test]
fn summaries_show_a_page_and_a_block() {
    let garden = sample();
    let index = garden.load();
    assert_eq!(
        index.page_summary("malus"),
        Summary::Page(PageSummary {
            title: "Fruit/Apple".into(),
            path: Some("pages/Fruit___Apple.md".into()),
            exists: true,
            aliases: vec!["Malus".into()],
            first_lines: vec!["- Red and round".into(), "- Shared".into()],
            references: 3,
            hierarchy: Vec::new(),
        })
    );
    let missing = index.page_summary("Fruit/Quince");
    assert_eq!(
        missing.markdown(),
        "**Fruit/Quince**\n\nThis page has no file. Go to definition opens `pages/Fruit___Quince.md`.\n\nNo references"
    );
    assert_eq!(
        index.block_summary(SHARED),
        Summary::Block(BlockSummary {
            path: "journals/2026_01_02.md".into(),
            page: Some("Jan 2nd, 2026".into()),
            parents: Vec::new(),
            text: vec!["Ate an [[fruit/apple]]".into(), "type:: meal".into()],
            children: Vec::new(),
            more_children: 0,
            references: 1,
        })
    );
    assert_eq!(index.block_summary("no-such-id"), Summary::MissingBlock);

    let notes = path("pages/Notes.md");
    let at = offset_of(&index, "pages/Notes.md", &format!("(({FIRST}))"));
    let (range, summary) = index.summary_at(notes, at).unwrap();
    assert_eq!(
        range.text(index.document(notes).unwrap().source()),
        format!("(({FIRST}))")
    );
    assert_eq!(
        summary.markdown(),
        "**Fruit/Apple**\n\nRed and round\n\n1 reference"
    );
    let plain = offset_of(&index, "pages/Notes.md", "- See");
    assert!(index.summary_at(notes, plain).is_none());
}

#[test]
fn a_page_summary_lists_the_pages_under_it() {
    let garden = Garden::new(&[
        ("pages/Fruit.md", "- All fruit\n"),
        ("pages/Fruit___Apple.md", "- Red and round\n"),
        (
            "journals/2026_01_02.md",
            "- [[Fruit/Quince]] and [[Fruit/Pear/Asian]]\n",
        ),
    ]);
    let index = garden.load();
    // Logseq's Hierarchy section lists pages that only links name, and their parents.
    assert_eq!(
        index.page_summary("fruit").markdown(),
        "**Fruit**\n\nNo references\n\n---\n\n- All fruit\n\n---\n\nHierarchy\n\n- Apple\n- Pear\n  - Asian\n- Quince"
    );
    // A page without a file shows the pages under it too.
    assert_eq!(
        index.page_summary("Fruit/Pear").markdown(),
        "**Fruit/Pear**\n\nThis page has no file. Go to definition opens `pages/Fruit___Pear.md`.\n\nNo references\n\n---\n\nHierarchy\n\n- Asian"
    );
    // A page with nothing under it shows no hierarchy.
    assert!(
        !index
            .page_summary("Fruit/Apple")
            .markdown()
            .contains("Hierarchy")
    );
}

#[test]
fn a_page_summary_follows_the_hierarchy_rows_setting() {
    // The shape codekiln checked in the Logseq app on 2026-12-15: an episode page and two
    // pages under it, with nothing else on disk.
    let files = |config: &str| {
        Garden::new(&[
            ("logseq/config.edn", config),
            ("pages/Show___Episode.md", "- Episode\n"),
            (
                "pages/Show___Episode___Asset___Audio___Full___mp3.md",
                "- Full\n",
            ),
            (
                "pages/Show___Episode___Asset___Audio___Trimmed___mp3.md",
                "- Trimmed\n",
            ),
        ])
    };
    let hierarchy = |config: &str| {
        let garden = files(config);
        let text = garden.load().page_summary("Show/Episode").markdown();
        text.split("Hierarchy\n\n")
            .nth(1)
            .unwrap_or_default()
            .to_owned()
    };
    // Logseq 0.10.15 lists every level, as its own build of the encode garden shows.
    assert_eq!(
        hierarchy("{:file/name-format :triple-lowbar}"),
        "- Asset\n  - Audio\n    - Full\n      - mp3\n    - Trimmed\n      - mp3"
    );
    // Issue #91's rows: only the pages with a file.
    assert_eq!(
        hierarchy("{:file/name-format :triple-lowbar :lsg/hierarchy-rows :with-files}"),
        "- Asset/Audio/Full/mp3\n- Asset/Audio/Trimmed/mp3"
    );
}

#[test]
fn a_page_summary_cuts_a_long_hierarchy() {
    let links: String = (0..SUMMARY_HIERARCHY_ROWS + 2)
        .map(|n| format!("- [[Many/Page {n:02}]]\n"))
        .collect();
    let garden = Garden::new(&[("journals/2026_01_02.md", &links)]);
    let index = garden.load();
    let text = index.page_summary("Many").markdown();
    assert!(text.contains(&format!("- Page {:02}\n", SUMMARY_HIERARCHY_ROWS - 1)));
    assert!(!text.contains(&format!("- Page {:02}", SUMMARY_HIERARCHY_ROWS)));
    assert!(text.ends_with("\n\n2 more pages"));
}

#[test]
fn a_property_key_refers_to_its_page() {
    let files = |config: &str| {
        Garden::new(&[
            ("logseq/config.edn", config),
            (
                "pages/Tasks.md",
                "status:: open\n\n- Write it\n  Status:: done\n  collapsed:: true\n- See [[status]]\n",
            ),
        ])
    };
    let texts = |index: &GardenIndex, name: &str| -> Vec<String> {
        index
            .references(&Subject::Page(index.page_id(name)), false)
            .iter()
            .map(|place| {
                place
                    .range
                    .text(index.document(&place.path).unwrap().source())
                    .to_owned()
            })
            .collect()
    };
    let garden = files("{}\n");
    let index = garden.load();
    // Logseq's parser gives each block a reference to the page of each key it writes.
    assert_eq!(texts(&index, "status"), ["status", "Status", "[[status]]"]);
    assert!(
        index
            .page_summary("status")
            .markdown()
            .contains("3 references")
    );
    // A built-in key makes no page and refers to none.
    assert!(texts(&index, "collapsed").is_empty());

    let garden = files("{:property-pages/excludelist [:status]}\n");
    assert_eq!(texts(&garden.load(), "status"), ["[[status]]"]);
    let garden = files("{:property-pages/enabled? false}\n");
    assert_eq!(texts(&garden.load(), "status"), ["[[status]]"]);
}

#[test]
fn a_block_summary_names_its_parents_and_shortens_a_long_block() {
    let garden = Garden::new(&[(
        "pages/Outline.md",
        &format!(
            "- Top\n\t- Middle\n\t\t- one\n\t\t  id:: {FIRST}\n\t\t  two\n\t\t  three\n\t\t  four\n\t\t  five\n\t\t  six\n\t\t  seven\n- Next\n"
        ),
    )]);
    let index = garden.load();
    match index.block_summary(FIRST) {
        Summary::Block(block) => {
            assert_eq!(block.parents, ["Top", "Middle"]);
            assert_eq!(block.text, ["one", "two", "three", "four", "five", "…"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_block_summary_lists_its_children_as_logseqs_preview_does() {
    let garden = Garden::new(&[(
        "pages/Outline.md",
        &format!(
            "- Plan\n  id:: {FIRST}\n\t- Buy\n\t  second line\n\t\t- apples\n\t- Folded\n\t  collapsed:: true\n\t\t- hidden\n\t- Cook\n- Next\n"
        ),
    )]);
    let index = garden.load();
    let summary = index.block_summary(FIRST);
    match &summary {
        Summary::Block(block) => {
            assert_eq!(block.text, ["Plan"]);
            assert_eq!(
                block.children,
                [
                    (0, "Buy".to_owned()),
                    (1, "apples".to_owned()),
                    (0, "Folded".to_owned()),
                    (0, "Cook".to_owned()),
                ]
            );
            assert_eq!(block.more_children, 0);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        summary.markdown(),
        "**Outline**\n\nPlan\n\n- Buy\n  - apples\n- Folded\n- Cook\n\nNo references"
    );
}

#[test]
fn a_block_summary_shortens_a_long_list_of_children() {
    let mut text = format!("- Plan\n  id:: {FIRST}\n");
    for n in 0..SUMMARY_CHILD_ROWS + 3 {
        text.push_str(&format!("\t- step {n}\n"));
    }
    let garden = Garden::new(&[("pages/Outline.md", &text)]);
    let index = garden.load();
    let summary = index.block_summary(FIRST);
    match &summary {
        Summary::Block(block) => {
            assert_eq!(block.children.len(), SUMMARY_CHILD_ROWS);
            assert_eq!(block.more_children, 3);
        }
        other => panic!("{other:?}"),
    }
    assert!(
        summary
            .markdown()
            .contains("\n\n3 more blocks\n\nNo references")
    );
}

#[test]
fn a_block_summary_shows_a_childs_code_fence_as_written() {
    let garden = Garden::new(&[(
        "pages/Outline.md",
        &format!("- Plan\n  id:: {FIRST}\n\t- ```sh\n\t  ls\n\t  ```\n\t- Cook\n"),
    )]);
    let markdown = garden.load().block_summary(FIRST).markdown();
    assert!(markdown.contains("- \\`\\`\\`sh\n- Cook\n"), "{markdown}");
}

#[test]
fn a_collapsed_block_summary_hides_its_children() {
    let garden = Garden::new(&[(
        "pages/Outline.md",
        &format!("- Plan\n  id:: {FIRST}\n  collapsed:: true\n\t- Buy\n"),
    )]);
    match garden.load().block_summary(FIRST) {
        Summary::Block(block) => assert!(block.children.is_empty()),
        other => panic!("{other:?}"),
    }
}

fn hints(index: &GardenIndex, file: &str) -> Vec<(String, String)> {
    let document = index.document(path(file)).unwrap();
    let whole = SourceRange::new(0, document.source().len());
    index
        .block_hints(path(file), whole)
        .into_iter()
        .map(|hint| {
            let before = &document.source()[..hint.offset];
            (before[before.len() - 4..].to_owned(), hint.text)
        })
        .collect()
}

#[test]
fn block_hints_show_the_first_line_of_each_referenced_block() {
    let garden = sample();
    let index = garden.load();
    // The reference ends with `))` and the embed with `}}`; the journal's block is the one
    // Logseq gives the shared id.
    assert_eq!(
        hints(&index, "pages/Notes.md"),
        [
            ("01))".to_owned(), "Red and round".to_owned()),
            ("))}}".to_owned(), "Ate an [[fruit/apple]]".to_owned()),
        ]
    );
    assert!(hints(&index, "pages/Fruit.md").is_empty());
    assert!(
        index
            .block_hints(path("pages/None.md"), SourceRange::new(0, 10))
            .is_empty()
    );

    // Only the references that end inside the range.
    let notes = path("pages/Notes.md");
    let reference = format!("(({FIRST}))");
    let source = index.document(notes).unwrap().source();
    let end = source.find(&reference).unwrap() + reference.len();
    let first: Vec<_> = index.block_hints(notes, SourceRange::new(0, end));
    assert_eq!(first.len(), 1);
    assert_eq!((first[0].offset, first[0].id.as_str()), (end, FIRST));
    assert!(
        index
            .block_hints(notes, SourceRange::new(0, end - 1))
            .is_empty()
    );
}

/// Each embed's lines as `prefix` then `text`, one string per line.
fn embeds(index: &GardenIndex, file: &str) -> Vec<Vec<String>> {
    let document = index.document(path(file)).unwrap();
    let whole = SourceRange::new(0, document.source().len());
    index
        .embeds(path(file), whole)
        .into_iter()
        .map(|embed| {
            assert!(document.source()[embed.offset..].starts_with("{{embed"));
            embed
                .lines
                .into_iter()
                .map(|line| format!("{}{}", line.prefix, line.text))
                .collect()
        })
        .collect()
}

#[test]
fn a_block_embed_shows_the_block_and_the_children_logseq_shows() {
    let garden = Garden::new(&[
        (
            "pages/Plan.md",
            &format!(
                "- Plan for the week\n  id:: {FIRST}\n  second line\n\t- Buy apples\n\t\t- red ones\n\t- Folded\n\t  collapsed:: true\n\t\t- hidden child\n- Next top block\n-\n  id:: 66f1a2b0-0000-4000-8000-000000000003\n"
            ),
        ),
        (
            "pages/Notes.md",
            &format!(
                "- See {{{{embed (({FIRST}))}}}}\n- {{{{embed ((66f1a2b0-0000-4000-8000-00000000dead))}}}}\n- {{{{embed ((66f1a2b0-0000-4000-8000-000000000003))}}}}\n"
            ),
        ),
    ]);
    let index = garden.load();
    // The `id::` and `collapsed::` lines are hidden, a collapsed child hides its children,
    // the next top block is not part of the embed, an unknown id shows nothing, and a block
    // without text shows an empty bullet, as Logseq draws an empty box.
    assert_eq!(
        embeds(&index, "pages/Notes.md"),
        [
            vec![
                "┃ • Plan for the week",
                "┃   second line",
                "┃   • Buy apples",
                "┃     • red ones",
                "┃   • Folded",
            ],
            vec!["┃ • "],
        ]
    );
}

#[test]
fn an_embed_inside_an_embed_shows_in_its_own_frame_until_logseq_s_depth_limit() {
    let garden = Garden::new(&[
        (
            "pages/Blocks.md",
            &format!(
                "- Outer {{{{embed (({SHARED}))}}}}\n  id:: {FIRST}\n- Inner\n  id:: {SHARED}\n- Loop {{{{embed ((66f1a2b0-0000-4000-8000-000000000003))}}}}\n  id:: 66f1a2b0-0000-4000-8000-000000000003\n"
            ),
        ),
        (
            "pages/Notes.md",
            &format!(
                "- {{{{embed (({FIRST}))}}}}\n- {{{{embed ((66f1a2b0-0000-4000-8000-000000000003))}}}}\n"
            ),
        ),
    ]);
    let index = garden.load();
    let found = embeds(&index, "pages/Notes.md");
    assert_eq!(
        found[0],
        [
            format!("┃ • Outer {{{{embed (({SHARED}))}}}}"),
            "┃   ┃ • Inner".to_owned()
        ]
    );
    // A block that embeds itself shows one frame for each level Logseq draws, then the warning
    // Logseq shows.
    let looped = &found[1];
    assert_eq!(looped.len(), EMBED_DEPTH + 2);
    let warning = looped.last().unwrap();
    assert!(warning.ends_with(EMBED_TOO_DEEP), "{warning}");
    assert_eq!(warning.matches('┃').count(), EMBED_DEPTH + 1);
}

#[test]
fn a_page_embed_shows_the_title_then_the_blocks_logseq_shows() {
    let garden = Garden::new(&[
        (
            "pages/Plan.md",
            "title:: Plan\nalias:: Schedule\ntags:: [[Work]]\n\n- Week one\n  id:: 66f1a2b0-0000-4000-8000-000000000003\n\t- Buy apples\n- Folded\n  collapsed:: true\n\t- hidden child\n- Last\n",
        ),
        (
            "pages/Notes.md",
            "- {{embed [[plan]]}}\n- {{embed [[No File]]}}\n- {{embed [[Notes]]}}\n- {{embed [[schedule]]}}\n",
        ),
    ]);
    let index = garden.load();
    // The title as the page writes it, the page properties Logseq shows as the first block
    // without `title::`, and the blocks without `id::` and `collapsed::`, a collapsed block
    // hiding its children. A page without a file, the page that holds the embed and an alias
    // show only their titles, as Logseq does.
    assert_eq!(
        embeds(&index, "pages/Notes.md"),
        [
            vec![
                "┃ Plan",
                "┃ • alias:: Schedule",
                "┃   tags:: [[Work]]",
                "┃ • Week one",
                "┃   • Buy apples",
                "┃ • Folded",
                "┃ • Last",
            ],
            vec!["┃ No File"],
            vec!["┃ Notes"],
            vec!["┃ schedule"],
        ]
    );
    let document = index.document(path("pages/Notes.md")).unwrap();
    let whole = SourceRange::new(0, document.source().len());
    let views = index.embeds(path("pages/Notes.md"), whole);
    assert_eq!(views[0].target, EmbedTarget::Page("plan".to_owned()));
    assert_eq!(views[0].lines[0].kind, EmbedLineKind::Title);
}

#[test]
fn a_page_embedded_inside_its_own_embed_shows_only_its_title() {
    let garden = Garden::new(&[
        ("pages/A.md", "- In A\n\t- {{embed [[A]]}}\n"),
        ("pages/B.md", "- In B {{embed [[C]]}}\n"),
        ("pages/C.md", "- In C {{embed [[B]]}}\n"),
        ("pages/Notes.md", "- {{embed [[A]]}}\n- {{embed [[B]]}}\n"),
    ]);
    let index = garden.load();
    let found = embeds(&index, "pages/Notes.md");
    assert_eq!(
        found[0],
        ["┃ A", "┃ • In A", "┃   • {{embed [[A]]}}", "┃     ┃ A",]
    );
    // Two pages that embed each other repeat until Logseq's depth limit, as in Logseq.
    let warning = found[1].last().unwrap();
    assert!(warning.ends_with(EMBED_TOO_DEEP), "{warning}");
    assert_eq!(warning.matches('┃').count(), EMBED_DEPTH + 1);
}

#[test]
fn a_block_hint_skips_a_missing_block_and_shortens_a_long_line() {
    let long = "word ".repeat(30);
    let garden = Garden::new(&[
        (
            "pages/Blocks.md",
            &format!(
                "- ## Plan for é\n  id:: {FIRST}\n- {long}\n  id:: {SHARED}\n-\n  id:: 66f1a2b0-0000-4000-8000-000000000003\n"
            ),
        ),
        (
            "pages/Refs.md",
            &format!(
                "- (({FIRST})) and (({SHARED})) and (({FIRST}))\n- ((66f1a2b0-0000-4000-8000-00000000dead)) ((66f1a2b0-0000-4000-8000-000000000003))\n"
            ),
        ),
    ]);
    let index = garden.load();
    let found = hints(&index, "pages/Refs.md");
    let texts: Vec<&str> = found.iter().map(|(_, text)| text.as_str()).collect();
    let shortened = format!("{}…", &long[..HINT_CHARACTERS]);
    // A heading shows without its marks; a missing block and a block without text show
    // nothing.
    assert_eq!(texts, ["Plan for é", &shortened, "Plan for é"]);
}

#[test]
fn a_block_reference_gives_the_id_a_block_writes() {
    let garden = sample();
    let index = garden.load();
    let apple = path("pages/Fruit___Apple.md");
    // Anywhere in the block: its first line, its id line and the end of its last line.
    for needle in ["Red and round", "round\n", &format!("id:: {FIRST}")] {
        let found = index
            .block_reference_at(apple, offset_of(&index, "pages/Fruit___Apple.md", needle))
            .unwrap();
        assert_eq!(found.id, FIRST);
        assert_eq!(found.write, None);
        assert_eq!(found.reference(), format!("(({FIRST}))"));
        assert_eq!(found.embed(), format!("{{{{embed (({FIRST}))}}}}"));
    }
}

#[test]
fn a_block_reference_gives_a_block_without_an_id_a_new_one() {
    let garden = Garden::new(&[(
        "pages/Cake.md",
        "type:: recipe\n\n- Cake\n  serves:: 8\n\t- Step one\n\t  more text\n\t- ```rust\n\t  let x = 1;\n\t  ```\n",
    )]);
    let index = garden.load();
    let cake = path("pages/Cake.md");
    let source = index.document(cake).unwrap().source().to_owned();
    let written = |needle: &str| {
        let found = index
            .block_reference_at(cake, source.find(needle).unwrap())
            .unwrap();
        let write = found.write.clone().unwrap();
        assert_eq!(write.id, found.id);
        assert_eq!(write.path, cake);
        let mut text = source.clone();
        text.insert_str(write.insert_at, &write.text);
        text.replace(&found.id, "ID")
    };
    // After the block's properties, and before its children.
    assert_eq!(
        written("Cake"),
        source.replace("  serves:: 8\n", "  serves:: 8\n  id:: ID\n")
    );
    // From a later line of a nested block, with that block's indentation.
    assert_eq!(
        written("more text"),
        source.replace("\t- Step one\n", "\t- Step one\n\t  id:: ID\n")
    );
    // Before the text of a block that opens with a code block.
    assert_eq!(
        written("let x"),
        source.replace("\t- ```rust\n", "\t- id:: ID\n\t  ```rust\n")
    );
    // Two requests give two ids.
    let ids: Vec<String> = (0..2)
        .map(|_| index.block_reference_at(cake, source.len()).unwrap().id)
        .collect();
    assert_ne!(ids[0], ids[1]);
}

#[test]
fn a_block_reference_is_refused_outside_a_block_and_for_an_id_logseq_moves() {
    let garden = sample();
    garden.write("pages/Odd.md", "- Odd\n  id:: not a uuid\n");
    let index = garden.load();
    let apple = path("pages/Fruit___Apple.md");
    // The page properties come before the first bullet.
    assert_eq!(
        index.block_reference_at(apple, 0),
        Err(ReferenceRefusal::NoBlock)
    );
    assert_eq!(
        index.block_reference_at(path("pages/None.md"), 0),
        Err(ReferenceRefusal::NoBlock)
    );
    // The journal's block is the one Logseq gives the shared id.
    assert_eq!(
        index.block_reference_at(apple, offset_of(&index, "pages/Fruit___Apple.md", "Shared")),
        Err(ReferenceRefusal::IdOfAnotherBlock {
            id: SHARED.to_owned()
        })
    );
    assert_eq!(
        index
            .block_reference_at(path("journals/2026_01_02.md"), 3)
            .unwrap()
            .id,
        SHARED
    );
    assert_eq!(
        index.block_reference_at(path("pages/Odd.md"), 2),
        Err(ReferenceRefusal::UnreadableId)
    );
}

#[test]
fn a_range_lists_the_pages_without_a_file_it_names() {
    let garden = Garden::new(&[
        (
            "pages/Notes.md",
            "tags:: [[Fruit]], sweet\n\n- [[Fruit/Quince]] and #[[Not Yet]] and [[fruit/quince]]\n- {{embed [[Plum]]}} on [[2026-01-04]], see [[Fruit]] and [[Kept]] and [[/]]\n",
        ),
        ("pages/Fruit.md", "- A fruit\n"),
        // A file whose `title::` gives it another name sits where `Kept` would go.
        ("pages/Kept.md", "title:: Other\n\n- text\n"),
    ]);
    let index = garden.load();
    let notes = path("pages/Notes.md");
    let source = index.document(notes).unwrap().source().to_owned();
    let page = |name: &str, file: &str, journal| NewPage {
        name: name.into(),
        path: file.into(),
        journal,
    };
    assert_eq!(
        index.new_pages(notes, SourceRange::new(0, source.len())),
        [
            page("sweet", "pages/sweet.md", None),
            page("Fruit/Quince", "pages/Fruit___Quince.md", None),
            page("Not Yet", "pages/Not Yet.md", None),
            page("Plum", "pages/Plum.md", None),
            page(
                "Jan 4th, 2026",
                "journals/2026_01_04.md",
                JournalDate::new(2026, 1, 4)
            ),
        ]
    );
    // A cursor inside a link, at its last bracket and next to no link.
    let at = |needle: &str, inside: usize| {
        let offset = source.find(needle).unwrap() + inside;
        index.new_pages(notes, SourceRange::new(offset, offset))
    };
    assert_eq!(
        at("[[Fruit/Quince]]", 4),
        [page("Fruit/Quince", "pages/Fruit___Quince.md", None)]
    );
    assert_eq!(
        at("#[[Not Yet]]", "#[[Not Yet]]".len()),
        [page("Not Yet", "pages/Not Yet.md", None)]
    );
    assert_eq!(at("[[Fruit]] and", 3), []);
    assert_eq!(at(" and #", 1), []);
    assert_eq!(
        index.new_pages(path("pages/None.md"), SourceRange::new(0, 9)),
        []
    );

    // An empty buffer is no page's file, and a buffer with one empty bullet is.
    let mut index = index;
    assert!(index.set_buffer(path("pages/Plum.md"), String::new()));
    assert_eq!(at_all(&index, notes).len(), 5);
    assert!(index.set_buffer(path("pages/Plum.md"), NEW_PAGE_TEXT.into()));
    assert_eq!(
        index.page_id("plum"),
        PageId::Document(Path::new("pages/Plum.md").into())
    );
    assert_eq!(at_all(&index, notes).len(), 4);
}

fn at_all(index: &GardenIndex, file: &Path) -> Vec<NewPage> {
    let length = index.document(file).unwrap().source().len();
    index.new_pages(file, SourceRange::new(0, length))
}

#[test]
fn a_block_with_nested_blocks_turns_into_a_page() {
    let notes_text = "- Apple cake\n  collapsed:: true\n  type:: recipe\n\t- Peel the apples\n\t  id:: 66f1a2b0-0000-4000-8000-000000000009\n\t\t- with a knife\n\n\t- Bake\n- ## TODO [#A] Pear tart  \n\t- [[Quince Jam]]\n\t\t- Stir\n\t- No nested blocks\n- [[Fruit]]\n\t- A page with a file\n- Read #later\n\t- A tag in the name\n- 2026-01-04\n\t- A date\n";
    let garden = Garden::new(&[
        ("pages/Notes.md", notes_text),
        ("pages/Fruit.md", "- A fruit\n"),
    ]);
    let index = garden.load();
    let notes = path("pages/Notes.md");
    let source = index.document(notes).unwrap().source().to_owned();
    let at = |needle: &str, inside: usize| {
        let offset = source.find(needle).unwrap() + inside;
        index.block_page(notes, SourceRange::new(offset, offset))
    };
    let applied = |page: &BlockPage| {
        let mut text = source.clone();
        for edit in page.edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        text
    };

    // The cursor anywhere in the block's own lines, also on a property line.
    let cake = at("Apple cake", 3).unwrap();
    assert_eq!(at("type:: recipe", 2).as_ref(), Some(&cake));
    assert_eq!(cake.name, "Apple cake");
    assert_eq!(cake.path, PathBuf::from("pages/Apple cake.md"));
    assert!(!cake.journal);
    assert_eq!(
        cake.text,
        "- Peel the apples\n  id:: 66f1a2b0-0000-4000-8000-000000000009\n\t- with a knife\n\n- Bake"
    );
    assert!(
        applied(&cake).starts_with("- [[Apple cake]]\n  type:: recipe\n- ## TODO [#A] Pear tart")
    );

    // Heading marks, a task marker and a priority stay in front of the link.
    let tart = at("Pear tart", 0).unwrap();
    assert_eq!(tart.name, "Pear tart");
    assert_eq!(tart.text, "- [[Quince Jam]]\n\t- Stir\n- No nested blocks");
    assert!(applied(&tart).contains("- ## TODO [#A] [[Pear tart]]  \n- [[Fruit]]"));

    // A first line that is one link keeps its text.
    let jam = at("[[Quince Jam]]", 4).unwrap();
    assert_eq!(jam.name, "Quince Jam");
    assert_eq!(jam.text, "- Stir");
    assert_eq!(jam.edits.len(), 1);
    assert!(applied(&jam).contains("\t- [[Quince Jam]]\n\t- No nested blocks"));

    // A date names a journal.
    let day = at("2026-01-04", 0).unwrap();
    assert_eq!(day.name, "Jan 4th, 2026");
    assert_eq!(day.path, PathBuf::from("journals/2026_01_04.md"));
    assert!(day.journal);
    assert!(applied(&day).ends_with("- [[2026-01-04]]\n"));

    // No nested blocks and a first line with other markup.
    assert_eq!(at("No nested blocks", 0), None);
    assert_eq!(at("with a knife", 0), None);
    assert_eq!(at("Read #later", 0), None);
    // A page without a file gets no edit to a page's file.
    assert_eq!(cake.append, None);
    assert!(at("[[Fruit]]", 3).unwrap().append.is_some());
    // A selection that reaches into the nested blocks, and a document the index lacks.
    let start = source.find("Apple cake").unwrap();
    let end = source.find("Peel").unwrap();
    assert_eq!(index.block_page(notes, SourceRange::new(start, end)), None);
    assert_eq!(
        index.block_page(path("pages/None.md"), SourceRange::new(0, 0)),
        None
    );

    // A buffer at the file Logseq would create is that page's file.
    let mut index = index;
    assert!(index.set_buffer(path("pages/Apple cake.md"), "- text".into()));
    let offset = source.find("Apple cake").unwrap();
    let cake = index
        .block_page(notes, SourceRange::new(offset, offset))
        .unwrap();
    assert_eq!(cake.path, PathBuf::from("pages/Apple cake.md"));
    assert_eq!(cake.append.unwrap().range, SourceRange::new(6, 6));
}

#[test]
fn nested_blocks_go_to_the_end_of_a_page_that_has_a_file() {
    let notes_text = "- Fruit\n  collapsed:: true\n\t- Grows on trees\n\t\t- and bushes\n- TODO agrume\n\t- Sour\n- [[2026-01-04]]\n\t- A walk\n- Empty\n\t- First block\n- Bare\n\t- After the properties\n- No line break\n\t- At the end\n- Notes\n\t- The block's own page\n- Twin\n\t- Two pages answer\n";
    let garden = Garden::new(&[
        ("pages/Notes.md", notes_text),
        ("pages/Fruit.md", "type:: [[Category]]\n\n- A fruit\n"),
        ("pages/Citrus.md", "alias:: Agrume\n\n- Lemon\n"),
        ("journals/2026_01_04.md", "- Rain\n"),
        ("pages/Empty.md", "- Kept\n-\n"),
        ("pages/Bare.md", "type:: [[Category]]\n"),
        ("pages/No line break.md", "- Last"),
        ("pages/One.md", "alias:: Twin\n\n- one\n"),
        ("pages/Two.md", "alias:: Twin\n\n- two\n"),
    ]);
    let index = garden.load();
    let notes = path("pages/Notes.md");
    let source = index.document(notes).unwrap().source().to_owned();
    let at = |needle: &str| {
        let offset = source.find(needle).unwrap();
        index.block_page(notes, SourceRange::new(offset, offset))
    };
    let page_after = |page: &BlockPage| {
        let mut text = index.document(&page.path).unwrap().source().to_owned();
        let append = page.append.as_ref().unwrap();
        text.replace_range(append.range.start..append.range.end, &append.text);
        text
    };
    let notes_after = |page: &BlockPage| {
        let mut text = source.clone();
        for edit in page.edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        text
    };

    // A title: the nested blocks go after the page's last block, and the block is a link.
    let fruit = at("Fruit").unwrap();
    assert_eq!(fruit.name, "Fruit");
    assert_eq!(fruit.path, PathBuf::from("pages/Fruit.md"));
    assert!(!fruit.journal);
    assert_eq!(fruit.text, "- Grows on trees\n\t- and bushes");
    assert_eq!(
        page_after(&fruit),
        "type:: [[Category]]\n\n- A fruit\n- Grows on trees\n\t- and bushes\n"
    );
    assert!(notes_after(&fruit).starts_with("- [[Fruit]]\n- TODO agrume\n"));

    // An alias in another letter case: the action names the page's title, and the link
    // keeps the name as written.
    let citrus = at("agrume").unwrap();
    assert_eq!(citrus.name, "Citrus");
    assert_eq!(citrus.path, PathBuf::from("pages/Citrus.md"));
    assert_eq!(page_after(&citrus), "alias:: Agrume\n\n- Lemon\n- Sour\n");
    assert!(notes_after(&citrus).contains("- TODO [[agrume]]\n- [[2026-01-04]]"));

    // A link to a journal that has a file.
    let day = at("[[2026-01-04]]").unwrap();
    assert_eq!(day.name, "Jan 4th, 2026");
    assert_eq!(day.path, PathBuf::from("journals/2026_01_04.md"));
    assert!(day.journal);
    assert_eq!(page_after(&day), "- Rain\n- A walk\n");
    assert_eq!(day.edits.len(), 1);

    // An empty bullet at the end of the page gives its place to the nested blocks.
    assert_eq!(page_after(&at("Empty").unwrap()), "- Kept\n- First block\n");
    // A page that holds only properties gets an empty line before the blocks.
    assert_eq!(
        page_after(&at("Bare").unwrap()),
        "type:: [[Category]]\n\n- After the properties\n"
    );
    // A page without a line break at its end stays without one.
    assert_eq!(
        page_after(&at("No line break").unwrap()),
        "- Last\n- At the end"
    );

    // The block's own page, and a name that two pages answer to.
    assert_eq!(at("Notes"), None);
    assert_eq!(at("Twin"), None);
}

#[test]
fn a_nested_line_indented_less_than_the_first_keeps_the_block() {
    let garden = Garden::new(&[(
        "pages/Notes.md",
        "- Odd\n    - deeper first\n  - then shallower\n- Spaces\n  - one\n    - two\n",
    )]);
    let index = garden.load();
    let notes = path("pages/Notes.md");
    let source = index.document(notes).unwrap().source().to_owned();
    let at = |needle: &str| {
        let offset = source.find(needle).unwrap();
        index.block_page(notes, SourceRange::new(offset, offset))
    };
    assert_eq!(at("Odd"), None);
    assert_eq!(at("Spaces").unwrap().text, "- one\n  - two");
}

#[test]
fn highlights_name_the_subject_at_the_cursor_within_one_document() {
    let notes = format!(
        "alias:: [[Notebook]]\ntype:: food\n\n- [[Fruit/Apple]] and [[malus]] and #[[fruit/apple]]\n- (({FIRST})) and {{{{embed (({FIRST}))}}}} and [[Notebook]]\n  type:: meal\n- TODO Eat\n  SCHEDULED: <2026-01-02 Fri>\n- See [[Jan 2nd, 2026]] and plain text\n"
    );
    let garden = Garden::new(&[
        (
            "pages/Fruit___Apple.md",
            &format!("alias:: Malus\n\n- Red\n  id:: {FIRST}\n"),
        ),
        ("pages/Notes.md", &notes),
        ("journals/2026_01_02.md", "- A Friday\n"),
    ]);
    let index = garden.load();
    let path = Path::new("pages/Notes.md");
    let at = |needle: &str| notes.find(needle).unwrap() + 2;
    let texts = |offset: usize| -> Vec<(&str, bool)> {
        index
            .highlights(path, offset)
            .iter()
            .map(|highlight| (highlight.range.text(&notes), highlight.declaration))
            .collect()
    };

    // A page by its title, its alias and a tag.
    assert_eq!(
        texts(at("[[malus]]")),
        [
            ("[[Fruit/Apple]]", false),
            ("[[malus]]", false),
            ("#[[fruit/apple]]", false)
        ]
    );
    // The page's own alias is its declaration.
    assert_eq!(
        texts(at("[[Notebook]]")),
        [("[[Notebook]]", true), ("[[Notebook]]", false)]
    );
    // A block in another document: its references and embeds.
    let reference = format!("(({FIRST}))");
    let embed = format!("{{{{embed {reference}}}}}");
    assert_eq!(
        texts(at(&reference)),
        [(reference.as_str(), false), (embed.as_str(), false)]
    );
    // A property key.
    assert_eq!(texts(at("type::")), [("type", false), ("type", false)]);
    // A journal and the planning dates of its day.
    let journal = [("<2026-01-02 Fri>", false), ("[[Jan 2nd, 2026]]", false)];
    assert_eq!(texts(at("[[Jan 2nd")), journal);
    assert_eq!(texts(at("<2026-01-02")), journal);
    // Plain text and the keyword of a planning date.
    assert!(texts(at("plain text")).is_empty());
    assert!(texts(at("SCHEDULED")).is_empty());
    assert!(index.highlights(Path::new("pages/None.md"), 0).is_empty());

    // In the block's own document, its `id::` value is the declaration.
    let apple = Path::new("pages/Fruit___Apple.md");
    let source = index.document(apple).unwrap().source().to_owned();
    let found = index.highlights(apple, source.find(FIRST).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].range.text(&source), FIRST);
    assert!(found[0].declaration);
}

#[test]
fn syntax_tokens_mark_the_logseq_syntax_of_a_document_in_source_order() {
    let notes = format!(
        "alias:: Notebook\ntags:: [[Fruit]], food\n\n- [[Fruit/Apple]] and #red and [label]([[Pear]])\n- (({FIRST})) and {{{{embed (({FIRST}))}}}} and {{{{embed [[Pear]]}}}}\n  id:: {FIRST}\n- TODO Eat\n  SCHEDULED: <2026-01-02 Fri>\n- Plain `[[code]]` text\n"
    );
    let garden = Garden::new(&[("pages/Notes.md", &notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let found: Vec<(&str, TokenKind)> = document
        .syntax_tokens()
        .iter()
        .map(|token| (token.range.text(&notes), token.kind))
        .collect();
    let reference = format!("(({FIRST}))");
    let id_line = format!("id:: {FIRST}");
    assert_eq!(
        found,
        [
            ("alias", TokenKind::PropertyKey),
            ("Notebook", TokenKind::Page),
            ("tags", TokenKind::PropertyKey),
            ("[[Fruit]]", TokenKind::Page),
            ("food", TokenKind::Page),
            ("[[Fruit/Apple]]", TokenKind::Page),
            ("#red", TokenKind::Tag),
            ("[label]([[Pear]])", TokenKind::Page),
            (reference.as_str(), TokenKind::Block),
            ("{{embed", TokenKind::Macro),
            (reference.as_str(), TokenKind::Block),
            ("}}", TokenKind::Macro),
            ("{{embed", TokenKind::Macro),
            ("[[Pear]]", TokenKind::Page),
            ("}}", TokenKind::Macro),
            (id_line.as_str(), TokenKind::HiddenProperty),
            ("TODO", TokenKind::TaskMarker),
            ("<2026-01-02 Fri>", TokenKind::PlanningDate),
        ]
    );
}

#[test]
fn syntax_tokens_mark_each_property_line_logseq_hides_as_one_token() {
    let notes = "collapsed:: true\n\n- Pick [[Pear]]\n  collapsed:: true\n  Heading:: 2\n  background-color:: [[red]]\n  colour:: [[red]]\n  created-at::\n- DONE Wash\n  done:: 1700000000\n";
    let garden = Garden::new(&[("pages/Notes.md", notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let found: Vec<(&str, TokenKind)> = document
        .syntax_tokens()
        .iter()
        .map(|token| (token.range.text(notes), token.kind))
        .collect();
    assert_eq!(
        found,
        [
            ("collapsed:: true", TokenKind::HiddenProperty),
            ("[[Pear]]", TokenKind::Page),
            ("collapsed:: true", TokenKind::HiddenProperty),
            ("Heading:: 2", TokenKind::HiddenProperty),
            ("background-color:: [[red]]", TokenKind::HiddenProperty),
            ("colour", TokenKind::PropertyKey),
            ("[[red]]", TokenKind::Page),
            ("created-at::", TokenKind::HiddenProperty),
            ("DONE", TokenKind::TaskMarker),
            (" Wash", TokenKind::Text),
            ("done:: 1700000000", TokenKind::HiddenProperty),
        ]
    );
}

#[test]
fn syntax_tokens_hiding_also_mark_the_lines_of_the_given_keys() {
    let notes = "- Pick\n  Secret:: [[Pear]]\n  colour:: [[red]]\n";
    let garden = Garden::new(&[("pages/Notes.md", notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let text = |tokens: Vec<SyntaxToken>| -> Vec<(&str, TokenKind)> {
        tokens
            .iter()
            .map(|token| (token.range.text(notes), token.kind))
            .collect()
    };
    assert_eq!(
        text(document.syntax_tokens_hiding(&["secret".to_owned()])),
        [
            ("Secret:: [[Pear]]", TokenKind::HiddenProperty),
            ("colour", TokenKind::PropertyKey),
            ("[[red]]", TokenKind::Page),
        ]
    );
    assert_eq!(
        text(document.syntax_tokens()),
        [
            ("Secret", TokenKind::PropertyKey),
            ("[[Pear]]", TokenKind::Page),
            ("colour", TokenKind::PropertyKey),
            ("[[red]]", TokenKind::Page),
        ]
    );
}

#[test]
fn syntax_tokens_mark_the_task_marker_and_priority_of_each_first_line() {
    let notes = "- TODO [#A] Pick [[Pear]]\n  - ## DONE Pick\n- [#C] Wash\n- TODOS later\n- Pick TODO now\n- LATER\n- key:: value\n";
    let garden = Garden::new(&[("pages/Notes.md", notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let found: Vec<(&str, TokenKind)> = document
        .syntax_tokens()
        .iter()
        .map(|token| (token.range.text(notes), token.kind))
        .collect();
    assert_eq!(
        found,
        [
            ("TODO", TokenKind::TaskMarker),
            ("[#A]", TokenKind::Priority),
            ("[[Pear]]", TokenKind::Page),
            ("DONE", TokenKind::TaskMarker),
            (" Pick", TokenKind::Text),
            ("[#C]", TokenKind::Priority),
            ("LATER", TokenKind::TaskMarker),
            ("key", TokenKind::PropertyKey),
        ]
    );
}

#[test]
fn syntax_tokens_cover_each_highlight_between_the_tokens_inside_it() {
    let notes = "- ^^ripe [[Pear]] now^^ ==soon== ^^ no^^ `==code==`\n- DONE ^^Pick^^ it\n- ^^outer ==inner== more^^\n";
    let garden = Garden::new(&[("pages/Notes.md", notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let found: Vec<(&str, TokenKind, bool)> = document
        .syntax_tokens()
        .iter()
        .map(|token| (token.range.text(notes), token.kind, token.finished))
        .collect();
    assert_eq!(
        found,
        [
            ("^^ripe ", TokenKind::Highlight, false),
            ("[[Pear]]", TokenKind::Page, false),
            (" now^^", TokenKind::Highlight, false),
            ("==soon==", TokenKind::Highlight, false),
            ("DONE", TokenKind::TaskMarker, true),
            (" ", TokenKind::Text, true),
            ("^^Pick^^", TokenKind::Highlight, true),
            (" it", TokenKind::Text, true),
            ("^^outer ==inner== more^^", TokenKind::Highlight, false),
        ]
    );
}

#[test]
fn syntax_tokens_mark_the_name_and_braces_of_each_macro() {
    let notes = "- {{query (task TODO)}} and {{embed [[Pear]]}}\n- {{{Renderer :todo}}} `{{video x}}`\n- DONE {{cloze ripe}}\n- {{embed ((66f1a2b0-0000-4000-8000-000000000001))}}\n";
    let garden = Garden::new(&[("pages/Notes.md", notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let found: Vec<(&str, TokenKind, bool)> = document
        .syntax_tokens()
        .iter()
        .map(|token| (token.range.text(notes), token.kind, token.finished))
        .collect();
    assert_eq!(
        found,
        [
            ("{{query", TokenKind::Macro, false),
            ("}}", TokenKind::Macro, false),
            ("{{embed", TokenKind::Macro, false),
            ("[[Pear]]", TokenKind::Page, false),
            ("}}", TokenKind::Macro, false),
            ("{{{Renderer", TokenKind::Macro, false),
            ("}}}", TokenKind::Macro, false),
            ("DONE", TokenKind::TaskMarker, true),
            (" ", TokenKind::Text, true),
            ("{{cloze", TokenKind::Macro, true),
            (" ripe", TokenKind::Text, true),
            ("}}", TokenKind::Macro, true),
            ("{{embed", TokenKind::Macro, false),
            (
                "((66f1a2b0-0000-4000-8000-000000000001))",
                TokenKind::Block,
                false
            ),
            ("}}", TokenKind::Macro, false),
        ]
    );
}

#[test]
fn syntax_tokens_mark_the_opening_and_closing_lines_of_each_block() {
    let notes = "- a\n\t- #+BEGIN_QUERY\n\t  {:query [[Pear]]}\n\t  #+END_QUERY\n\t-\n\t  query-table:: false\n\t  #+BEGIN_QUERY\n\t  {:query [[Pear]]}\n\t  #+END_QUERY\n- #+begin_src python\n  x = 1\n  #+end_src\n- #+BEGIN_NOTE\n  #+BEGIN_QUOTE\n  q\n  #+END_QUOTE\n  #+END_NOTE\n- > md quote\n- #+BEGIN_EXAMPLE\n  e\n  #+END_EXAMPLE after\n- #+BEGIN_TIP\n  never closed\n";
    let garden = Garden::new(&[("pages/Notes.md", notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let found: Vec<(&str, TokenKind)> = document
        .syntax_tokens()
        .iter()
        .filter(|token| token.kind == TokenKind::BlockDelimiter)
        .map(|token| (token.range.text(notes), token.kind))
        .collect();
    assert_eq!(
        found,
        [
            ("#+BEGIN_QUERY", TokenKind::BlockDelimiter),
            ("#+END_QUERY", TokenKind::BlockDelimiter),
            ("#+BEGIN_QUERY", TokenKind::BlockDelimiter),
            ("#+END_QUERY", TokenKind::BlockDelimiter),
            ("#+begin_src", TokenKind::BlockDelimiter),
            ("#+end_src", TokenKind::BlockDelimiter),
            ("#+BEGIN_NOTE", TokenKind::BlockDelimiter),
            ("#+BEGIN_QUOTE", TokenKind::BlockDelimiter),
            ("#+END_QUOTE", TokenKind::BlockDelimiter),
            ("#+END_NOTE", TokenKind::BlockDelimiter),
            ("#+BEGIN_EXAMPLE", TokenKind::BlockDelimiter),
            ("#+END_EXAMPLE", TokenKind::BlockDelimiter),
        ]
    );
}

#[test]
fn syntax_tokens_mark_each_line_of_a_drawer_as_one_token() {
    let notes = "- DONE Pick [[Pear]]\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 15:20:11]--[2026-12-03 Thu 15:25:00] =>  00:04:49\n  :END:\n- Wash\n\t- Note\n\t  :notes:\n\t  see [[Pear]]\n\n\t  :END:\n- :LOGBOOK:\n  never closed\n";
    let garden = Garden::new(&[("pages/Notes.md", notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let found: Vec<(&str, TokenKind)> = document
        .syntax_tokens()
        .iter()
        .map(|token| (token.range.text(notes), token.kind))
        .collect();
    assert_eq!(
        found,
        [
            ("DONE", TokenKind::TaskMarker),
            (" Pick ", TokenKind::Text),
            ("[[Pear]]", TokenKind::Page),
            (":LOGBOOK:", TokenKind::Drawer),
            (
                "CLOCK: [2026-12-03 Thu 15:20:11]--[2026-12-03 Thu 15:25:00] =>  00:04:49",
                TokenKind::Drawer
            ),
            (":END:", TokenKind::Drawer),
            (":notes:", TokenKind::Drawer),
            ("see [[Pear]]", TokenKind::Drawer),
            (":END:", TokenKind::Drawer),
        ]
    );
}

#[test]
fn syntax_tokens_cover_the_first_line_of_a_finished_task() {
    let notes = "- DONE [#A] Pick [[Pear]] and #fruit  \n  SCHEDULED: <2026-01-02 Fri>\n- CANCELED Wash\n- CANCELLED [[Pear]]\n- TODO Eat [[Pear]]\n- ## DONE Pick\n";
    let garden = Garden::new(&[("pages/Notes.md", notes)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Notes.md")).unwrap();
    let found: Vec<(&str, TokenKind, bool)> = document
        .syntax_tokens()
        .iter()
        .map(|token| (token.range.text(notes), token.kind, token.finished))
        .collect();
    assert_eq!(
        found,
        [
            ("DONE", TokenKind::TaskMarker, true),
            (" ", TokenKind::Text, true),
            ("[#A]", TokenKind::Priority, true),
            (" Pick ", TokenKind::Text, true),
            ("[[Pear]]", TokenKind::Page, true),
            (" and ", TokenKind::Text, true),
            ("#fruit", TokenKind::Tag, true),
            ("<2026-01-02 Fri>", TokenKind::PlanningDate, false),
            ("CANCELED", TokenKind::TaskMarker, true),
            (" Wash", TokenKind::Text, true),
            ("CANCELLED", TokenKind::TaskMarker, true),
            (" ", TokenKind::Text, true),
            ("[[Pear]]", TokenKind::Page, true),
            ("TODO", TokenKind::TaskMarker, false),
            ("[[Pear]]", TokenKind::Page, false),
            ("DONE", TokenKind::TaskMarker, true),
            (" Pick", TokenKind::Text, true),
        ]
    );
}

fn timestamp_links(text: &str) -> Vec<(String, String, String)> {
    let garden = Garden::new(&[("pages/Talk.md", text)]);
    let index = garden.load();
    let document = index.document(Path::new("pages/Talk.md")).unwrap();
    index
        .timestamp_links(document)
        .into_iter()
        .map(|link| {
            (
                link.range.text(document.source()).to_owned(),
                link.target,
                link.time,
            )
        })
        .collect()
}

#[test]
fn a_youtube_timestamp_links_to_the_video_before_it_at_its_time() {
    let video = "{{video https://www.youtube.com/watch?v=MAicJ6KKccU}}";
    assert_eq!(
        timestamp_links(&format!(
            "- {video}\n\t- {{{{youtube-timestamp 99}}}} text\n\t- at {{{{youtube-timestamp 1:02:03}}}}\n"
        )),
        vec![
            (
                "{{youtube-timestamp 99}}".to_owned(),
                "https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s".to_owned(),
                "01:39".to_owned(),
            ),
            (
                "{{youtube-timestamp 1:02:03}}".to_owned(),
                "https://www.youtube.com/watch?v=MAicJ6KKccU&t=3723s".to_owned(),
                "01:02:03".to_owned(),
            ),
        ]
    );
}

#[test]
fn a_youtube_timestamp_plays_the_last_youtube_video_before_it() {
    let found = timestamp_links(
        "- {{youtube MAicJ6KKccU}}\n- {{video https://youtu.be/6cqVzgVQJfE}}\n\t- {{youtube-timestamp 5}}\n",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].1,
        "https://www.youtube.com/watch?v=6cqVzgVQJfE&t=5s"
    );
}

#[test]
fn a_youtube_timestamp_without_a_youtube_video_before_it_has_no_link() {
    assert!(
        timestamp_links(
            "- {{youtube-timestamp 5}}\n- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}\n"
        )
        .is_empty()
    );
    assert!(
        timestamp_links("- {{video https://vimeo.com/76979871}}\n\t- {{youtube-timestamp 5}}\n")
            .is_empty()
    );
}

#[test]
fn a_youtube_timestamp_logseq_cannot_read_has_no_link() {
    assert!(
        timestamp_links(
            "- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}\n\t- {{youtube-timestamp soon}}\n\t- {{youtube-timestamp 1:75}}\n"
        )
        .is_empty()
    );
}

fn garden_timestamp_links(files: &[(&str, &str)], page: &str) -> Vec<(String, String)> {
    let garden = Garden::new(files);
    let index = garden.load();
    let document = index.document(Path::new(page)).unwrap();
    index
        .timestamp_links(document)
        .into_iter()
        .map(|link| (link.range.text(document.source()).to_owned(), link.target))
        .collect()
}

const TALK: (&str, &str) = (
    "pages/Talk.md",
    "- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}\n",
);

#[test]
fn a_youtube_timestamp_plays_the_video_an_embedded_page_shows() {
    assert_eq!(
        garden_timestamp_links(
            &[
                TALK,
                (
                    "pages/Notes.md",
                    "- {{youtube-timestamp 3}} before\n- {{embed [[Talk]]}}\n\t- {{youtube-timestamp 99}} parsing\n"
                ),
            ],
            "pages/Notes.md",
        ),
        vec![(
            "{{youtube-timestamp 99}}".to_owned(),
            "https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s".to_owned(),
        )]
    );
}

#[test]
fn a_youtube_timestamp_plays_the_video_in_an_embedded_block_and_its_children() {
    let id = "6a0f3d1e-1111-4222-8333-444455556666";
    let source = format!(
        "- Intro\n  id:: {id}\n\t- {{{{youtube 6cqVzgVQJfE}}}}\n- {{{{youtube MAicJ6KKccU}}}}\n"
    );
    let found = garden_timestamp_links(
        &[
            ("pages/Source.md", &source),
            (
                "pages/Notes.md",
                &format!("- {{{{embed (({id}))}}}} {{{{youtube-timestamp 5}}}}\n"),
            ),
        ],
        "pages/Notes.md",
    );
    assert_eq!(
        found,
        vec![(
            "{{youtube-timestamp 5}}".to_owned(),
            "https://www.youtube.com/watch?v=6cqVzgVQJfE&t=5s".to_owned(),
        )]
    );
}

#[test]
fn a_youtube_timestamp_plays_a_video_through_two_embeds() {
    let found = garden_timestamp_links(
        &[
            TALK,
            ("pages/Middle.md", "- {{embed [[Talk]]}}\n"),
            (
                "pages/Notes.md",
                "- {{embed [[Middle]]}}\n\t- {{youtube-timestamp 7}}\n",
            ),
        ],
        "pages/Notes.md",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].1,
        "https://www.youtube.com/watch?v=MAicJ6KKccU&t=7s"
    );
}

#[test]
fn an_embed_without_a_youtube_video_keeps_the_video_before_it() {
    let found = garden_timestamp_links(
        &[
            ("pages/Fruit.md", "- Apples\n"),
            (
                "pages/Notes.md",
                "- {{youtube 6cqVzgVQJfE}}\n- {{embed [[Fruit]]}}\n- {{embed [[Nowhere]]}}\n\t- {{youtube-timestamp 5}}\n",
            ),
        ],
        "pages/Notes.md",
    );
    assert_eq!(
        found[0].1,
        "https://www.youtube.com/watch?v=6cqVzgVQJfE&t=5s"
    );
}

#[test]
fn an_embed_of_its_own_page_shows_no_video() {
    assert!(
        garden_timestamp_links(
            &[(
                "pages/Loop.md",
                "- {{embed [[Loop]]}}\n\t- {{youtube-timestamp 5}}\n"
            )],
            "pages/Loop.md",
        )
        .is_empty()
    );
}

fn unlinked(files: &[(&str, &str)], page: &str) -> Vec<(String, String)> {
    let garden = Garden::new(files);
    let index = garden.load();
    index
        .unlinked_references(Path::new(page))
        .into_iter()
        .map(|reference| {
            let source = index.document(&reference.path).unwrap().source();
            (
                slashes(&reference.path),
                source[reference.range.start..reference.range.end].to_owned(),
            )
        })
        .collect()
}

#[test]
fn unlinked_references_name_the_title_or_an_alias_without_a_link() {
    let found = unlinked(
        &[
            (
                "pages/Fruit___Pear.md",
                "alias:: Pyrus\n\n- A pear\n- fruit/pear again\n",
            ),
            (
                "pages/Notes.md",
                "- Bought FRUIT/PEAR today\n- [[Fruit/Pear]] and #[[fruit/pear]] are links\n- See pyrus and Fruit/Pear\n\t- Café pyrus\n- fruit/pears is another word\n",
            ),
            ("journals/2026_01_02.md", "- #pyrus\n- xpyrus\n- (pyrus)\n"),
        ],
        "pages/Fruit___Pear.md",
    );
    assert_eq!(
        found,
        [
            ("journals/2026_01_02.md".to_owned(), "pyrus".to_owned()),
            ("pages/Notes.md".to_owned(), "FRUIT/PEAR".to_owned()),
            ("pages/Notes.md".to_owned(), "pyrus".to_owned()),
            ("pages/Notes.md".to_owned(), "pyrus".to_owned()),
        ]
    );
}

#[test]
fn unlinked_references_skip_logbooks_and_read_page_properties() {
    let found = unlinked(
        &[
            ("pages/tmux.md", "- A terminal multiplexer\n"),
            (
                "pages/Notes.md",
                "type:: tmux\n\n- DONE set up\n  :LOGBOOK:\n  CLOCK: [2026-01-02 Fri 10:00] tmux\n  :END:\n",
            ),
        ],
        "pages/tmux.md",
    );
    assert_eq!(found, [("pages/Notes.md".to_owned(), "tmux".to_owned())]);
}

#[test]
fn a_page_without_a_file_has_no_unlinked_references() {
    assert!(unlinked(&[("pages/Notes.md", "- tmux\n")], "pages/tmux.md").is_empty());
}

#[test]
fn blocks_move_with_their_children_to_the_end_of_another_page() {
    let notes_text = "title:: Notes\n\n- Apple cake\n  type:: recipe\n\t- Peel four\n\t  id:: 66f1a2b0-0000-4000-8000-000000000009\n\t\t- with a knife\n\t- Bake\n- Pear tart\n\t- Slice\n- Ideas\n";
    let garden = Garden::new(&[
        ("pages/Notes.md", notes_text),
        ("pages/Fruit.md", "alias:: Obst\n\n- A fruit\n"),
        ("pages/Empty.md", "- Kept\n-\n"),
    ]);
    let index = garden.load();
    let notes = path("pages/Notes.md");
    let source = index.document(notes).unwrap().source().to_owned();
    let offset = |needle: &str| source.find(needle).unwrap();
    let at = |needle: &str, name: &str| {
        let at = offset(needle) + 2;
        index.move_blocks(notes, SourceRange::new(at, at), name)
    };
    let notes_after = |moved: &BlockMove| {
        let mut text = source.clone();
        for edit in moved.edits.iter().rev() {
            text.replace_range(edit.range.start..edit.range.end, &edit.text);
        }
        text
    };
    let page_after = |moved: &BlockMove| {
        let page = index.document(&moved.path).unwrap().source().to_owned();
        let append = moved.append.as_ref().unwrap();
        let mut text = page;
        text.replace_range(append.range.start..append.range.end, &append.text);
        text
    };

    // A nested block with its children and its id, by an alias.
    let peel = at("Peel four", "obst").unwrap();
    assert_eq!(peel.name, "Fruit");
    assert_eq!(peel.path, PathBuf::from("pages/Fruit.md"));
    assert_eq!(peel.title(), "Move the block to Fruit");
    assert_eq!(
        page_after(&peel),
        "alias:: Obst\n\n- A fruit\n- Peel four\n  id:: 66f1a2b0-0000-4000-8000-000000000009\n\t- with a knife\n"
    );
    assert_eq!(
        notes_after(&peel),
        "title:: Notes\n\n- Apple cake\n  type:: recipe\n\t- Bake\n- Pear tart\n\t- Slice\n- Ideas\n"
    );

    // A range from a child to the next top-level block moves both, each at the top level.
    let range = SourceRange::new(offset("\t- Bake"), offset("- Pear tart") + 3);
    let two = index
        .move_blocks(notes, range, "[[Kitchen/Later]]")
        .unwrap();
    assert_eq!(two.blocks, 2);
    assert_eq!(two.title(), "Move 2 blocks to Kitchen/Later");
    assert_eq!(two.path, PathBuf::from("pages/Kitchen___Later.md"));
    assert_eq!(two.append, None);
    assert_eq!(two.new_file_text(), "- Bake\n- Pear tart\n\t- Slice\n");
    assert!(notes_after(&two).ends_with("\t\t- with a knife\n- Ideas\n"));

    // An empty bullet at the end of the page gives its place to the blocks.
    assert_eq!(
        page_after(&at("Ideas", "Empty").unwrap()),
        "- Kept\n- Ideas\n"
    );

    // A journal without a file.
    let day = at("Ideas", "Jan 5th, 2026").unwrap();
    assert!(day.journal);
    assert_eq!(day.path, PathBuf::from("journals/2026_01_05.md"));

    // The last block of a page without a line break at its end.
    let garden = Garden::new(&[("pages/Last.md", "- First\n- Last")]);
    let last_index = garden.load();
    let last = path("pages/Last.md");
    let end = last_index.document(last).unwrap().source().len();
    let moved = last_index
        .move_blocks(last, SourceRange::new(end, end), "Other")
        .unwrap();
    assert_eq!(moved.edits[0].range, SourceRange::new(7, end));

    // Refusals.
    assert_eq!(
        at("Ideas", "notes"),
        Err(MoveRefusal::SamePage("Notes".to_owned()))
    );
    assert_eq!(at("Ideas", " "), Err(MoveRefusal::NoName));
    assert_eq!(
        index.move_blocks(notes, SourceRange::new(2, 2), "Fruit"),
        Err(MoveRefusal::NoBlock)
    );
}

/// The titles of the blocks scheduled or due from `today`, with their dates.
fn scheduled(index: &GardenIndex, today: &str) -> Vec<(String, Vec<String>)> {
    let today = crate::journals::DateFormat::parse("yyyy-MM-dd")
        .unwrap()
        .read(today)
        .unwrap();
    index
        .scheduled_and_deadlines(today)
        .into_iter()
        .map(|block| {
            (
                block.title.to_owned(),
                block.dates.iter().map(|d| (*d).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn the_scheduled_list_holds_open_blocks_of_the_coming_week() {
    let garden = Garden::new(&[
        (
            "pages/A.md",
            "- TODO Pay rent\n  SCHEDULED: <2026-12-28 Mon>\n- LATER Call\n  DEADLINE: <2027-01-04 Mon>\n- TODO Far\n  SCHEDULED: <2027-01-05 Tue>\n",
        ),
        (
            "pages/B.md",
            "- DONE Paid\n  SCHEDULED: <2026-12-29 Tue>\n- CANCELED Trip\n  SCHEDULED: <2026-12-29 Tue>\n- TODO Late\n  SCHEDULED: <2026-12-27 Sun>\n- TODO Water plants\n  SCHEDULED: <2026-12-20 Sun .+1d>\n- ```\n  SCHEDULED: <2026-12-29 Tue>\n  ```\n",
        ),
        (
            "pages/C.md",
            "- Dentist\n  SCHEDULED: <2026-12-30 Wed>\n- parent\n\t- NOW Draft\n\t  SCHEDULED: <2026-12-29 Tue>\n\t  DEADLINE: <2026-12-31 Thu>\n",
        ),
    ]);
    let index = garden.load();
    let s = |text: &str| text.to_owned();
    assert_eq!(
        scheduled(&index, "2026-12-28"),
        [
            (s("TODO Pay rent"), vec![s("SCHEDULED: <2026-12-28 Mon>")]),
            (s("LATER Call"), vec![s("DEADLINE: <2027-01-04 Mon>")]),
            (
                s("TODO Water plants"),
                vec![s("SCHEDULED: <2026-12-20 Sun .+1d>")]
            ),
            (s("Dentist"), vec![s("SCHEDULED: <2026-12-30 Wed>")]),
            (
                s("NOW Draft"),
                vec![
                    s("SCHEDULED: <2026-12-29 Tue>"),
                    s("DEADLINE: <2026-12-31 Thu>")
                ]
            ),
        ]
    );
}

#[test]
fn the_scheduled_list_looks_as_far_ahead_as_the_settings_say() {
    let garden = Garden::new(&[
        ("logseq/config.edn", "{:scheduled/future-days 14}\n"),
        ("pages/A.md", "- TODO Far\n  SCHEDULED: <2027-01-07 Thu>\n"),
        (
            "pages/B.md",
            "- TODO Habit\n  SCHEDULED: <2026-12-01 Tue .+2d/3d>\n- TODO Moved\n  SCHEDULED: <2026-12-29 Tue>\n  SCHEDULED: <2027-03-01 Mon>\n",
        ),
    ]);
    let index = garden.load();
    // A habit's repeater counts; of two SCHEDULED lines, the last one holds the date.
    assert_eq!(
        scheduled(&index, "2026-12-28"),
        [
            (
                "TODO Far".to_owned(),
                vec!["SCHEDULED: <2027-01-07 Thu>".to_owned()]
            ),
            (
                "TODO Habit".to_owned(),
                vec!["SCHEDULED: <2026-12-01 Tue .+2d/3d>".to_owned()]
            ),
        ]
    );
    let garden = Garden::new(&[
        (
            "logseq/config.edn",
            "{:scheduled/future-days 9223372036854775807}\n",
        ),
        ("pages/A.md", "- TODO Far\n  SCHEDULED: <2099-01-07 Thu>\n"),
    ]);
    assert_eq!(scheduled(&garden.load(), "2026-12-28").len(), 1);
}

/// The NOW and NEXT lists of `today` in a garden without a config, which gets Logseq's
/// template queries: each block as its list's name and its title.
fn now_next(garden: &Garden, today: &str) -> Vec<(&'static str, String)> {
    garden.delete(CONFIG_PATH);
    journal_queries(&garden.load(), today)
        .into_iter()
        .flat_map(|(title, outcome)| {
            let list = if title.ends_with("NOW") {
                "NOW"
            } else {
                "NEXT"
            };
            outcome
                .expect("the template's queries run")
                .into_iter()
                .map(move |text| (list, text))
        })
        .collect()
}

#[test]
fn the_now_list_holds_tasks_in_progress_on_the_last_two_weeks_of_journals() {
    let garden = Garden::new(&[
        ("journals/2026_12_28.md", "- NOW Draft\n- TODO Today\n"),
        ("journals/2026_12_14.md", "- DOING [#B] Review\n"),
        ("journals/2026_12_13.md", "- NOW Old\n"),
        ("journals/2026_12_20.md", "- NOW [#A] Urgent\n"),
        ("pages/Work.md", "- NOW Elsewhere\n"),
    ]);
    let s = |list: &'static str, text: &str| (list, text.to_owned());
    assert_eq!(
        now_next(&garden, "2026-12-28"),
        [
            s("NOW", "NOW [#A] Urgent"),
            s("NOW", "DOING [#B] Review"),
            s("NOW", "NOW Draft"),
        ]
    );
}

#[test]
fn the_next_list_holds_tasks_to_do_on_the_coming_weeks_journals() {
    let garden = Garden::new(&[
        ("journals/2026_12_28.md", "- TODO Today\n"),
        (
            "journals/2026_12_29.md",
            "- TODO Buy milk\n- DONE Paid\n- NOW Soon\n",
        ),
        ("journals/2027_01_03.md", "- LATER Call\n- DOING Not next\n"),
        ("journals/2027_01_04.md", "- TODO Too far\n"),
    ]);
    let s = |list: &'static str, text: &str| (list, text.to_owned());
    assert_eq!(
        now_next(&garden, "2026-12-28"),
        [
            s("NEXT", "TODO Buy milk"),
            s("NEXT", "NOW Soon"),
            s("NEXT", "LATER Call"),
        ]
    );
}

#[test]
fn the_now_list_leaves_a_task_inside_a_listed_task_to_its_parent() {
    let garden = Garden::new(&[(
        "journals/2026_12_28.md",
        "- NOW Parent\n\t- NOW Child\n\t\t- NOW Grandchild\n- Notes\n\t- NOW Under notes\n- ## NOW Plan\n- NOWHERE to go\n",
    )]);
    let s = |list: &'static str, text: &str| (list, text.to_owned());
    // Logseq leaves out a block whose direct parent is listed, so the grandchild of a listed
    // block whose own parent is left out stays out too: its parent is in the result.
    assert_eq!(
        now_next(&garden, "2026-12-28"),
        [
            s("NOW", "NOW Parent"),
            s("NOW", "NOW Under notes"),
            s("NOW", "## NOW Plan"),
        ]
    );
}

/// The journal default queries of `today`, each as its title and its items' texts, or the
/// reason it can't run.
fn journal_queries(index: &GardenIndex, today: &str) -> Vec<(String, Result<Vec<String>, String>)> {
    let today = crate::journals::DateFormat::parse("yyyy-MM-dd")
        .unwrap()
        .read(today)
        .unwrap();
    index
        .journal_queries(&mut super::QueryIndex::default(), today)
        .into_iter()
        .map(|query| {
            let outcome = query
                .outcome
                .map(|items| items.into_iter().map(|item| item.text).collect());
            (query.title, outcome)
        })
        .collect()
}

/// The `:default-queries` of the config Logseq writes into a new graph, with its comments.
const TEMPLATE_DEFAULT_QUERIES: &str = r#"{:default-queries
 {:journals
  [{:title "🔨 NOW"
    :query [:find (pull ?h [*])
            :in $ ?start ?today
            :where
            [?h :block/marker ?marker]
            [(contains? #{"NOW" "DOING"} ?marker)]
            [?h :block/page ?p]
            [?p :block/journal? true]
            [?p :block/journal-day ?d]
            [(>= ?d ?start)]
            [(<= ?d ?today)]]
    :inputs [:14d :today]
    :result-transform (fn [result]
                        (sort-by (fn [h]
                                   (get h :block/priority "Z")) result))
    :group-by-page? false
    :collapsed? false}
   {:title "📅 NEXT"
    :query [:find (pull ?h [*])
            :in $ ?start ?next
            :where
            [?h :block/marker ?marker]
            [(contains? #{"NOW" "LATER" "TODO"} ?marker)]
            [?h :block/page ?p]
            [?p :block/journal? true]
            [?p :block/journal-day ?d]
            [(> ?d ?start)]
            [(< ?d ?next)]]
    :inputs [:today :7d-after]
    :group-by-page? false
    :collapsed? false}]}}
"#;

#[test]
fn a_garden_without_a_config_gets_the_now_and_next_queries_logseq_writes_into_one() {
    let files = [
        ("journals/2026_12_28.md", "- NOW Draft\n"),
        ("journals/2026_12_29.md", "- TODO Buy milk\n"),
    ];
    let expected = [
        ("🔨 NOW".to_owned(), Ok(vec!["NOW Draft".to_owned()])),
        ("📅 NEXT".to_owned(), Ok(vec!["TODO Buy milk".to_owned()])),
    ];
    let garden = Garden::new(&files);
    garden.delete(CONFIG_PATH);
    assert_eq!(journal_queries(&garden.load(), "2026-12-28"), expected);
    let mut with_config = files.to_vec();
    with_config.push((CONFIG_PATH, TEMPLATE_DEFAULT_QUERIES));
    assert_eq!(
        journal_queries(&Garden::new(&with_config).load(), "2026-12-28"),
        expected
    );
}

#[test]
fn a_config_without_default_queries_gets_none() {
    let garden = Garden::new(&[
        (CONFIG_PATH, "{:journal/page-title-format \"yyyy-MM-dd\"}\n"),
        ("journals/2026_12_28.md", "- NOW Draft\n"),
    ]);
    assert_eq!(journal_queries(&garden.load(), "2026-12-28"), []);
}

#[test]
fn a_graphs_own_default_queries_run_in_config_order() {
    let garden = Garden::new(&[
        (
            CONFIG_PATH,
            r#"{:default-queries {:journals [
  {:title "Waiting" :query (task WAITING)}
  {:title [:h3 "Work"] :query "[[Work]]"}
  {:query (task LATER)}
  {:title "Doing" :query [:find (pull ?b [*]) :where [?b :block/marker "DOING"]]}
  {:title "Typed" :query [:find (pull ?p [*]) :where [?p :block/properties ?props] [(get ?props :type) ?t] [(= ?t "project")]]}
  {:title "Broken" :query "(and [[x]]"}
]}}
"#,
        ),
        ("pages/Work.md", "- WAITING Reply\n- See [[Work]]\n"),
        ("pages/Other.md", "- DOING Review\n"),
        (
            "pages/Plan.md",
            "type:: project\n\n- LATER Write [[Work]]\n",
        ),
    ]);
    let found = journal_queries(&garden.load(), "2026-12-28");
    let titles: Vec<&str> = found.iter().map(|(title, _)| title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Waiting",
            "Work",
            "(task LATER)",
            "Doing",
            "Typed",
            "Broken"
        ]
    );
    assert_eq!(found[0].1, Ok(vec!["WAITING Reply".to_owned()]));
    assert_eq!(
        found[1].1,
        Ok(vec![
            "LATER Write [[Work]]".to_owned(),
            "WAITING Reply".to_owned(),
            "See [[Work]]".to_owned()
        ])
    );
    assert_eq!(found[2].1, Ok(vec!["LATER Write [[Work]]".to_owned()]));
    assert_eq!(found[3].1, Ok(vec!["DOING Review".to_owned()]));
    assert_eq!(found[4].1, Ok(vec!["Plan".to_owned()]));
    assert_eq!(found[5].1, Err("it doesn't read: unclosed (".to_owned()));
}

#[test]
fn a_changed_now_query_runs_as_written() {
    let changed = TEMPLATE_DEFAULT_QUERIES.replacen(":14d", ":30d", 1);
    let garden = Garden::new(&[
        (CONFIG_PATH, changed.as_str()),
        ("journals/2026_12_28.md", "- NOW Draft\n"),
        ("journals/2026_12_01.md", "- NOW Older\n"),
        ("journals/2026_11_27.md", "- NOW Too old\n"),
    ]);
    let found = journal_queries(&garden.load(), "2026-12-28");
    assert_eq!(found[0].0, "🔨 NOW");
    assert_eq!(
        found[0].1,
        Ok(vec!["NOW Older".to_owned(), "NOW Draft".to_owned()])
    );
    assert_eq!(found[1].1, Ok(vec![]));
}

#[test]
fn a_journal_file_whose_name_is_no_date_does_not_stop_a_block_query() {
    let garden = Garden::new(&[
        ("journals/2026_12_28.md", "- NOW Draft\n"),
        ("journals/notes.md", "- NOW Not a journal\n"),
    ]);
    assert_eq!(
        now_next(&garden, "2026-12-28"),
        [("NOW", "NOW Draft".to_owned())]
    );
}

#[test]
fn a_default_query_runs_or_not_and_rules() {
    let garden = Garden::new(&[
        (
            CONFIG_PATH,
            r#"{:default-queries {:journals [
  {:title "Open" :query [:find (pull ?b [*]) :where [?b :block/marker ?m] (not [(contains? #{"DONE" "CANCELED"} ?m)])]}
  {:title "Links" :query [:find (pull ?b [*]) :in $ % :where (links ?b "work")]
   :rules [[(links ?b ?name) [?b :block/refs ?p] [?p :block/name ?name]]]}
]}}"#,
        ),
        (
            "pages/Work.md",
            "- TODO Write
- DONE Paid
",
        ),
        (
            "pages/Home.md",
            "- Plan [[Work]]
",
        ),
    ]);
    let found = journal_queries(&garden.load(), "2026-12-28");
    assert_eq!(
        found,
        [
            ("Open".to_owned(), Ok(vec!["TODO Write".to_owned()])),
            ("Links".to_owned(), Ok(vec!["Plan [[Work]]".to_owned()])),
        ]
    );
}

#[test]
fn a_default_query_reads_scheduled_deadline_tags_and_namespace() {
    let garden = Garden::new(&[
        (
            CONFIG_PATH,
            r#"{:default-queries {:journals [
  {:title "Next" :query [:find (pull ?b [*]) :in $ ?start ?next
     :where (or [?b :block/scheduled ?d] [?b :block/deadline ?d]) [(> ?d ?start)] [(< ?d ?next)]]
   :inputs [:today :+7d]}
  {:title "Books" :query [:find (pull ?p [*]) :where (page-tags ?p #{"book"})]}
  {:title "Hypotheses" :query [:find (pull ?p [*]) :where (namespace ?p "project/hypothesis")]}
  {:title "Fiction" :query [:find (pull ?p [*]) :where (page-tags ?p #{"fiction"})]}
  {:title "Novel" :query [:find (pull ?p [*]) :where (page-tags ?p #{"novel"})]}
  {:title "Journal tags" :query [:find (pull ?p [*]) :where [?t :block/journal? true] [?p :block/tags ?t]]}
  {:title "Journals" :query [:find (pull ?p [*]) :where [?p :block/journal? true]]}
]}}"#,
        ),
        (
            "pages/Work.md",
            "- TODO Write
  SCHEDULED: <2026-12-30 Wed>
- TODO Pay
  DEADLINE: <2027-01-02 Sat>
  SCHEDULED: <2026-12-20 Sun>
- TODO Plan
  SCHEDULED: <2027-02-01 Mon>
- TODO Undated
",
        ),
        ("pages/Dune.md", "tags:: [[Book]], sci-fi\n\n- Desert\n"),
        ("pages/Rust.md", "tags:: language\n\n- Safe\n"),
        (
            "pages/project___hypothesis___memory.md",
            "title:: Project/Hypothesis/Memory\n\n- Open\n",
        ),
        (
            "pages/project___other.md",
            "title:: Project/Other\n\n- Other\n",
        ),
        ("pages/Notes.md", "- Idea\n  tags:: book\n"),
        ("pages/Novel.md", "alias:: Fiction\n\n- Long\n"),
        ("pages/Emma.md", "tags:: Fiction\n\n- Austen\n"),
        // One journal written in two date formats, and a comma inside a link.
        ("journals/2026_12_29.md", "- Today\n"),
        (
            "pages/Trip.md",
            "tags:: [[Dec 29th, 2026]], [[2026-12-29]]\n\n- Pack\n",
        ),
    ]);
    let found = journal_queries(&garden.load(), "2026-12-28");
    assert_eq!(
        found,
        [
            (
                "Next".to_owned(),
                Ok(vec!["TODO Write".to_owned(), "TODO Pay".to_owned()])
            ),
            ("Books".to_owned(), Ok(vec!["Dune".to_owned()])),
            (
                "Hypotheses".to_owned(),
                Ok(vec!["Project/Hypothesis/Memory".to_owned()])
            ),
            // A tag that names an alias links the alias's own page, as in Logseq's database.
            ("Fiction".to_owned(), Ok(vec!["Emma".to_owned()])),
            ("Novel".to_owned(), Ok(vec![])),
            ("Journal tags".to_owned(), Ok(vec!["Trip".to_owned()])),
            ("Journals".to_owned(), Ok(vec!["Dec 29th, 2026".to_owned()])),
        ]
    );
}

#[test]
fn a_default_query_lsg_cannot_run_yet_names_the_form() {
    let garden = Garden::new(&[(
        CONFIG_PATH,
        r#"{:default-queries {:journals [{:title "Open" :query [:find (pull ?b [*]) :where [?b :block/uuid ?d]]}]}}"#,
    )]);
    let found = journal_queries(&garden.load(), "2026-12-28");
    assert_eq!(
        found,
        [("Open".to_owned(), Err("it uses :block/uuid".to_owned()))]
    );
}

#[test]
fn a_journals_folder_inside_the_pages_folder_is_read_once() {
    let garden = Garden::new(&[
        (
            CONFIG_PATH,
            "{:pages-directory \"notes\" :journals-directory \"notes/daily\"}\n",
        ),
        ("notes/Fruit.md", "- [[Jan 2nd, 2026]]\n"),
        ("notes/daily/2026_01_02.md", "- [[Fruit]]\n"),
    ]);
    let index = garden.load();
    assert_eq!(index.len(), 2);
    assert_eq!(
        index.page_id("Jan 2nd, 2026"),
        PageId::Document(Path::new("notes/daily/2026_01_02.md").into())
    );
    assert_eq!(index.occurrences_of_page(&index.page_id("Fruit")).len(), 1);
}

/// The Journals view's titles and whether more follow, and each journal's referencing paths.
fn recent(
    index: &GardenIndex,
    today: &str,
    skip: usize,
    take: usize,
) -> (Vec<(String, bool, Vec<String>)>, bool) {
    let today = crate::journals::DateFormat::parse("yyyy-MM-dd")
        .unwrap()
        .read(today)
        .unwrap();
    let found = index.recent_journals(today, skip, take);
    let journals = found
        .journals
        .into_iter()
        .map(|journal| {
            let paths = journal
                .references
                .iter()
                .map(|reference| reference.path.display().to_string())
                .collect();
            (journal.title, journal.document.is_some(), paths)
        })
        .collect();
    (journals, found.more)
}

#[test]
fn the_journals_view_starts_with_today_and_goes_back_newest_first() {
    let garden = Garden::new(&[
        ("journals/2026_12_26.md", "- Boxing day\n"),
        ("journals/2026_12_29.md", "- Tomorrow\n"),
        ("journals/2026_12_20.md", "- A week ago\n"),
        (
            "pages/Plan.md",
            "- Review [[Dec 24th, 2026]] and [[Dec 26th, 2026]]\n",
        ),
    ]);
    let index = garden.load();
    let s = |title: &str, file: bool, refs: &[&str]| {
        (
            title.to_owned(),
            file,
            refs.iter().map(|r| (*r).to_owned()).collect::<Vec<_>>(),
        )
    };
    // Today has no file, Dec 24th only a link, and Dec 29th is after today.
    assert_eq!(
        recent(&index, "2026-12-28", 0, 3),
        (
            vec![
                s("Dec 28th, 2026", false, &[]),
                s("Dec 26th, 2026", true, &["pages/Plan.md"]),
                s("Dec 24th, 2026", false, &["pages/Plan.md"]),
            ],
            true
        )
    );
    assert_eq!(
        recent(&index, "2026-12-28", 3, 7),
        (vec![s("Dec 20th, 2026", true, &[])], false)
    );
}

/// Each referencing block of the first journal the view shows: its path, breadcrumb, whether
/// older ancestors are left out, and its lines as `depth bullet text`.
fn reference_blocks(
    index: &GardenIndex,
    today: &str,
) -> Vec<(String, Vec<String>, bool, Vec<String>)> {
    let today = crate::journals::DateFormat::parse("yyyy-MM-dd")
        .unwrap()
        .read(today)
        .unwrap();
    let found = index.recent_journals(today, 0, 1);
    found.journals[0]
        .blocks
        .iter()
        .map(|block| {
            (
                block.path.display().to_string(),
                block
                    .breadcrumb
                    .iter()
                    .map(|(_, text)| text.clone())
                    .collect(),
                block.more_ancestors,
                block
                    .lines
                    .iter()
                    .map(|line| {
                        format!(
                            "{}{}{}",
                            "  ".repeat(line.depth),
                            if line.bullet { "- " } else { "" },
                            line.text
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn a_journals_linked_references_show_each_whole_block_under_its_breadcrumb() {
    let garden = Garden::new(&[
        (
            "pages/Plan.md",
            "- Trip\n\t- Flights\n\t\t- Book seats [[Dec 28th, 2026]]\n\t\t  id:: 6576a1b2-0000-4000-8000-000000000001\n\t\t\t- Aisle\n- Review [[Dec 28th, 2026]] twice [[Dec 28th, 2026]]\n\tcollapsed:: true\n\t- Hidden child\n",
        ),
        (
            "pages/Meeting.md",
            "date:: [[Dec 28th, 2026]]\ntitle:: Meeting\n\n- Notes\n",
        ),
        (
            "journals/2026_12_20.md",
            "- Plan for [[Dec 28th, 2026]]\n\t- Pack\n\t\t- Socks\n",
        ),
        ("pages/Note.md", "Met on [[Dec 28th, 2026]]\n\n- notes\n"),
        (
            "journals/2026_12_27.md",
            "- Deep\n\t- A\n\t\t- B\n\t\t\t- C\n\t\t\t\t- D [[Dec 28th, 2026]]\n",
        ),
    ]);
    let s = |path: &str, crumbs: &[&str], more: bool, lines: &[&str]| {
        (
            path.to_owned(),
            crumbs.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>(),
            more,
            lines.iter().map(|l| (*l).to_owned()).collect::<Vec<_>>(),
        )
    };
    // Journals come first, newest first; within a page the top-level blocks come first; a
    // block that names the day twice shows once; a collapsed block hides its children; the
    // `id::` and `collapsed::` lines are hidden, as Logseq hides them; a block at the second
    // level or deeper that has children starts collapsed, as `:ref/default-open-blocks-level`
    // sets by default; text before the first bullet shows as the page's first block.
    assert_eq!(
        reference_blocks(&garden.load(), "2026-12-28"),
        vec![
            s(
                "journals/2026_12_27.md",
                &["A", "B", "C"],
                true,
                &["- D [[Dec 28th, 2026]]"]
            ),
            s(
                "journals/2026_12_20.md",
                &[],
                false,
                &["- Plan for [[Dec 28th, 2026]]", "  - Pack"]
            ),
            s(
                "pages/Meeting.md",
                &[],
                false,
                &["- date:: [[Dec 28th, 2026]]"]
            ),
            s(
                "pages/Note.md",
                &[],
                false,
                &["- Met on [[Dec 28th, 2026]]"]
            ),
            s(
                "pages/Plan.md",
                &[],
                false,
                &["- Review [[Dec 28th, 2026]] twice [[Dec 28th, 2026]]"]
            ),
            s(
                "pages/Plan.md",
                &["Trip", "Flights"],
                false,
                &["- Book seats [[Dec 28th, 2026]]"]
            ),
        ]
    );
}

#[test]
fn a_journal_lists_no_reference_to_itself() {
    let garden = Garden::new(&[(
        "journals/2026_12_28.md",
        "- See [[Dec 28th, 2026]]\n- SCHEDULED: <2026-12-28 Mon>\n",
    )]);
    assert_eq!(
        recent(&garden.load(), "2026-12-28", 0, 3),
        (vec![("Dec 28th, 2026".to_owned(), true, vec![])], false)
    );
}

#[test]
fn a_query_or_namespace_in_code_is_no_query() {
    // Logseq shows a macro in inline code and a block in a code fence as code, so the
    // cursor finds no query and no namespace there; the same text outside code still runs.
    let notes = "- `{{query [[Pear]]}}` and `{{namespace Fruit}}`\n- ```\n  #+BEGIN_QUERY\n  {:query [[Pear]]}\n  #+END_QUERY\n  ```\n- {{query [[Pear]]}} {{namespace Fruit}}\n- #+BEGIN_QUERY\n  {:query [[Pear]]}\n  #+END_QUERY\n";
    let garden = Garden::new(&[
        ("pages/notes.md", notes),
        ("pages/Fruit___Pear.md", "- [[Pear]] is a fruit\n"),
    ]);
    let index = garden.load();
    let mut queries = QueryIndex::default();
    let path = Path::new("pages/notes.md");
    let today = JournalDate::new(2026, 1, 2).unwrap();
    let at = |text: &str, nth: usize| notes.match_indices(text).nth(nth).unwrap().0 + 3;
    let mut matches = |offset: usize| {
        index
            .query_matches(&mut queries, path, offset, today)
            .is_some()
    };
    assert!(!matches(at("{{query", 0)));
    assert!(!matches(at("#+BEGIN_QUERY", 0)));
    assert!(matches(at("{{query", 1)));
    assert!(matches(at("#+BEGIN_QUERY", 1)));
    assert!(index.namespace_at(path, at("{{namespace", 0)).is_none());
    assert!(index.namespace_at(path, at("{{namespace", 1)).is_some());
}

/// Each page of `path`'s page graph as `(name, exists, to, from, tag, journal)`.
fn page_graph_rows(
    index: &GardenIndex,
    queries: &mut QueryIndex,
    path: &str,
    journals: bool,
) -> Vec<(String, bool, bool, bool, bool, bool)> {
    index
        .page_graph(queries, Path::new(path), journals)
        .unwrap()
        .pages
        .into_iter()
        .map(|p| (p.name, p.exists, p.to, p.from, p.tag, p.journal))
        .collect()
}

#[test]
fn a_page_graph_lists_pages_in_each_direction() {
    let garden = Garden::new(&[
        (
            "pages/Apple.md",
            "tags:: Plant\n\n- [[Fruit]] is sweet, grown in [[Orchard]]\n- [[Basket/Small]]\n",
        ),
        ("pages/Fruit.md", "- a food\n"),
        ("pages/Pie.md", "- made of [[apple]]\n"),
        ("journals/2026_12_01.md", "- ate an [[Apple]]\n"),
    ]);
    let index = garden.load();
    let mut queries = QueryIndex::default();
    let rows = page_graph_rows(&index, &mut queries, "pages/Apple.md", false);
    let row = |name: &str| rows.iter().find(|r| r.0 == name).cloned();
    assert_eq!(
        row("Fruit"),
        Some(("Fruit".into(), true, true, false, false, false))
    );
    assert_eq!(
        row("Pie"),
        Some(("Pie".into(), true, false, true, false, false))
    );
    assert_eq!(
        row("Orchard"),
        Some(("Orchard".into(), false, true, false, false, false))
    );
    assert!(row("Plant").is_some_and(|r| r.4 && !r.1));
    assert!(row("Basket/Small").is_some_and(|r| r.2));
    assert!(row("Basket").is_some_and(|r| r.2 && !r.1));
    assert!(row("Dec 1st, 2026").is_none());
    assert!(!rows.iter().any(|r| r.0 == "Apple"));
    let with_journals = page_graph_rows(&index, &mut queries, "pages/Apple.md", true);
    assert!(
        with_journals
            .iter()
            .any(|r| r.0 == "Dec 1st, 2026" && r.1 && r.3 && r.5)
    );
    let place = index
        .page_graph(&mut queries, Path::new("pages/Apple.md"), false)
        .unwrap();
    assert_eq!(place.name, "Apple");
    let orchard = place.pages.iter().find(|p| p.name == "Orchard").unwrap();
    assert_eq!(orchard.path, Path::new("pages/Orchard.md"));
}

#[test]
fn a_page_graph_follows_a_changed_document() {
    let garden = Garden::new(&[
        ("pages/Apple.md", "- [[Fruit]]\n"),
        ("pages/Fruit.md", "- a food\n"),
    ]);
    let mut index = garden.load();
    let mut queries = QueryIndex::default();
    assert_eq!(
        page_graph_rows(&index, &mut queries, "pages/Apple.md", false).len(),
        1
    );
    index.set_buffer(
        Path::new("pages/Apple.md"),
        "- [[Fruit]] and [[Pear]]\n".to_owned(),
    );
    queries.changed(Path::new("pages/Apple.md"));
    assert_eq!(
        page_graph_rows(&index, &mut queries, "pages/Apple.md", false).len(),
        2
    );
}

#[test]
fn a_page_graph_covers_aliases_properties_journals_and_built_in_pages() {
    let garden = Garden::new(&[
        (
            "pages/Apple.md",
            "colour:: [[Red]]\n\n- TODO pick on [[Dec 9th, 2026]] with [[Malus]]\n",
        ),
        ("pages/Tree.md", "alias:: Malus\n\n- grows apples\n"),
        ("journals/2026_12_01.md", "- before [[Dec 2nd, 2026]]\n"),
        ("journals/2026_12_02.md", "- a day\n"),
    ]);
    let index = garden.load();
    let mut queries = QueryIndex::default();
    let rows = page_graph_rows(&index, &mut queries, "pages/Apple.md", false);
    let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    // The alias lists the page it names; a property key and its value become pages; a
    // journal without a file is listed by its title; TODO is a built-in page.
    for name in ["Tree", "Red", "colour", "Dec 9th, 2026", "TODO"] {
        assert!(names.contains(&name), "{name} missing from {names:?}");
    }
    assert!(!names.contains(&"Malus"));
    assert!(rows.iter().any(|r| r.0 == "Dec 9th, 2026" && !r.1 && r.5));
    // A journal's page graph leaves out the journals that name it until journals are asked for.
    let day = page_graph_rows(&index, &mut queries, "journals/2026_12_02.md", false);
    assert!(day.is_empty(), "{day:?}");
    let day = page_graph_rows(&index, &mut queries, "journals/2026_12_02.md", true);
    assert!(day.iter().any(|r| r.0 == "Dec 1st, 2026" && r.3));
}

fn searched_blocks(index: &GardenIndex, typed: &str, current: Option<&str>) -> Vec<FoundBlock> {
    index.search_blocks(typed, BLOCK_SEARCH_LIMIT, current.map(Path::new))
}

#[test]
fn block_search_shows_each_block_under_its_page_and_parents() {
    let garden = Garden::new(&[
        (
            "pages/Garden___Roof.md",
            "- Plans\n\t- Meeting notes\n\t  We chose the blue roof.\n\t  id:: 66f1a2b0-0000-4000-8000-0000000000aa\n\t\t- A child\n",
        ),
        ("journals/2026_12_01.md", "- The blue sky\n"),
    ]);
    let index = garden.load();
    let found = searched_blocks(&index, "chose blue", None);
    assert_eq!(found.len(), 1);
    let block = &found[0];
    assert_eq!(slashes(&block.path), "pages/Garden___Roof.md");
    assert_eq!(block.page, "Garden/Roof");
    assert_eq!(block.parents, ["Plans"]);
    // The words on the block's second line match, and the hidden `id::` stays out.
    assert_eq!(block.text, "Meeting notes\nWe chose the blue roof.");
    assert!(!block.current_page);
    // A word on the child is the child's.
    assert_eq!(
        searched_blocks(&index, "child", None)[0].parents,
        ["Plans", "Meeting notes"]
    );
    assert!(searched_blocks(&index, "", None).is_empty());
    assert!(searched_blocks(&index, "[[ #", None).is_empty());
    assert!(searched_blocks(&index, "66f1a2b0", None).is_empty());
}

#[test]
fn block_search_puts_the_current_page_first_and_keeps_the_limit() {
    let garden = Garden::new(&[
        ("pages/A.md", "- blue blue blue\n"),
        ("pages/B.md", "- something blue\n"),
    ]);
    let index = garden.load();
    let pages = |current: Option<&str>| -> Vec<(String, bool)> {
        searched_blocks(&index, "blue", current)
            .into_iter()
            .map(|block| (block.page, block.current_page))
            .collect()
    };
    let best = pages(None);
    assert_eq!(best.len(), 2);
    let last = best[1].0.clone();
    let current = format!("pages/{last}.md");
    assert_eq!(pages(Some(&current))[0], (last, true));
    assert_eq!(index.search_blocks("blue", 1, None).len(), 1);
}

#[test]
fn a_query_block_counts_its_page_and_lists_its_children() {
    // Logseq's guide to advanced queries, examples 19 and 18.
    let notes = "- #+BEGIN_QUERY
  {:title \"Count\" :inputs [:current-page]
   :query [:find (count ?b) :in $ ?current-page :where [?p :block/name ?current-page] [?b :block/page ?p]]}
  #+END_QUERY
- Parent
  - #+BEGIN_QUERY
    {:title \"Children\" :inputs [:current-block]
     :query [:find (pull ?b [*]) :in $ ?current-block :where [?b :block/parent ?current-block]]}
    #+END_QUERY
    - Child one
    - Child two
      - Grandchild
  - Sibling
- #+BEGIN_QUERY
  {:title \"Siblings\" :inputs [:parent-block]
   :query [:find (pull ?b [*]) :in $ ?parent :where [?b :block/parent ?parent]]}
  #+END_QUERY
- #+BEGIN_QUERY
  {:title \"Text\" :query [:find (pull ?b [*]) :where [?b :block/content ?c] [(clojure.string/starts-with? ?c \"Child\")]]
   :result-transform (fn [result] (map :block/content result))}
  #+END_QUERY
";
    let garden = Garden::new(&[("pages/notes.md", notes)]);
    let index = garden.load();
    let mut queries = QueryIndex::default();
    let path = Path::new("pages/notes.md");
    let today = JournalDate::new(2026, 12, 29).unwrap();
    let at = |nth: usize| notes.match_indices("#+BEGIN_QUERY").nth(nth).unwrap().0 + 3;
    let mut matches = |offset: usize| {
        index
            .query_matches(&mut queries, path, offset, today)
            .unwrap()
            .unwrap()
    };
    // The page holds nine blocks, the query's own block among them.
    assert_eq!(matches(at(0)), QueryMatches::Values(vec!["9".to_owned()]));
    let QueryMatches::Blocks(children) = matches(at(1)) else {
        panic!("the children are blocks");
    };
    let lines: Vec<&str> = children
        .iter()
        .map(|found| notes[found.range.start..found.range.end].trim())
        .collect();
    assert_eq!(lines, ["- Child one", "- Child two"]);
    // The third query's block is at the top of the page, so its parent is the page, and
    // the query lists the page's top-level blocks but its own.
    let QueryMatches::Blocks(siblings) = matches(at(2)) else {
        panic!("the siblings are blocks");
    };
    assert_eq!(siblings.len(), 3);
    assert_eq!(
        matches(at(3)),
        QueryMatches::Values(vec!["Child one".to_owned(), "Child two".to_owned()])
    );

    let document = index.document(path).unwrap();
    let views = index.query_views(&mut queries, document, today, 0);
    let text = |view: &super::query_views::QueryView| -> Vec<String> {
        view.lines
            .iter()
            .map(|line| format!("{}{}", line.prefix, line.text))
            .collect()
    };
    assert_eq!(text(&views[0]), ["┃ Count · 1 result", "┃ • 9"]);
    assert_eq!(
        text(&views[3]),
        ["┃ Text · 2 results", "┃ • Child one", "┃ • Child two"]
    );
}

#[test]
fn a_nested_query_block_lists_its_siblings_and_a_count_over_nothing_shows_no_result() {
    let notes = "- Parent
  - #+BEGIN_QUERY
    {:title \"Siblings\" :inputs [:parent-block]
     :query [:find (pull ?b [*]) :in $ ?parent :where [?b :block/parent ?parent]]}
    #+END_QUERY
  - Sibling
- #+BEGIN_QUERY
  {:title \"None\" :query [:find (count ?b) :where [?b :block/marker \"WAITING\"]]}
  #+END_QUERY
";
    let garden = Garden::new(&[("pages/notes.md", notes)]);
    let index = garden.load();
    let mut queries = QueryIndex::default();
    let path = Path::new("pages/notes.md");
    let today = JournalDate::new(2026, 12, 29).unwrap();
    let at = |nth: usize| notes.match_indices("#+BEGIN_QUERY").nth(nth).unwrap().0 + 3;
    let QueryMatches::Blocks(siblings) = index
        .query_matches(&mut queries, path, at(0), today)
        .unwrap()
        .unwrap()
    else {
        panic!("the siblings are blocks");
    };
    let lines: Vec<&str> = siblings
        .iter()
        .map(|found| notes[found.range.start..found.range.end].trim())
        .collect();
    assert_eq!(lines, ["- Sibling"]);

    let document = index.document(path).unwrap();
    let views = index.query_views(&mut queries, document, today, 0);
    let text: Vec<String> = views[1]
        .lines
        .iter()
        .map(|line| format!("{}{}", line.prefix, line.text))
        .collect();
    assert!(
        text.iter().any(|line| line.contains("No matched result")),
        "{text:?}"
    );
}

#[test]
fn a_default_query_finds_values_and_has_no_block() {
    let garden = Garden::new(&[
        (
            CONFIG_PATH,
            r#"{:default-queries {:journals [
  {:title "Open tasks" :query [:find (count ?b) :where [?b :block/marker "TODO"]]}
  {:title "None" :query [:find (count ?b) :where [?b :block/marker "WAITING"]]}
  {:title "Children" :inputs [:current-block] :query [:find (pull ?b [*]) :in $ ?c :where [?b :block/parent ?c]]}
]}}"#,
        ),
        (
            "pages/Work.md",
            "- TODO Write\n  - TODO Read\n- DONE Paid\n",
        ),
    ]);
    let found = journal_queries(&garden.load(), "2026-12-28");
    assert_eq!(
        found,
        [
            ("Open tasks".to_owned(), Ok(vec!["2".to_owned()])),
            ("None".to_owned(), Ok(vec![])),
            ("Children".to_owned(), Ok(vec![])),
        ]
    );
}

const HIGHLIGHT_ID: &str = "6a3f6744-5403-429d-ad4a-4391e01224ea";

fn highlight_page(file_path: Option<&str>) -> String {
    let properties = file_path
        .map(|path| format!("file:: [paper.pdf]({path})\nfile-path:: {path}\n\n"))
        .unwrap_or_default();
    format!(
        "{properties}- The key sentence\n  ls-type:: annotation\n  hl-page:: 3\n  hl-color:: yellow\n  id:: {HIGHLIGHT_ID}\n- A note\n  hl-page:: 4\n"
    )
}

fn pdf_links(garden: &Garden, path: &str) -> Vec<(String, PdfLocation, u32)> {
    let index = garden.load();
    let document = index.document(Path::new(path)).unwrap();
    index
        .pdf_highlight_links(document)
        .into_iter()
        .map(|link| {
            (
                link.range.text(document.source()).to_owned(),
                link.pdf,
                link.page,
            )
        })
        .collect()
}

#[test]
fn a_pdf_highlight_block_links_to_its_page_and_so_does_a_reference_to_it() {
    let garden = Garden::new(&[
        (
            "pages/hls__paper_1700000000000_0.md",
            &highlight_page(Some("../assets/paper_1700000000000_0.pdf")),
        ),
        ("assets/paper_1700000000000_0.pdf", "%PDF"),
        (
            "journals/2026_01_02.md",
            &format!("- see (({HIGHLIGHT_ID}))\n- {{{{embed (({HIGHLIGHT_ID}))}}}}\n"),
        ),
    ]);
    let pdf = PdfLocation::File(garden.0.join("assets/paper_1700000000000_0.pdf"));
    assert_eq!(
        pdf_links(&garden, "pages/hls__paper_1700000000000_0.md"),
        vec![("The key sentence".to_owned(), pdf.clone(), 3)]
    );
    assert_eq!(
        pdf_links(&garden, "journals/2026_01_02.md"),
        vec![
            (format!("(({HIGHLIGHT_ID}))"), pdf.clone(), 3),
            (format!("{{{{embed (({HIGHLIGHT_ID}))}}}}"), pdf, 3),
        ]
    );
}

#[test]
fn an_hls_page_without_file_path_names_its_pdf_in_assets() {
    let garden = Garden::new(&[
        ("pages/hls__paper.md", &highlight_page(None)),
        ("assets/paper.pdf", "%PDF"),
    ]);
    assert_eq!(
        pdf_links(&garden, "pages/hls__paper.md"),
        vec![(
            "The key sentence".to_owned(),
            PdfLocation::File(garden.0.join("assets/paper.pdf")),
            3
        )]
    );
}

#[test]
fn a_highlight_of_a_missing_pdf_has_no_link() {
    let garden = Garden::new(&[
        (
            "pages/hls__gone.md",
            &highlight_page(Some("../assets/gone.pdf")),
        ),
        (
            "journals/2026_01_02.md",
            &format!("- see (({HIGHLIGHT_ID}))\n"),
        ),
    ]);
    assert!(pdf_links(&garden, "pages/hls__gone.md").is_empty());
    assert!(pdf_links(&garden, "journals/2026_01_02.md").is_empty());
}

#[test]
fn a_highlight_of_a_web_pdf_links_to_its_url() {
    let garden = Garden::new(&[(
        "pages/hls__paper.md",
        &highlight_page(Some("https://example.com/paper.pdf")),
    )]);
    assert_eq!(
        pdf_links(&garden, "pages/hls__paper.md"),
        vec![(
            "The key sentence".to_owned(),
            PdfLocation::Url("https://example.com/paper.pdf".to_owned()),
            3
        )]
    );
}

#[test]
fn a_reference_to_a_block_that_is_no_highlight_has_no_pdf_link() {
    let garden = Garden::new(&[
        (
            "pages/Notes.md",
            &format!("- plain\n  hl-page:: 3\n  id:: {HIGHLIGHT_ID}\n"),
        ),
        (
            "journals/2026_01_02.md",
            &format!("- see (({HIGHLIGHT_ID}))\n"),
        ),
    ]);
    assert!(pdf_links(&garden, "pages/Notes.md").is_empty());
    assert!(pdf_links(&garden, "journals/2026_01_02.md").is_empty());
}

#[test]
fn a_highlight_of_a_pdf_outside_the_garden_links_to_that_file() {
    let outside = std::env::temp_dir().join(format!("lsg-outside-{}", std::process::id()));
    fs::create_dir_all(&outside).unwrap();
    let pdf = outside.join("My Paper.pdf");
    fs::write(&pdf, "%PDF").unwrap();
    let encoded = pdf.to_string_lossy().replace(' ', "%20");
    for file_path in [
        pdf.to_string_lossy().into_owned(),
        format!("file://{encoded}"),
    ] {
        let garden = Garden::new(&[("pages/hls__My_Paper.md", &highlight_page(Some(&file_path)))]);
        assert_eq!(
            pdf_links(&garden, "pages/hls__My_Paper.md"),
            vec![(
                "The key sentence".to_owned(),
                PdfLocation::File(pdf.clone()),
                3
            )],
            "file-path:: {file_path}"
        );
    }
    fs::remove_dir_all(outside).unwrap();
}

/// Logseq's guide to advanced queries sorts slipping and stalled tasks by
/// `:block/created-at`, and a block's times compare with the inputs in milliseconds.
#[test]
fn a_query_reads_block_times_and_millisecond_inputs() {
    let notes = "- TODO New
  created-at:: 1798243200000
- TODO Old
  created-at:: 1795910400000
- TODO Plain
- #+BEGIN_QUERY
  {:title \"Week\" :inputs [:-7d-ms :right-now-ms]
   :query [:find (pull ?b [*]) :in $ ?start ?now :where [?b :block/created-at ?t] [(>= ?t ?start)] [(<= ?t ?now)]]}
  #+END_QUERY
- #+BEGIN_QUERY
  {:title \"Oldest first\" :query [:find (pull ?b [*]) :where [?b :block/marker \"TODO\"]]
   :result-transform (fn [result] (sort-by (fn [h] (get h :block/created-at)) result))}
  #+END_QUERY
";
    let garden = Garden::new(&[("pages/notes.md", notes)]);
    let index = garden.load();
    let mut queries = QueryIndex::with_clock(std::sync::Arc::new(crate::query_clock::FixedClock {
        now: 1798545600000,
        utc_offset: 0,
    }));
    let path = Path::new("pages/notes.md");
    let today = JournalDate::new(2026, 12, 29).unwrap();
    let at = |nth: usize| notes.match_indices("#+BEGIN_QUERY").nth(nth).unwrap().0 + 3;
    let mut lines = |offset: usize| {
        let Some(Ok(QueryMatches::Blocks(found))) =
            index.query_matches(&mut queries, path, offset, today)
        else {
            panic!("the query finds blocks");
        };
        found
            .iter()
            .map(|found| notes[found.range.start..found.range.end].trim().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(lines(at(0)), ["- TODO New"]);
    // Logseq's `sort-by` puts a block with no time, whose key is nil, first.
    assert_eq!(lines(at(1)), ["- TODO Plain", "- TODO Old", "- TODO New"]);
}

/// Each block of a page's linked references as `page › breadcrumb`, its first line and its
/// lines, and the count of blocks that name the page.
fn linked(index: &GardenIndex, page: &str) -> (usize, Vec<(String, usize, Vec<String>)>) {
    let found = index.linked_references(Path::new(page)).unwrap();
    let blocks = found
        .blocks
        .into_iter()
        .map(|block| {
            let mut title = vec![block.page];
            title.extend(block.breadcrumb);
            (title.join(" › "), block.start, block.lines)
        })
        .collect();
    (found.count, blocks)
}

#[test]
fn linked_references_give_each_block_with_all_its_children_as_its_page_holds_them() {
    let garden = Garden::new(&[
        (
            "pages/Apple.md",
            "alias:: Malus\n\n- [[Apple]] on its own page\n",
        ),
        (
            "pages/Orchard.md",
            "- Trees\n\t- Plant [[Apple]]\n\t\t- in spring\n\t\t\tcollapsed:: true\n\t\t\t- water it\n- A [[Malus]] note\n\t- and [[Apple]] inside it\n- Unrelated\n",
        ),
        ("journals/2026_12_20.md", "- Ate an #Apple\n"),
        ("journals/2026_12_28.md", "- Picked [[apple]]s\n"),
        ("pages/Recipes.md", "tags:: Apple\n\n- Pie\n"),
    ]);
    let index = garden.load();
    let s = |title: &str, start: usize, lines: &[&str]| {
        (
            title.to_owned(),
            start,
            lines
                .iter()
                .map(|line| (*line).to_owned())
                .collect::<Vec<_>>(),
        )
    };
    // Journals newest first, then the other pages; the page's own block is left out, the
    // alias counts, and the block inside another block that names the page shows inside it.
    let (count, blocks) = linked(&index, "pages/Apple.md");
    assert_eq!(count, 6);
    assert_eq!(
        blocks,
        vec![
            s("Dec 28th, 2026", 0, &["- Picked [[apple]]s"]),
            s("Dec 20th, 2026", 0, &["- Ate an #Apple"]),
            s(
                "Orchard",
                5,
                &["- A [[Malus]] note", "\t- and [[Apple]] inside it"]
            ),
            s(
                "Orchard › Trees",
                1,
                &[
                    "\t- Plant [[Apple]]",
                    "\t\t- in spring",
                    "\t\t\tcollapsed:: true",
                    "\t\t\t- water it",
                ]
            ),
            s("Recipes", 0, &["tags:: Apple"]),
        ]
    );
    assert!(
        index
            .linked_references(Path::new("pages/Missing.md"))
            .is_none()
    );
}

#[test]
fn a_journal_with_no_file_has_the_linked_references_of_its_date() {
    let garden = Garden::new(&[("pages/Plan.md", "- Due [[Dec 24th, 2026]]\n")]);
    let index = garden.load();
    assert_eq!(
        linked(&index, "journals/2026_12_24.md"),
        (
            1,
            vec![(
                "Plan".to_owned(),
                0,
                vec!["- Due [[Dec 24th, 2026]]".to_owned()]
            )]
        )
    );
}

#[test]
fn knows_a_namespace_parent_of_a_file_s_title() {
    let garden = Garden::new(&[
        ("pages/Project___Beta.md", "- body\n"),
        ("pages/notes.md", "- see [[Someday]]\n"),
    ]);
    let index = garden.load();
    assert!(index.knows_page("project"));
    assert!(index.knows_page("PROJECT"));
    assert!(!index.knows_page("beta"));
    assert_eq!(index.kept_page_name("project").as_deref(), Some("Project"));
    assert_eq!(index.kept_page_name("someday").as_deref(), Some("Someday"));
    assert_eq!(index.kept_page_name("nothing"), None);
}
