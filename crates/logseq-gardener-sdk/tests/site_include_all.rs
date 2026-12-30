//! A selection that includes every page publishes the whole garden, less exclusions and
//! withheld pages.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use logseq_gardener_sdk::page_titles::FilenameFormat;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::{SiteOptions, publish_site_with_options};
use serde_json::Value;

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-include-all-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let fixture = Self(root);
        fixture.write("pages/Notes.md", "- NOTES_SENTINEL\n");
        fixture.write("pages/Projects___Alpha.md", "- ALPHA_SENTINEL\n");
        fixture.write(
            "pages/Solvespace.md",
            "alias:: [[SolveSpace]]\n\n- SOLVESPACE_SENTINEL\n",
        );
        fixture.write("pages/Secret.md", "public:: false\n\n- PRIVATE_SENTINEL\n");
        fixture.write("journals/2026_11_08.md", "- JOURNAL_SENTINEL\n");
        fixture
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join("garden").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Publish with every page selected, less `excluded`; return the published titles.
    fn publish(&self, name: &str, excluded: &[&str]) -> (BTreeSet<String>, PathBuf) {
        let output = self.0.join(name);
        let report = publish_site_with_options(
            self.0.join("garden"),
            &output,
            FilenameFormat::TripleLowbar,
            &NamespaceSelection::new(&[], excluded)
                .unwrap()
                .including_all(),
            &SiteOptions {
                journals: true,
                ..SiteOptions::default()
            },
        )
        .unwrap();
        assert_eq!(report.withheld_pages, 1, "Secret is withheld");
        (titles(&output), output)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Titles of the pages and journals in `lsg-site.json`.
fn titles(output: &Path) -> BTreeSet<String> {
    let site: Value =
        serde_json::from_slice(&fs::read(output.join("lsg-site.json")).unwrap()).unwrap();
    site["pages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|page| matches!(page["kind"].as_str(), Some("page" | "journal")))
        .map(|page| page["title"].as_str().unwrap().to_owned())
        .collect()
}

/// Whether any file under `root` contains `needle`.
fn contains(root: &Path, needle: &str) -> bool {
    fs::read_dir(root).unwrap().any(|entry| {
        let path = entry.unwrap().path();
        if path.is_dir() {
            contains(&path, needle)
        } else {
            String::from_utf8_lossy(&fs::read(&path).unwrap()).contains(needle)
        }
    })
}

#[test]
fn including_all_publishes_alias_titled_pages_and_journals_but_not_withheld_pages() {
    let fixture = Fixture::new();
    let (titles, output) = fixture.publish("all", &[]);
    for title in ["Notes", "Projects/Alpha", "SolveSpace", "Nov 8th, 2026"] {
        assert!(titles.contains(title), "{title} in {titles:?}");
    }
    assert!(!titles.contains("Secret"), "{titles:?}");
    assert!(!contains(&output, "PRIVATE_SENTINEL"));
}

#[test]
fn exclusion_still_wins_when_including_all() {
    let fixture = Fixture::new();
    let (titles, output) = fixture.publish("excluded", &["Projects"]);
    assert!(!titles.contains("Projects/Alpha"), "{titles:?}");
    assert!(!contains(&output, "ALPHA_SENTINEL"));
    for title in ["Notes", "SolveSpace", "Nov 8th, 2026"] {
        assert!(titles.contains(title), "{title} in {titles:?}");
    }
}

/// Publish every page of the fixture's garden into `name`.
fn publish_all(
    fixture: &Fixture,
    name: &str,
) -> Result<logseq_gardener_sdk::site::SiteReport, logseq_gardener_sdk::site::SiteError> {
    publish_site_with_options(
        fixture.0.join("garden"),
        fixture.0.join(name),
        FilenameFormat::TripleLowbar,
        &NamespaceSelection::new(&[], &[]).unwrap().including_all(),
        &SiteOptions::default(),
    )
}

// Logseq 0.10.15 skips each later file whose page title it has already read, and reads
// files outside journals/ by path (`parse-files-and-create-default-files-inner!` in
// src/main/frontend/handler/repo.cljs).
#[test]
fn files_outside_the_page_folders_with_one_title_publish_the_file_logseq_reads_first() {
    let fixture = Fixture::new();
    fixture.write("tools/b/README.md", "- SECOND_README\n");
    fixture.write("tools/a/README.md", "- FIRST_README\n");
    let report = publish_all(&fixture, "readme").unwrap();
    let output = fixture.0.join("readme");
    assert!(titles(&output).contains("README"));
    assert!(contains(&output, "FIRST_README"));
    assert!(!contains(&output, "SECOND_README"));
    let skipped = report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.source == Path::new("tools/b/README.md"))
        .expect("the skipped file is reported");
    assert!(
        skipped.message.contains("tools/a/README.md"),
        "{}",
        skipped.message
    );
}

#[test]
fn pages_that_share_a_title_fail_with_an_error_that_names_every_file() {
    let fixture = Fixture::new();
    fixture.write("pages/One.md", "title:: Shared\n- ONE\n");
    fixture.write("pages/Two.md", "title:: shared\n- TWO\n");
    fixture.write("pages/Three.md", "title:: SHARED\n- THREE\n");
    let error = publish_all(&fixture, "shared").unwrap_err().to_string();
    for file in ["pages/One.md", "pages/Two.md", "pages/Three.md"] {
        assert!(error.contains(file), "{file} in {error}");
    }
    assert!(!fixture.0.join("shared").exists());
}
