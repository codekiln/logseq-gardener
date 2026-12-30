//! A selection that includes a tag publishes the pages that carry it, in any letter case or
//! through an alias of the tag's page.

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
            "lsg-include-tag-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let fixture = Self(root);
        fixture.write(
            "pages/lsg___Example.md",
            "alias:: Sample\n\n- The tag page\n",
        );
        fixture.write(
            "pages/Foods___Fruits.md",
            "tags:: [[lsg/Example]]\n\n- Fruits\n",
        );
        fixture.write("pages/Foods___Fruits___Cherry.md", "- Untagged child\n");
        fixture.write(
            "pages/Foods___Fruits___Apple.md",
            "tags:: [[LSG/example]]\nalias:: Pomme\n\n- Apple\n",
        );
        fixture.write(
            "pages/Recipes___Pie.md",
            "tags:: Sample, Dessert\n\n- Pie\n",
        );
        fixture.write("pages/Recipes___Tart.md", "tags:: lsg/EXAMPLE\n\n- Tart\n");
        fixture.write("pages/Notes.md", "- Notes\n");
        fixture.write("pages/Notes___Child.md", "- Notes child\n");
        fixture.write("pages/Later.md", "- first\n- tags:: [[lsg/Example]]\n");
        fixture.write(
            "pages/Secret.md",
            "tags:: [[lsg/Example]]\npublic:: false\n\n- PRIVATE_SENTINEL\n",
        );
        fixture.write("pages/Orphan.md", "tags:: [[No File Tag]]\n\n- Orphan\n");
        fixture.write(
            "journals/2026_11_08.md",
            "tags:: [[lsg/Example]]\n\n- Journal\n",
        );
        fixture
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join("garden").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Publish the pages `included` and `tags` select, less `excluded`; return the published
    /// titles, the withheld page count and the output.
    fn publish(
        &self,
        included: &[&str],
        tags: &[&str],
        excluded: &[&str],
        journals: bool,
    ) -> (BTreeSet<String>, usize, PathBuf) {
        let output = self
            .0
            .join(format!("site-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        let report = publish_site_with_options(
            self.0.join("garden"),
            &output,
            FilenameFormat::TripleLowbar,
            &NamespaceSelection::new(included, excluded)
                .unwrap()
                .including_tags(tags)
                .unwrap(),
            &SiteOptions {
                journals,
                ..SiteOptions::default()
            },
        )
        .unwrap();
        (titles(&output, "page"), report.withheld_pages, output)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Titles of the `lsg-site.json` entries of one kind.
fn titles(output: &Path, kind: &str) -> BTreeSet<String> {
    let site: Value =
        serde_json::from_slice(&fs::read(output.join("lsg-site.json")).unwrap()).unwrap();
    site["pages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|page| page["kind"].as_str() == Some(kind))
        .map(|page| page["title"].as_str().unwrap().to_owned())
        .collect()
}

fn set(titles: &[&str]) -> BTreeSet<String> {
    titles.iter().map(|title| (*title).to_owned()).collect()
}

/// Whether any file under `root` contains `needle`.
fn contains(root: &Path, needle: &str) -> bool {
    fs::read_dir(root).unwrap().any(|entry| {
        let path = entry.unwrap().path();
        if path.is_dir() {
            contains(&path, needle)
        } else {
            fs::read_to_string(&path).is_ok_and(|text| text.contains(needle))
        }
    })
}

const TAGGED: [&str; 4] = [
    "Foods/Fruits",
    "Foods/Fruits/Apple",
    "Recipes/Pie",
    "Recipes/Tart",
];

#[test]
fn a_tag_selects_its_pages_in_any_case_and_through_aliases() {
    let fixture = Fixture::new();
    let (published, withheld, output) = fixture.publish(&[], &["lsg/Example"], &[], false);
    // Not the untagged child, the tag page, the page tagged on a later block, or Notes.
    assert_eq!(published, set(&TAGGED));
    assert_eq!(withheld, 1, "Secret is selected and withheld");
    assert!(!contains(&output, "PRIVATE_SENTINEL"));
    // The namespace page above the tagged pages is still written.
    assert!(titles(&output, "namespace").contains("Foods"));
}

#[test]
fn an_alias_or_another_case_selects_the_same_pages() {
    let fixture = Fixture::new();
    for tag in ["Sample", "LSG/EXAMPLE", "sample"] {
        let (titles, _, _) = fixture.publish(&[], &[tag], &[], false);
        assert_eq!(titles, set(&TAGGED), "{tag}");
    }
}

#[test]
fn an_alias_that_titles_another_page_names_that_page() {
    let fixture = Fixture::new();
    // `Sample` is now a page of its own, so `tags:: Sample` on Pie names it, not lsg/Example.
    fixture.write("pages/Sample.md", "- Its own page\n");
    let (titles, _, _) = fixture.publish(&[], &["lsg/Example"], &[], false);
    assert_eq!(
        titles,
        set(&["Foods/Fruits", "Foods/Fruits/Apple", "Recipes/Tart"])
    );
    let (titles, _, _) = fixture.publish(&[], &["Sample"], &[], false);
    assert_eq!(titles, set(&["Recipes/Pie"]));
}

#[test]
fn a_tag_page_needs_no_file() {
    let fixture = Fixture::new();
    let (titles, withheld, _) = fixture.publish(&[], &["no file tag"], &[], false);
    assert_eq!(titles, set(&["Orphan"]));
    assert_eq!(withheld, 0);
}

#[test]
fn tags_add_to_namespaces_and_exclusion_wins() {
    let fixture = Fixture::new();
    let (titles, _, _) = fixture.publish(&["Notes"], &["lsg/Example"], &["Recipes"], false);
    assert_eq!(
        titles,
        set(&["Foods/Fruits", "Foods/Fruits/Apple", "Notes", "Notes/Child"])
    );
}

#[test]
fn journals_stay_governed_by_the_journals_option() {
    let fixture = Fixture::new();
    let (_, _, without) = fixture.publish(&[], &["lsg/Example"], &[], false);
    assert!(titles(&without, "journal").is_empty());
    let (_, _, with) = fixture.publish(&[], &["Dessert"], &[], true);
    assert_eq!(titles(&with, "journal").len(), 1);
}

#[test]
fn an_invalid_tag_names_its_position() {
    let error = NamespaceSelection::new(&[], &[])
        .unwrap()
        .including_tags(&["lsg/Example", "lsg//Example"])
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "invalid tag in include-tag selector at index 1"
    );
}
