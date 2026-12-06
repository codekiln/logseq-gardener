//! Favicons: the `:lsg/favicon` key, the copied files and the head links, with and without
//! readable URLs, beside `:lsg/install`, and the sites that do not opt in.
use logseq_gardener_sdk::journals::JournalDate;
use logseq_gardener_sdk::page_titles::FilenameFormat;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::{PageUrls, SiteError, SiteOptions, publish_site_with_options};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const FAVICON: &str = r#":lsg/favicon {:svg "assets/favicon.svg" :png "assets/favicon-32.png" :ico "assets/favicon.ico" :apple-touch-icon "assets/apple-touch-icon.png"}"#;
const INSTALL: &str =
    r#":lsg/install {:name "Ghost in the Patch" :short-name "GitP" :icon "assets/app-icon.png"}"#;
const BASE_CONFIG: &str =
    r#":publishing/all-pages-public? true :journal/page-title-format "yyyy-MM-dd EEE""#;
const HEAD: &str = "<link rel=\"icon\" href=\"favicon.ico\"><link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"lsg-favicon.png\"><link rel=\"icon\" type=\"image/svg+xml\" href=\"lsg-favicon.svg\"><link rel=\"apple-touch-icon\" href=\"lsg-apple-touch-icon.png\">";
const SVG: &str = "<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\"><rect width=\"32\" height=\"32\"/></svg>\n";
const OUTPUTS: [&str; 4] = [
    "favicon.ico",
    "lsg-favicon.png",
    "lsg-favicon.svg",
    "lsg-apple-touch-icon.png",
];

/// A PNG header for a square image, then filler: the checks read only the header.
fn png(side: u32, total: usize) -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
    bytes.extend(b"IHDR");
    bytes.extend(side.to_be_bytes());
    bytes.extend(side.to_be_bytes());
    bytes.resize(total, 7);
    bytes
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-favicon-site-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let fixture = Self(fs::canonicalize(root).unwrap());
        fixture.config(FAVICON);
        fixture.write(
            "pages/Docs___Guide___Start.md",
            "- Start here. See [[Other]].\n- A query {{query (page-tags [[Guide]])}}\n",
        );
        fixture.write("pages/Other.md", "- Other links [[Docs/Guide/Start]].\n");
        fixture.write(
            "journals/2026_10_23.md",
            "- A journal about [[Docs/Guide/Start]].\n",
        );
        fixture.write("assets/favicon.svg", SVG);
        fixture.write_bytes("assets/favicon-32.png", &png(32, 300));
        let mut ico = vec![0, 0, 1, 0, 3, 0];
        ico.resize(500, 1);
        fixture.write_bytes("assets/favicon.ico", &ico);
        fixture.write_bytes("assets/apple-touch-icon.png", &png(180, 900));
        fixture.write_bytes("assets/app-icon.png", &png(512, 2_000));
        fixture
    }

    fn config(&self, extra: &str) {
        self.write("logseq/config.edn", &format!("{{{BASE_CONFIG} {extra}}}"));
    }

    fn write(&self, name: &str, text: &str) {
        self.write_bytes(name, text.as_bytes());
    }

    fn write_bytes(&self, name: &str, bytes: &[u8]) {
        let path = self.0.join("garden").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn options(readable: bool) -> SiteOptions {
        SiteOptions {
            journals: true,
            build_date: Some(JournalDate::new(2026, 10, 24).unwrap()),
            page_urls: if readable {
                PageUrls::Readable
            } else {
                PageUrls::default()
            },
            old_url_redirects: true,
            ..SiteOptions::default()
        }
    }

    fn publish_with(
        &self,
        site: &str,
        readable: bool,
        roots: &[&str],
    ) -> Result<PathBuf, SiteError> {
        let output = self.0.join(site);
        let selection = NamespaceSelection::new(roots, &[]).unwrap();
        publish_site_with_options(
            self.0.join("garden"),
            &output,
            FilenameFormat::TripleLowbar,
            &selection,
            &Self::options(readable),
        )
        .map(|_| output)
    }

    fn publish(&self, site: &str, readable: bool) -> Result<PathBuf, SiteError> {
        self.publish_with(site, readable, &["Docs", "Other"])
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Every file under `root`, relative and slash-separated, with its bytes.
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn visit(root: &Path, path: &Path, result: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, result);
            } else {
                let relative = path.strip_prefix(root).unwrap().to_string_lossy();
                result.insert(relative.replace('\\', "/"), fs::read(&path).unwrap());
            }
        }
    }
    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A full page carries the shell's header; redirect pages and fragments do not.
fn is_full_page(route: &str, html: &str) -> bool {
    route.ends_with(".html") && html.contains("<header class=\"lsg-header")
}

/// `target`, a URL relative to the site root, resolved from the page at `route`.
fn resolve(route: &str, html: &str, target: &str) -> String {
    let base = html
        .split("<base href=\"")
        .nth(1)
        .map_or("", |rest| rest.split('"').next().unwrap());
    let folder = route.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut parts: Vec<&str> = folder.split('/').filter(|p| !p.is_empty()).collect();
    parts.truncate(parts.len().saturating_sub(base.matches("../").count()));
    parts.push(target);
    parts.join("/")
}

#[test]
fn the_key_copies_each_file_unchanged_and_leaves_it_out_of_the_site_list() {
    let fixture = Fixture::new();
    let files = files(&fixture.publish("site", false).unwrap());
    for (output, source) in [
        ("favicon.ico", "favicon.ico"),
        ("lsg-favicon.png", "favicon-32.png"),
        ("lsg-favicon.svg", "favicon.svg"),
        ("lsg-apple-touch-icon.png", "apple-touch-icon.png"),
    ] {
        assert_eq!(
            files[output],
            fs::read(fixture.0.join("garden/assets").join(source)).unwrap(),
            "{output}"
        );
    }
    let listed = text(&files["lsg-site.json"]);
    for name in OUTPUTS {
        assert!(!listed.contains(name), "{name} in {listed}");
    }
}

#[test]
fn every_full_page_links_the_icons_and_nothing_else_does() {
    for readable in [false, true] {
        let fixture = Fixture::new();
        let files = files(&fixture.publish("site", readable).unwrap());
        let mut full = Vec::new();
        for (route, bytes) in &files {
            if !route.ends_with(".html") {
                continue;
            }
            let html = text(bytes);
            if is_full_page(route, &html) {
                assert!(html.contains(HEAD), "{route} lacks the favicon links");
                assert_eq!(html.matches("rel=\"icon\"").count(), 3, "{route}");
                assert_eq!(
                    html.matches("rel=\"apple-touch-icon\"").count(),
                    1,
                    "{route}"
                );
                if let Some(base) = html.find("<base href") {
                    assert!(base < html.find("rel=\"icon\"").unwrap(), "{route}");
                }
                for target in OUTPUTS {
                    let resolved = resolve(route, &html, target);
                    assert!(
                        files.contains_key(&resolved),
                        "{route}: {target} → {resolved}"
                    );
                }
                full.push(route.as_str());
            } else {
                assert!(!html.contains("rel=\"icon\""), "{route} is not a full page");
            }
        }
        for expected in ["index.html", "pages.html", "graph.html"] {
            assert!(full.contains(&expected), "{expected} in {full:?}");
        }
        if readable {
            for expected in ["Docs/Guide/Start/index.html", "Docs/index.html"] {
                assert!(full.contains(&expected), "{expected} in {full:?}");
            }
            assert!(
                files.iter().any(|(route, bytes)| route.starts_with("p-")
                    && text(bytes).contains("http-equiv=\"refresh\"")),
                "an old-address redirect page exists"
            );
        }
        assert!(files.keys().any(|route| route.starts_with("_refs/")));
    }
}

#[test]
fn the_key_changes_only_the_icon_files_and_the_head() {
    for readable in [false, true] {
        let fixture = Fixture::new();
        let with = files(
            &fixture
                .publish(&format!("with-{readable}"), readable)
                .unwrap(),
        );
        fixture.config("");
        let without = files(
            &fixture
                .publish(&format!("without-{readable}"), readable)
                .unwrap(),
        );
        let mut stripped: BTreeMap<String, Vec<u8>> = with
            .into_iter()
            .filter(|(route, _)| !OUTPUTS.contains(&route.as_str()))
            .map(|(route, bytes)| {
                let bytes = if route.ends_with(".html") {
                    text(&bytes).replace(HEAD, "").into_bytes()
                } else {
                    bytes
                };
                (route, bytes)
            })
            .collect();
        let mut other = without;
        for map in [&mut stripped, &mut other] {
            map.remove("lsg-site.json");
        }
        assert_eq!(
            stripped.keys().collect::<Vec<_>>(),
            other.keys().collect::<Vec<_>>()
        );
        for (route, bytes) in &stripped {
            assert!(bytes == &other[route], "{route} differs");
        }
        for (route, bytes) in &other {
            assert!(!text(bytes).contains("rel=\"icon\""), "{route}");
        }
    }
}

#[test]
fn a_favicon_touch_icon_replaces_the_installation_link() {
    let fixture = Fixture::new();
    fixture.config(&format!("{FAVICON} {INSTALL}"));
    let files = files(&fixture.publish("site", true).unwrap());
    let home = text(&files["index.html"]);
    assert_eq!(
        home.matches("rel=\"apple-touch-icon\"").count(),
        1,
        "{home}"
    );
    assert!(home.contains("<link rel=\"apple-touch-icon\" href=\"lsg-apple-touch-icon.png\">"));
    assert!(home.contains("<link rel=\"manifest\" href=\"lsg.webmanifest\">"));
    assert!(text(&files["lsg.webmanifest"]).contains("\"src\":\"lsg-icon.png\""));
    assert!(files.contains_key("lsg-icon.png"));

    // Without a favicon touch icon, the installation keeps its own link beside the tab icons.
    fixture.config(&format!(
        r#":lsg/favicon {{:svg "assets/favicon.svg"}} {INSTALL}"#
    ));
    let svg_only = self::files(&fixture.publish("svg-only", true).unwrap());
    let home = text(&svg_only["index.html"]);
    assert!(home.contains(
        "<link rel=\"icon\" type=\"image/svg+xml\" href=\"lsg-favicon.svg\"><link rel=\"manifest\" href=\"lsg.webmanifest\"><link rel=\"apple-touch-icon\" href=\"lsg-icon.png\">"
    ));
    assert!(!svg_only.contains_key("favicon.ico"));
}

#[test]
fn key_and_file_errors_stop_the_build_before_output() {
    let cases = [
        (
            r#":lsg/favicon {:icon "assets/favicon.svg"}"#,
            vec![":icon", ":ico, :png, :svg, :apple-touch-icon"],
        ),
        (r#":lsg/favicon {}"#, vec!["needs at least one"]),
        (
            r#":lsg/favicon {:svg "assets/favicon-32.png"}"#,
            vec!["assets/favicon-32.png", "not an SVG image"],
        ),
        (
            r#":lsg/favicon {:ico "../favicon.ico"}"#,
            vec!["../favicon.ico", "inside the garden folder"],
        ),
        (
            r#":lsg/favicon {:apple-touch-icon "assets/favicon-32.png"}"#,
            vec!["32 by 32", "120 to 1024"],
        ),
        (
            r#":lsg/favicon {:png "assets/missing.png"}"#,
            vec!["does not exist"],
        ),
    ];
    for (config, expected) in cases {
        let fixture = Fixture::new();
        fixture.config(config);
        let output = fixture.0.join("site");
        let error = fixture.publish("site", false).unwrap_err();
        assert!(matches!(error, SiteError::Favicon(_)), "{error:?}");
        let message = error.to_string();
        assert!(
            message.starts_with("logseq/config.edn: :lsg/favicon "),
            "{message}"
        );
        for part in expected {
            assert!(message.contains(part), "{config}: {message}");
        }
        assert!(!output.exists(), "{config}: output was created");
    }
}

#[test]
fn a_page_named_for_an_icon_fails_under_readable_urls() {
    let fixture = Fixture::new();
    fixture.write("pages/favicon.ico.md", "- A page named like the icon\n");
    let error = fixture
        .publish_with("site", true, &["Docs", "Other", "favicon.ico"])
        .unwrap_err();
    assert!(error.to_string().contains("favicon.ico"), "{error}");
    assert!(!fixture.0.join("site").exists());
    fixture.config("");
    assert!(
        fixture
            .publish_with("plain", true, &["Docs", "Other", "favicon.ico"])
            .is_ok()
    );
}
