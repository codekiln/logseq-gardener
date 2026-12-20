//! The first-party `page-maturity` plugin: which pages get an entry and what it holds.
use logseq_gardener_sdk::page_titles::FilenameFormat;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::{SiteOptions, publish_site_with_options};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    /// A garden whose `Notes` pages carry `maturity::` values, with `extra` in its `config.edn`
    /// map.
    fn new(extra: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-page-maturity-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let fixture = Self(root);
        fixture.write(
            "logseq/config.edn",
            &format!("{{:publishing/all-pages-public? true {extra}}}"),
        );
        for (name, text) in [
            ("pages/Notes___Seed.md", "maturity:: seedling\n\n- Seed\n"),
            ("pages/Notes___Bud.md", "maturity:: Budding\n\n- Bud\n"),
            (
                "pages/Notes___Green.md",
                "maturity:: [[evergreen]]\n\n- Green\n",
            ),
            ("pages/Notes___Plain.md", "- No stage [[Notes/Bud]]\n"),
            ("pages/Notes___Ripe.md", "maturity:: ripe\n\n- Ripe\n"),
            (
                "pages/Notes___Several.md",
                "maturity:: seedling, budding\n\n- Several\n",
            ),
            ("pages/Notes___Later.md", "- Body\n  maturity:: evergreen\n"),
            (
                "pages/Notes___Private.md",
                "public:: false\nmaturity:: budding\n\n- PRIVATE_BODY\n",
            ),
            (
                "pages/Other.md",
                "maturity:: seedling\n\n- Outside the selection\n",
            ),
            (
                "journals/2026_12_18.md",
                "maturity:: seedling\n\n- A journal with a stage\n",
            ),
        ] {
            fixture.write(name, text);
        }
        fixture
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join("garden").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn publish(&self, site: &str) -> PathBuf {
        let output = self.0.join(site);
        publish_site_with_options(
            self.0.join("garden"),
            &output,
            FilenameFormat::TripleLowbar,
            &NamespaceSelection::new(&["Notes"], &[]).unwrap(),
            &SiteOptions {
                journals: true,
                ..SiteOptions::default()
            },
        )
        .unwrap();
        output
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn manifest(site: &Path) -> Value {
    serde_json::from_slice(&fs::read(site.join("lsg-site.json")).unwrap()).unwrap()
}

fn url(site: &Path, title: &str) -> String {
    manifest(site)["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|page| page["title"] == title)
        .unwrap_or_else(|| panic!("{title} is published"))["url"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn html(site: &Path, title: &str) -> String {
    fs::read_to_string(site.join(url(site, title))).unwrap()
}

/// The page's `page-maturity` entry, or `Value::Null` without one.
fn entry(site: &Path, title: &str) -> Value {
    let html = html(site, title);
    let start = html
        .find("<script type=\"application/json\" data-lsg-page>")
        .expect("pages carry metadata");
    let json = &html[start..];
    let json = &json[json.find('>').unwrap() + 1..json.find("</script>").unwrap()];
    let metadata: Value = serde_json::from_str(json).unwrap();
    metadata["plugins"]["page-maturity"].clone()
}

fn walk(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[test]
fn page_maturity_entries_hold_the_stage_the_property_names() {
    let fixture = Fixture::new(":lsg/plugins [:page-maturity]");
    let site = fixture.publish("site");
    let embedded = Path::new(env!("CARGO_MANIFEST_DIR")).join("plugins/page-maturity");
    for file in ["page-maturity.mjs", "page-maturity.css"] {
        assert_eq!(
            fs::read(site.join("plugins/page-maturity").join(file)).unwrap(),
            fs::read(embedded.join(file)).unwrap(),
            "{file}"
        );
    }
    assert_eq!(
        manifest(&site)["plugins"],
        json!([{
            "id": "page-maturity",
            "version": logseq_gardener_sdk::VERSION,
            "module": "plugins/page-maturity/page-maturity.mjs",
            "styles": ["plugins/page-maturity/page-maturity.css"],
            "activation": "on-demand",
        }])
    );
    // Plain, capitalised and page-link forms, and a journal.
    for (title, stage) in [
        ("Notes/Seed", "seedling"),
        ("Notes/Bud", "budding"),
        ("Notes/Green", "evergreen"),
        ("Dec 18th, 2026", "seedling"),
    ] {
        assert_eq!(entry(&site, title), json!({"stage": stage}), "{title}");
    }
    // The plugin writes no entry for a page with no property, an unknown value, several values
    // or a property on a later block, so the browser imports no plugin code there.
    for title in [
        "Notes/Plain",
        "Notes/Ripe",
        "Notes/Several",
        "Notes/Later",
        "Notes",
    ] {
        assert_eq!(entry(&site, title), Value::Null, "{title}");
    }
    // A withheld page and a page outside the selection leave nothing behind.
    let pages = manifest(&site)["pages"].to_string();
    assert!(!pages.contains("Notes/Private"), "{pages}");
    assert!(!pages.contains("\"Other\""), "{pages}");
    for path in walk(&site) {
        let text = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
        assert!(!text.contains("PRIVATE_BODY"), "{}", path.display());
        assert!(!text.contains("Notes/Private"), "{}", path.display());
    }
}

#[test]
fn page_maturity_gives_no_entry_when_the_garden_hides_the_property() {
    let fixture =
        Fixture::new(":lsg/plugins [:page-maturity] :block-hidden-properties #{:maturity}");
    // The plain value, as the spec's scenario writes it. A hidden property's `[[evergreen]]` link
    // still draws an edge in the page graph, with or without the plugin.
    fixture.write(
        "pages/Notes___Green.md",
        "maturity:: evergreen\n\n- Green\n",
    );
    let site = fixture.publish("site");
    for title in ["Notes/Seed", "Notes/Bud", "Notes/Green", "Dec 18th, 2026"] {
        assert_eq!(entry(&site, title), Value::Null, "{title}");
    }
    // The hidden value appears in no generated page, list or search file; the plugin's own module
    // names every stage.
    for path in walk(&site)
        .into_iter()
        .filter(|path| !path.starts_with(site.join("plugins")))
    {
        let text = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
        assert!(!text.contains("evergreen"), "{}", path.display());
    }
}

/// The page's `<main>`: what a reader sees of the page itself. Any turned-on plugin adds the
/// host loader and the page's metadata to the head of every page.
fn main(site: &Path, title: &str) -> String {
    let html = html(site, title);
    let start = html.find("<main>").unwrap();
    html[start..start + html[start..].find("</main>").unwrap()].to_owned()
}

#[test]
fn an_unlabelled_page_matches_the_build_without_the_plugin() {
    let with = Fixture::new(":lsg/plugins [:page-maturity]");
    let without = Fixture::new("");
    let (with_site, without_site) = (with.publish("site"), without.publish("site"));
    for title in ["Notes/Plain", "Notes/Ripe"] {
        assert_eq!(
            main(&with_site, title),
            main(&without_site, title),
            "{title}"
        );
        assert_eq!(entry(&with_site, title), Value::Null, "{title}");
    }
}
