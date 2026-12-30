use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use logseq_gardener_sdk::page_titles::FilenameFormat;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::publish_site;

static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "lsg-site-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, relative: &str, contents: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contents).unwrap();
        path
    }

    fn garden(&self) -> PathBuf {
        self.0.join("garden")
    }

    fn output(&self) -> PathBuf {
        self.0.join("site")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, directory: &Path, result: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            let metadata = fs::symlink_metadata(&path).unwrap();
            if metadata.is_dir() {
                visit(root, &path, result);
            } else if metadata.is_file() {
                result.insert(
                    path.strip_prefix(root).unwrap().to_owned(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

fn route(title: &str) -> String {
    let hash = title
        .as_bytes()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
        });
    format!("p-{hash:016x}.html")
}

/// The text of the inline `<script>` that carries `attribute`.
fn inline_script<'p>(page: &'p str, attribute: &str) -> &'p str {
    let start = page.find(&format!("<script {attribute}>")).unwrap() + attribute.len() + 9;
    &page[start..start + page[start..].find("</script>").unwrap()]
}

/// A hand-minified inline script from `src/site/` without its comment lines.
fn minified(name: &str) -> String {
    let source = match name {
        "theme-start.js" => include_str!("../src/site/theme-start.js"),
        "fragments.js" => include_str!("../src/site/fragments.js"),
        _ => unreachable!(),
    };
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .collect()
}

fn html(root: &Path, title: &str) -> String {
    fs::read_to_string(root.join(route(title))).unwrap()
}

#[test]
fn selects_display_titles_and_withholds_private_content_without_source_changes() {
    let fixture = Fixture::new();
    // Logseq's first load reads this file before `Notes___Other.md`, so `[[notes/other]]`
    // keeps that page's title.
    fixture.write(
        "garden/pages/Lead.md",
        concat!(
            "title:: Notes/Start\n",
            "- Read [[notes/other]] and [[Notes/Private/Hidden]].\n",
            "- {{embed [[Notes/Private/Hidden]]}}\n",
            "- ((12345678-1234-1234-1234-123456789abc))\n",
            "- ![image](../assets/shared.png)\n",
            "- ![same](../assets/shared.png)\n",
        ),
    );
    fixture.write("garden/pages/Notes___Other.md", "- Other visible page\n");
    fixture.write(
        "garden/pages/Notes___Private___Hidden.md",
        concat!(
            "public:: true\n",
            "- EXCLUDED_PAGE_SENTINEL\n",
            "  id:: 12345678-1234-1234-1234-123456789abc\n",
            "  - EXCLUDED_BLOCK_SENTINEL\n",
            "- ![secret](../assets/excluded.png)\n",
        ),
    );
    fixture.write(
        "garden/pages/Notes___Withheld.md",
        concat!(
            "- Otherwise visible\n",
            "  - WITHHELD_CHILD_SENTINEL\n",
            "    public:: false\n",
            "- ![private](../assets/private.png)\n",
        ),
    );
    fixture.write(
        "garden/pages/Notes___Literal.md",
        "```text\npublic:: false\n```\n",
    );
    fixture.write("garden/journals/2026_10_07.md", "- JOURNAL_SENTINEL\n");
    fixture.write("garden/assets/shared.png", "SELECTED_ASSET_CONTENT");
    fixture.write("garden/assets/excluded.png", "EXCLUDED_ASSET_SENTINEL");
    fixture.write("garden/assets/private.png", "WITHHELD_ASSET_SENTINEL");
    let before = files(&fixture.garden());
    let selection = NamespaceSelection::new(&["Notes"], &["Notes/Private"]).unwrap();
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    assert_eq!(report.pages, 3);
    assert_eq!(report.assets, 1);
    assert_eq!(report.skipped_journals, 1);
    assert_eq!(report.withheld_pages, 1);
    assert_eq!(files(&fixture.garden()), before);
    let index = fs::read_to_string(fixture.output().join("index.html")).unwrap();
    for title in ["Notes/Start", "Notes/Other", "Notes/Literal"] {
        assert!(index.contains(title));
        assert!(index.contains(&route(title)));
    }
    assert!(!index.contains("Notes/Private/Hidden"));
    assert!(!index.contains("Notes/Withheld"));
    let start = html(&fixture.output(), "Notes/Start");
    assert!(start.contains(&format!("href=\"{}\"", route("Notes/Other"))));
    assert!(
        !fixture
            .output()
            .join(route("Notes/Private/Hidden"))
            .exists()
    );
    assert!(html(&fixture.output(), "Notes/Literal").contains("public:: false"));
    let output = files(&fixture.output());
    for contents in output.values() {
        let text = String::from_utf8_lossy(contents);
        for sentinel in [
            "EXCLUDED_PAGE_SENTINEL",
            "EXCLUDED_BLOCK_SENTINEL",
            "EXCLUDED_ASSET_SENTINEL",
            "WITHHELD_CHILD_SENTINEL",
            "WITHHELD_ASSET_SENTINEL",
            "JOURNAL_SENTINEL",
        ] {
            assert!(!text.contains(sentinel), "leaked {sentinel}");
        }
    }
    let asset_paths: Vec<_> = output
        .iter()
        .filter(|(_, content)| content.as_slice() == b"SELECTED_ASSET_CONTENT")
        .map(|(path, _)| path)
        .collect();
    assert_eq!(asset_paths.len(), 1);
    let asset_route = asset_paths[0].to_string_lossy();
    assert!(start.contains(&format!("src=\"{asset_route}\"")));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.source == Path::new("pages/Lead.md"))
    );
    for construct in ["page reference", "block reference", "macro"] {
        assert!(
            report
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.source == Path::new("pages/Lead.md")
                    && diagnostic.message.to_lowercase().contains(construct)),
            "missing {construct} diagnostic: {:?}",
            report.diagnostics
        );
    }
}

#[test]
fn renders_readable_markup_and_escapes_source_html_and_unsafe_links() {
    let fixture = Fixture::new();
    fixture.write(
        "garden/pages/Notes___Markup.md",
        concat!(
            "# Heading\n\n",
            "- Parent **strong** and *emphasis* and `literal <tag>`\n",
            "  - Child item\n\n",
            "> A quoted paragraph\n\n",
            "| Name | Value |\n| --- | --- |\n| Cell | Content |\n\n",
            "```rust\nlet x = \"<unsafe>\";\n```\n\n",
            "<script>alert('SOURCE_HTML_SENTINEL')</script>\n\n",
            "- [danger](javascript:alert)\n",
            "- [safe](https://example.com/?a=1&b=2)\n",
            "- ![remote](http://example.com/remote.png)\n",
            "- {{query (page-property public true)}}\n",
        ),
    );
    let selection = NamespaceSelection::new(&["Notes"], &[]).unwrap();
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    let page = html(&fixture.output(), "Notes/Markup");
    for tag in [
        "<h1",
        "<ul",
        "<li",
        "<strong",
        "<em",
        "<code",
        "<pre",
        "<blockquote",
        "<table",
    ] {
        assert!(page.contains(tag), "missing {tag}: {page}");
    }
    for content in [
        "Heading",
        "Child item",
        "Cell",
        "SOURCE_HTML_SENTINEL",
        "&lt;script&gt;",
        "&lt;unsafe&gt;",
        "literal &lt;tag&gt;",
    ] {
        assert!(page.contains(content), "missing {content}: {page}");
    }
    // Only these exact publisher-owned helpers are executable; the query adds its own.
    assert_eq!(page.matches("<script").count(), 5);
    assert!(page.contains("<script defer src=\"lsg-theme.js\"></script>"));
    assert!(page.contains("<script defer src=\"lsg-shell.js\"></script>"));
    assert!(page.contains("<script defer src=\"lsg-queries.js\"></script>"));
    assert!(page.contains("Live query for pages"));
    assert!(!page.contains("{{query"));
    assert_eq!(
        inline_script(&page, "data-lsg-theme-script"),
        minified("theme-start.js")
    );
    assert_eq!(
        inline_script(&page, "data-lsg-fragments"),
        minified("fragments.js")
    );
    assert!(!page.contains("<script>SOURCE_HTML_SENTINEL"));
    assert!(!page.contains("href=\"javascript:"));
    assert!(!page.contains("src=\"http://example.com/remote.png\""));
    assert!(page.contains("href=\"https://example.com/?a=1&amp;b=2\""));
    assert!(report.diagnostics.len() >= 3, "{:?}", report.diagnostics);
    assert_eq!(report.assets, 0);
}

#[test]
fn email_autolink_preserves_the_address_without_parser_fields() {
    let fixture = Fixture::new();
    fixture.write("garden/pages/Notes___Email.md", "- <reader@example.com>\n");
    let selection = NamespaceSelection::new(&["Notes"], &[]).unwrap();
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    let page = html(&fixture.output(), "Notes/Email");
    assert!(
        page.contains("reader@example.com"),
        "missing email address: {page}"
    );
    assert!(!page.contains("local_part"), "parser fields leaked: {page}");
    assert!(page.contains("<a href=\"mailto:reader@example.com\">reader@example.com</a>"));
    assert!(
        report
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.source == std::path::Path::new("."))
    );
}

#[test]
fn refuses_existing_or_source_descendant_output_without_changing_files() {
    let fixture = Fixture::new();
    fixture.write("garden/pages/Notes.md", "- Input\n");
    fixture.write("site/keep.txt", "EXISTING_OUTPUT_SENTINEL");
    let selection = NamespaceSelection::new(&["Notes"], &[]).unwrap();
    let before = files(&fixture.0);
    assert!(
        publish_site(
            fixture.garden(),
            fixture.output(),
            FilenameFormat::TripleLowbar,
            &selection
        )
        .is_err()
    );
    assert_eq!(files(&fixture.0), before);
    let nested = fixture.garden().join("new-site");
    assert!(
        publish_site(
            fixture.garden(),
            &nested,
            FilenameFormat::TripleLowbar,
            &selection
        )
        .is_err()
    );
    assert!(!nested.exists());
    assert_eq!(files(&fixture.0), before);
    let absent_parent = fixture.0.join("absent/site");
    assert!(
        publish_site(
            fixture.garden(),
            &absent_parent,
            FilenameFormat::TripleLowbar,
            &selection
        )
        .is_err()
    );
    assert!(!absent_parent.exists());
}

#[test]
fn rejects_lowercase_title_ambiguity_before_creating_output() {
    let fixture = Fixture::new();
    fixture.write("garden/pages/a.md", "title:: Notes/Same\n- First\n");
    fixture.write("garden/pages/b.md", "title:: Notes/same\n- Second\n");
    let selection = NamespaceSelection::new(&["Notes"], &[]).unwrap();
    assert!(
        publish_site(
            fixture.garden(),
            fixture.output(),
            FilenameFormat::TripleLowbar,
            &selection
        )
        .is_err()
    );
    assert!(!fixture.output().exists());
}

#[test]
fn stable_page_routes_survive_selection_changes() {
    let fixture = Fixture::new();
    fixture.write("garden/pages/Notes___Start.md", "- Start\n");
    fixture.write("garden/pages/Notes___Other.md", "- Other\n");
    let all = NamespaceSelection::new(&["Notes"], &[]).unwrap();
    let single = NamespaceSelection::new(&["Notes/Start"], &[]).unwrap();
    let second = fixture.0.join("second-site");
    publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &all,
    )
    .unwrap();
    publish_site(
        fixture.garden(),
        &second,
        FilenameFormat::TripleLowbar,
        &single,
    )
    .unwrap();
    assert!(fixture.output().join(route("Notes/Start")).exists());
    assert!(second.join(route("Notes/Start")).exists());
    assert!(!second.join(route("Notes/Other")).exists());
}

#[test]
fn rejects_missing_traversal_and_unsupported_assets_with_diagnostics() {
    let fixture = Fixture::new();
    fixture.write(
        "garden/pages/Notes.md",
        concat!(
            "- ![outside](../../outside.png)\n",
            "- ![encoded](%2e%2e/%2e%2e/outside.png)\n",
            "- ![missing](../assets/missing.png)\n",
            "- ![suffix](../assets/valid.png?secret=1)\n",
            "- ![unsupported](../assets/source.html)\n",
        ),
    );
    fixture.write("outside.png", "OUTSIDE_ASSET_SENTINEL");
    fixture.write("garden/assets/valid.png", "SUFFIX_ASSET_SENTINEL");
    fixture.write("garden/assets/source.html", "UNSUPPORTED_ASSET_SENTINEL");
    let selection = NamespaceSelection::new(&["Notes"], &[]).unwrap();
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    assert_eq!(report.assets, 0);
    assert!(report.diagnostics.len() >= 5, "{:?}", report.diagnostics);
    for contents in files(&fixture.output()).values() {
        let text = String::from_utf8_lossy(contents);
        for sentinel in [
            "OUTSIDE_ASSET_SENTINEL",
            "SUFFIX_ASSET_SENTINEL",
            "UNSUPPORTED_ASSET_SENTINEL",
        ] {
            assert!(!text.contains(sentinel));
        }
    }
}

#[cfg(unix)]
#[test]
fn rejects_asset_file_and_directory_symlinks() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    fixture.write(
        "garden/pages/Notes.md",
        "- ![file](../assets/link.png)\n- ![directory](../assets/linked/image.png)\n",
    );
    let outside = fixture.write("outside/image.png", "SYMLINK_ASSET_SENTINEL");
    fs::create_dir_all(fixture.garden().join("assets")).unwrap();
    symlink(&outside, fixture.garden().join("assets/link.png")).unwrap();
    symlink(
        outside.parent().unwrap(),
        fixture.garden().join("assets/linked"),
    )
    .unwrap();
    let selection = NamespaceSelection::new(&["Notes"], &[]).unwrap();
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    assert_eq!(report.assets, 0);
    assert!(report.diagnostics.len() >= 2);
    assert!(
        files(&fixture.output())
            .values()
            .all(|contents| !String::from_utf8_lossy(contents).contains("SYMLINK_ASSET_SENTINEL"))
    );
}

#[test]
fn block_links_resolve_selected_nested_ids_without_exposing_other_targets() {
    let fixture = Fixture::new();
    let id = "67da7fc2-1c1f-46e9-84b0-dee824e45395";
    let duplicate = "12345678-1234-1234-1234-123456789abc";
    let excluded = "22345678-1234-1234-1234-123456789abc";
    let private = "32345678-1234-1234-1234-123456789abc";
    let root = "42345678-1234-1234-1234-123456789abc";
    fixture.write("garden/pages/Notes___Start.md", format!(
        "- Reference (({}))\n- Duplicate (({duplicate}))\n- Hidden (({excluded})) (({private}))\n- Root (({root}))\n- Invalid ((not-a-uuid))\n", id.to_uppercase()));
    fixture.write("garden/pages/Notes___Target.md", format!(
        "id:: {root}\n- Parent\n  - Nested **target** & <unsafe> [[Notes/Other]]\n    id:: {id}\n  - Duplicate one\n    id:: {duplicate}\n- Malformed\n  id:: not-a-uuid\n"));
    fixture.write(
        "garden/pages/Notes___Duplicate.md",
        format!("- Duplicate two\n  id:: {}\n", duplicate.to_uppercase()),
    );
    fixture.write(
        "garden/pages/Notes___Excluded.md",
        format!("- EXCLUDED SECRET ![x](../assets/private.png)\n  id:: {excluded}\n"),
    );
    fixture.write(
        "garden/pages/Notes___Private.md",
        format!("public:: false\n- PRIVATE SECRET\n  id:: {private}\n"),
    );
    fixture.write("garden/assets/private.png", b"SECRET ASSET");
    let before = files(&fixture.garden());
    let selection = NamespaceSelection::new(&["Notes"], &["Notes/Excluded"]).unwrap();
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    let start = html(&fixture.output(), "Notes/Start");
    let target = html(&fixture.output(), "Notes/Target");
    assert!(
        start.contains(&format!("href=\"{}#block-{id}\"", route("Notes/Target"))),
        "{start}"
    );
    assert!(target.contains(&format!("id=\"block-{id}\"")), "{target}");
    assert!(
        start.contains("<span class=\"block-ref\">Nested <strong>target</strong> &amp; &lt;unsafe&gt; <span class=\"page-reference\"><span>Notes/Other</span></span></span>"),
        "{start}"
    );
    // Logseq reads Notes___Duplicate.md before Notes___Target.md, so its block keeps the id.
    assert!(
        start.contains(&format!(
            "href=\"{}#block-{duplicate}\"",
            route("Notes/Duplicate")
        )),
        "{start}"
    );
    assert!(start.contains("<span class=\"block-ref\">Duplicate two</span>"));
    assert!(!target.contains(&format!("id=\"block-{duplicate}\"")));
    for unavailable in [excluded, private, root] {
        assert!(!start.contains(&format!("#block-{unavailable}")));
        assert!(start.contains(&format!(
            "<span class=\"warning\" title=\"Block ref invalid\">(({unavailable}))</span>"
        )));
    }
    for contents in files(&fixture.output()).values() {
        let text = String::from_utf8_lossy(contents);
        for sentinel in [
            "EXCLUDED SECRET",
            "PRIVATE SECRET",
            "SECRET ASSET",
            "private.png",
            "id=\"block-not-a-uuid\"",
        ] {
            assert!(!text.contains(sentinel), "leaked {sentinel}");
        }
        assert!(!text.contains(&format!("id=\"block-{root}\"")));
    }
    assert_eq!(report.assets, 0);
    assert!(
        report
            .diagnostics
            .iter()
            .filter(|d| d.message.contains("block reference"))
            .count()
            >= 3
    );
    assert_eq!(before, files(&fixture.garden()));
}

#[test]
fn block_references_show_the_first_line_and_ids_follow_property_precedence() {
    let fixture = Fixture::new();
    let id = "12345678-1234-1234-1234-123456789abc";
    fixture.write(
        "garden/pages/Notes___Start.md",
        format!("- (({id}))\n- [My label]((({id})))\n"),
    );
    fixture.write(
        "garden/pages/Notes___Target.md",
        format!(
            "- {} {{}} {{{{embed [[Notes/Hidden]]}}}}\n  id:: invalid\n  custom-id:: {id}\n",
            "a".repeat(220)
        ),
    );
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &NamespaceSelection::new(&["Notes"], &[]).unwrap(),
    )
    .unwrap();
    let start = html(&fixture.output(), "Notes/Start");
    // The whole first line, as Logseq shows it; the embed inside it is left out.
    assert!(
        start.contains(&format!(
            "<span class=\"block-ref\">{} {{}} </span></a>",
            "a".repeat(220)
        )),
        "{start}"
    );
    assert!(!start.contains("Notes/Hidden"));
    assert!(
        start.contains("<span class=\"block-ref\">My label</span></a>"),
        "{start}"
    );
    assert!(html(&fixture.output(), "Notes/Target").contains(&format!("id=\"block-{id}\"")));
    assert_eq!(report.assets, 0);
}

#[test]
fn aliases_use_selected_visible_candidates_and_preserve_source() {
    let fixture = Fixture::new();
    fixture.write("garden/pages/Publish___Start.md", "- [[Shared]] [Source label]([[Shared]]) [[Clash]] [[Twice]] [[PrivateOnly]] [[ExcludedOnly]] [[Nested]] [[Literal]]\n");
    fixture.write("garden/pages/Publish___File.md", "title:: Publish/Chosen\nalias:: Shared, Shared, Clash, Twice\n\n- Selected content\n  alias:: Nested\n");
    fixture.write(
        "garden/pages/Publish___Other.md",
        "alias:: Twice\n\n- Another claim\n",
    );
    fixture.write(
        "garden/pages/Publish___Clash.md",
        "title:: Clash\n\n- A real title\n",
    );
    fixture.write("garden/pages/Publish___Private.md", "alias:: Shared, PrivateOnly\npublic:: false\n\n- PRIVATE_TEXT_SECRET ![secret](../assets/private.png) ![hidden](https://private.invalid/HIDDEN_PRIVATE_URL.png)\n");
    fixture.write("garden/pages/Excluded___Secret.md", "alias:: Shared, ExcludedOnly, Publish/Invisible\n\n- EXCLUDED_TEXT_SECRET ![secret](../assets/excluded.png) ![hidden](https://excluded.invalid/HIDDEN_EXCLUDED_URL.png)\n");
    fixture.write(
        "garden/pages/Publish___Literal.md",
        "alias:: `[[Literal]]`\n\n- Literal page\n",
    );
    fixture.write("garden/assets/private.png", "PRIVATE_ASSET_SECRET");
    fixture.write("garden/assets/excluded.png", "EXCLUDED_ASSET_SECRET");
    let original = files(&fixture.garden());
    let selection = NamespaceSelection::new(&["Publish", "Clash"], &[]).unwrap();
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    let generated = files(&fixture.output());
    let html = fs::read_to_string(fixture.output().join(route("Publish/Start"))).unwrap();
    assert!(html.contains(&format!("href=\"{}\">Shared</a>", route("Publish/Chosen"))));
    assert!(html.contains(&format!(
        "href=\"{}\">Source label</a>",
        route("Publish/Chosen")
    )));
    // A page's title names that page, although another page lists it as an alias.
    assert!(html.contains(&format!("href=\"{}\">Clash</a>", route("Clash"))));
    assert!(html.contains("<span class=\"page-reference unresolved\"><span>Twice</span>"));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message == "Ambiguous selected page reference: Twice")
    );
    for unavailable in ["PrivateOnly", "ExcludedOnly"] {
        assert!(html.contains(&format!(
            "<span class=\"page-reference unresolved\"><span>{unavailable}</span>"
        )));
    }
    // A block's `alias::` and a literal alias name no page's alias, so the links make
    // reference-only pages, as Logseq makes a page for each.
    for name in ["Nested", "Literal"] {
        assert!(html.contains(&format!("<a href=\"{}\">{name}</a>", route(name))));
    }
    assert_eq!(report.assets, 0);
    for content in generated.values() {
        let output = String::from_utf8_lossy(content);
        for sentinel in [
            "Publish/Private",
            "Excluded/Secret",
            "PRIVATE_TEXT_SECRET",
            "EXCLUDED_TEXT_SECRET",
            "PRIVATE_ASSET_SECRET",
            "EXCLUDED_ASSET_SECRET",
            "Publish/Invisible",
            "HIDDEN_PRIVATE_URL",
            "HIDDEN_EXCLUDED_URL",
        ] {
            assert!(!output.contains(sentinel), "output leaked {sentinel}");
        }
    }
    assert_eq!(original, files(&fixture.garden()));
    let second = fixture.0.join("site-again");
    publish_site(
        fixture.garden(),
        &second,
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    assert_eq!(generated, files(&second));
}

#[test]
fn normalized_title_collision_fails_before_output() {
    let fixture = Fixture::new();
    fixture.write("garden/pages/A.md", "title:: Café\n\n- A\n");
    fixture.write("garden/pages/B.md", "title:: CAFÉ\n\n- B\n");
    let selection = NamespaceSelection::new(&["Café", "CAFÉ"], &[]).unwrap();
    assert!(
        publish_site(
            fixture.garden(),
            fixture.output(),
            FilenameFormat::TripleLowbar,
            &selection
        )
        .is_err()
    );
    assert!(!fixture.output().exists());
}

#[test]
fn stylesheet_preserves_selection_sources_and_default_output() {
    use logseq_gardener_sdk::site::{SiteOptions, publish_site_with_options};
    let f = Fixture::new();
    f.write("garden/pages/Notes.md", "- Visible\n");
    f.write(
        "garden/pages/Notes___Private.md",
        "public:: false\n- PRIVATE_SENTINEL\n",
    );
    f.write("garden/pages/Other.md", "- EXCLUDED_SENTINEL\n");
    let css = fs::canonicalize(f.write("custom & theme.CSS", b"body {color: purple;}\n/* \xff */"))
        .unwrap();
    let selection = NamespaceSelection::new(&["Notes"], &[]).unwrap();
    let before = files(&f.garden());
    let ordinary = publish_site(
        f.garden(),
        f.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    let defaults = f.0.join("defaults");
    // Timings differ between any two builds; every other field must match.
    let without_timings = |mut report: logseq_gardener_sdk::site::SiteReport| {
        report.timings = Default::default();
        report
    };
    assert_eq!(
        without_timings(ordinary.clone()),
        without_timings(
            publish_site_with_options(
                f.garden(),
                &defaults,
                FilenameFormat::TripleLowbar,
                &selection,
                &SiteOptions::default()
            )
            .unwrap()
        )
    );
    assert_eq!(files(&f.output()), files(&defaults));
    let styled = f.0.join("styled");
    let report = publish_site_with_options(
        f.garden(),
        &styled,
        FilenameFormat::TripleLowbar,
        &selection,
        &SiteOptions {
            stylesheet: Some(css.clone()),
            ..SiteOptions::default()
        },
    )
    .unwrap();
    assert_eq!(without_timings(report), without_timings(ordinary));
    assert_eq!(
        fs::read(styled.join("custom.css")).unwrap(),
        fs::read(&css).unwrap()
    );
    for (name, contents) in files(&styled) {
        if name.extension().is_some_and(|ext| ext == "html") {
            let text = String::from_utf8(contents).unwrap();
            assert!(text.contains(
                "<link rel=\"stylesheet\" href=\"lsg-site.css\"><link rel=\"stylesheet\" href=\"custom.css\">"
            ));
            assert!(!text.contains("<style"));
            assert!(!text.contains("PRIVATE_SENTINEL") && !text.contains("EXCLUDED_SENTINEL"));
            assert!(!text.contains("custom &amp; theme"));
        }
    }
    assert_eq!(before, files(&f.garden()));
}

#[test]
fn stylesheet_errors_leave_destination_absent() {
    use logseq_gardener_sdk::site::{SiteOptions, publish_site_with_options};
    let f = Fixture::new();
    f.write("garden/pages/Notes.md", "- Visible\n");
    let wrong = f.write("theme.txt", "body{}");
    let directory = f.0.join("directory.css");
    fs::create_dir(&directory).unwrap();
    for path in [f.0.join("missing.css"), wrong, directory] {
        let error = publish_site_with_options(
            f.garden(),
            f.output(),
            FilenameFormat::TripleLowbar,
            &NamespaceSelection::new(&["Notes"], &[]).unwrap(),
            &SiteOptions {
                stylesheet: Some(path.clone()),
                ..SiteOptions::default()
            },
        )
        .unwrap_err();
        assert!(error.to_string().contains(&path.display().to_string()));
        assert!(!f.output().exists());
    }
}

#[cfg(unix)]
#[test]
fn stylesheet_rejects_symlink_files_and_parent_directories() {
    use logseq_gardener_sdk::site::{SiteOptions, publish_site_with_options};
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    f.write("garden/pages/Notes.md", "- Visible\n");
    let css = fs::canonicalize(f.write("styles/theme.css", "body{}")).unwrap();
    let root = fs::canonicalize(&f.0).unwrap();
    symlink(&css, root.join("linked.css")).unwrap();
    symlink(css.parent().unwrap(), root.join("linked")).unwrap();
    for path in [root.join("linked.css"), root.join("linked/theme.css")] {
        let error = publish_site_with_options(
            f.garden(),
            f.output(),
            FilenameFormat::TripleLowbar,
            &NamespaceSelection::new(&["Notes"], &[]).unwrap(),
            &SiteOptions {
                stylesheet: Some(path),
                ..SiteOptions::default()
            },
        )
        .unwrap_err();
        assert!(error.to_string().contains("symlink"));
        assert!(!f.output().exists());
    }
}

#[cfg(unix)]
#[test]
fn unreadable_stylesheet_leaves_destination_absent() {
    use logseq_gardener_sdk::site::{SiteOptions, publish_site_with_options};
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    f.write("garden/pages/Notes.md", "- Visible\n");
    let css = fs::canonicalize(f.write("unreadable.css", "body{}")).unwrap();
    fs::set_permissions(&css, fs::Permissions::from_mode(0o000)).unwrap();
    // Privileged test runners can read permissionless files.
    if fs::read(&css).is_err() {
        let error = publish_site_with_options(
            f.garden(),
            f.output(),
            FilenameFormat::TripleLowbar,
            &NamespaceSelection::new(&["Notes"], &[]).unwrap(),
            &SiteOptions {
                stylesheet: Some(css.clone()),
                ..SiteOptions::default()
            },
        )
        .unwrap_err();
        assert!(error.to_string().contains("unreadable.css"));
        assert!(!f.output().exists());
    }
    fs::set_permissions(&css, fs::Permissions::from_mode(0o600)).unwrap();
}

#[test]
fn email_autolinks_publish_without_assets_or_private_addresses() {
    let fixture = Fixture::new();
    fixture.write(
        "garden/pages/Notes___Contact.md",
        concat!(
            "- Contact <reader+news@example.org>.\n",
            "- Delimiters <reader?subject=hello#tag%20@example.org>.\n",
            "- Literal `<reader@example.org>`.\n",
            "- ~~~text\n  <fenced@example.org>\n  ~~~\n",
        ),
    );
    fixture.write(
        "garden/pages/Notes___Private.md",
        "public:: false\n- <private-sentinel@example.org>\n",
    );
    let before = files(&fixture.garden());
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &NamespaceSelection::new(&["Notes"], &[]).unwrap(),
    )
    .unwrap();
    let page = html(&fixture.output(), "Notes/Contact");
    assert!(
        page.contains("<a href=\"mailto:reader+news@example.org\">reader+news@example.org</a>")
    );
    assert!(page.contains(
        "<a href=\"mailto:reader%3Fsubject=hello%23tag%2520@example.org\">reader?subject=hello#tag%20@example.org</a>"
    ), "{page}");
    assert_eq!(page.matches("mailto:").count(), 2);
    assert!(page.contains("<code>&lt;reader@example.org&gt;</code>"));
    assert!(page.contains("&lt;fenced@example.org&gt;"));
    assert!(
        report.diagnostics.iter().all(|diagnostic| {
            diagnostic.source == Path::new(".")
                || diagnostic.source == Path::new("pages/Notes___Private.md")
                    && diagnostic.message.contains("withheld")
        }),
        "{:?}",
        report.diagnostics
    );
    assert_eq!(report.assets, 0);
    assert_eq!(report.withheld_pages, 1);
    for contents in files(&fixture.output()).values() {
        assert!(!String::from_utf8_lossy(contents).contains("private-sentinel"));
    }
    assert_eq!(files(&fixture.garden()), before);
}

#[test]
fn block_references_render_tasks_quotes_and_nesting_like_logseq() {
    let fixture = Fixture::new();
    let done = "12345678-1234-1234-1234-123456789ab1";
    let quote = "12345678-1234-1234-1234-123456789ab2";
    let heading = "12345678-1234-1234-1234-123456789ab3";
    let looped = "12345678-1234-1234-1234-123456789ab4";
    fixture.write(
        "garden/pages/Notes___Start.md",
        format!("- (({done}))\n- (({quote}))\n- (({heading}))\n- (({looped}))\n"),
    );
    fixture.write(
        "garden/pages/Notes___Target.md",
        format!(
            "- DONE figure out [[Notes/Start]] #tag\n  id:: {done}\n  second line\n  - child text\n- > quoted words\n  id:: {quote}\n- ## Setup\n  id:: {heading}\n- again (({looped}))\n  id:: {looped}\n"
        ),
    );
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &NamespaceSelection::new(&["Notes"], &[]).unwrap(),
    )
    .unwrap();
    let start = html(&fixture.output(), "Notes/Start");
    assert!(start.contains(&format!(
        "<a class=\"block-ref-link\" href=\"{}#block-{done}\"><span class=\"block-ref\"><span class=\"done\"><input class=\"task-checkbox\" type=\"checkbox\" checked disabled> figure out <span class=\"page-reference\"><span>Notes/Start</span></span> <span class=\"tag\">#tag</span></span></span></a>",
        route("Notes/Target")
    )), "{start}");
    let outline = start
        .split("<main>")
        .nth(1)
        .unwrap()
        .split("class=\"linked-references\"")
        .next()
        .unwrap();
    assert!(!outline.contains("second line") && !outline.contains("child text"));
    // A first line that is only a quote shows the quote, as Logseq shows a block's body.
    assert!(
        start.contains(&format!(
            "#block-{quote}\"><span class=\"block-ref\"><blockquote><p>quoted words"
        )),
        "{start}"
    );
    assert!(html(&fixture.output(), "Notes/Target").contains(&format!("id=\"block-{quote}\"")));
    assert!(start.contains("<span class=\"block-ref\"><span class=\"block-ref-heading\" role=\"heading\" aria-level=\"2\">Setup</span></span>"));
    // A reference to itself expands to Logseq's limit of five, then warns.
    assert_eq!(outline.matches("again ").count(), 5, "{start}");
    assert!(start.contains("<span class=\"warning\">Block ref nesting is too deep</span>"));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("Block ref nesting is too deep"))
    );
    assert!(!report.diagnostics.iter().any(|d| d.message.contains(quote)));
}

#[test]
fn publishes_markdown_outside_pages_and_names_files_a_note_page_shadows() {
    let fixture = Fixture::new();
    fixture.write("garden/pages/PARAMETERS.md", "- MAINTAINED_PAGE\n");
    fixture.write("garden/mise-tasks/PARAMETERS.md", "- TOOL_COPY\n");
    fixture.write("garden/mise-tasks/microfreak/Knobs.md", "- KNOBS_PAGE\n");
    let selection = NamespaceSelection::new(&["PARAMETERS", "Knobs"], &[]).unwrap();
    let report = publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &selection,
    )
    .unwrap();
    assert_eq!(report.pages, 2);
    assert!(html(&fixture.output(), "PARAMETERS").contains("MAINTAINED_PAGE"));
    assert!(html(&fixture.output(), "Knobs").contains("KNOBS_PAGE"));
    let output = files(&fixture.output());
    assert!(
        output
            .values()
            .all(|content| !String::from_utf8_lossy(content).contains("TOOL_COPY"))
    );
    assert!(
        report.diagnostics.iter().any(|diagnostic| diagnostic.source
            == Path::new("mise-tasks/PARAMETERS.md")
            && diagnostic.message.contains("same title")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn pages_link_shared_styles_and_keep_only_pre_paint_scripts_inline() {
    let fixture = Fixture::new();
    fixture.write(
        "garden/pages/Publish.md",
        "- Start [[Publish/Start]]\n  - Child\n",
    );
    fixture.write("garden/pages/Publish___Start.md", "- [[Publish]] body\n");
    publish_site(
        fixture.garden(),
        fixture.output(),
        FilenameFormat::TripleLowbar,
        &NamespaceSelection::new(&["Publish"], &[]).unwrap(),
    )
    .unwrap();
    let site = fixture.output();
    let styles = fs::read_to_string(site.join("lsg-site.css")).unwrap();
    for part in [
        include_str!("../src/site/theme.css"),
        include_str!("../src/site/outline.css"),
        include_str!("../src/site/inline.css"),
        include_str!("../src/site/references.css"),
    ] {
        assert!(styles.contains(part));
    }
    assert!(
        fs::read_to_string(site.join("lsg-theme.js"))
            .unwrap()
            .contains("logseqGardenerInitTheme")
    );
    for title in ["Publish", "Publish/Start"] {
        let page = html(&site, title);
        assert!(!page.contains("<style"), "{title}");
        let head = &page[..page.find("</head>").unwrap()];
        let at = |text: &str| head.find(text).unwrap_or_else(|| panic!("{title}: {text}"));
        // The theme applies before the styles and the deferred controller follows it.
        assert!(at("data-lsg-theme-script") < at("src=\"lsg-theme.js\""));
        assert!(at("src=\"lsg-theme.js\"") < at("href=\"lsg-site.css\""));
        assert!(head.contains("<script defer src=\"lsg-theme.js\"></script>"));
        // Inline scripts on an ordinary page: the theme start and the fragment reveal.
        let inline: usize = page
            .split("<script")
            .skip(1)
            .filter(|tag| !tag.starts_with(" defer src="))
            .map(|tag| tag[..tag.find("</script>").unwrap()].len())
            .sum();
        assert!(inline <= 1500, "{title}: {inline} bytes of inline script");
    }
}
