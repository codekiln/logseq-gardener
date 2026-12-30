use logseq_gardener_sdk::{
    page_titles::FilenameFormat,
    publishing::NamespaceSelection,
    site::{SiteReport, publish_site},
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

mod support;
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new(config: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "lsg-properties-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(p.join("garden/pages")).unwrap();
        fs::create_dir_all(p.join("garden/logseq")).unwrap();
        // These gardens publish every page, so the tests can focus on other settings.
        let config = config.replacen('{', "{:publishing/all-pages-public? true ", 1);
        fs::write(p.join("garden/logseq/config.edn"), config).unwrap();
        Self(p)
    }
    fn page(&self, name: &str, text: &str) {
        fs::write(
            self.0
                .join("garden/pages")
                .join(format!("{}.md", name.replace('/', "___"))),
            text,
        )
        .unwrap();
    }
    fn publish(&self) -> SiteReport {
        publish_site(
            self.0.join("garden"),
            self.0.join("site"),
            FilenameFormat::TripleLowbar,
            &NamespaceSelection::new(&["Visible"], &["Visible/Excluded"]).unwrap(),
        )
        .unwrap()
    }
    fn html(&self, name: &str) -> String {
        fs::read_to_string(self.0.join("site").join(route(name))).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn route(name: &str) -> String {
    format!(
        "p-{:016x}.html",
        name.as_bytes()
            .iter()
            .fold(0xcbf29ce484222325_u64, |h, b| (h ^ u64::from(*b))
                .wrapping_mul(0x100000001b3))
    )
}
fn properties(html: &str) -> &str {
    html.split_once("<section class=\"page-properties\"")
        .map(|(_, s)| s.split_once("</section>").unwrap().0)
        .unwrap_or("")
}
/// The Linked References header and the fragment files it loads.
fn backlinks(f: &Fixture, title: &str) -> String {
    let html = f.html(title);
    let header = html
        .split_once("data-refs=\"linked\"")
        .unwrap()
        .1
        .split_once("</section>")
        .unwrap()
        .0;
    let stem = format!("{}-linked-", route(title).trim_end_matches(".html"));
    let mut paths: Vec<_> = std::fs::read_dir(f.0.join("site/_refs"))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(&stem)
        })
        .collect();
    paths.sort();
    header.to_owned()
        + &paths
            .into_iter()
            .map(|path| support::read_text(&path))
            .collect::<String>()
}

#[test]
fn book_and_preset_properties_keep_order_scalars_aliases_and_avoid_duplicate_sequences() {
    let f = Fixture::new("{:publishing/page-properties? true}");
    f.page("Visible/Book/One", "alias:: [[First chapter]]\n- One\n");
    f.page("Visible/Book/Two","rating:: 4\nfinished:: false\nprev:: [[First chapter]]\nlabel:: A & B < C\ndownload:: https://media.example/preset.mbp?x=1&y=2\nnext:: [[Visible/Preset/016]]\n- Two\n");
    f.page(
        "Visible/Preset/016",
        "number:: 016\nprev:: [[Visible/Book/Two]]\n- Preset\n",
    );
    let source = fs::read(f.0.join("garden/pages/Visible___Book___Two.md")).unwrap();
    f.publish();
    let html = f.html("Visible/Book/Two");
    let props = properties(&html);
    assert!(props.contains("<summary id=\"page-properties\" tabindex=\"0\">Properties</summary>"));
    assert!(props.contains("<dt>rating</dt><dd>4</dd>"));
    assert!(props.contains("<dt>finished</dt><dd>false</dd>"));
    assert!(props.contains("A &amp; B &lt; C"));
    assert!(props.contains("href=\"https://media.example/preset.mbp?x=1&amp;y=2\""));
    assert!(props.contains("<a class=\"external-link\" target=\"_blank\" rel=\"noopener noreferrer\" href=\"https://media.example/preset.mbp"));
    assert!(props.contains(&format!(
        "<a class=\"page-ref\" href=\"{}\">First chapter</a>",
        route("Visible/Book/One")
    )));
    assert!(props.find("<dt>rating").unwrap() < props.find("<dt>prev").unwrap());
    assert!(!html.contains("class=\"page-sequence\""));
    assert!(
        !f.html("Visible/Preset/016")
            .contains("class=\"page-sequence\"")
    );
    assert!(properties(&f.html("Visible/Book")).is_empty());
    assert_eq!(
        fs::read(f.0.join("garden/pages/Visible___Book___Two.md")).unwrap(),
        source
    );
}

#[test]
fn hidden_mixed_and_unsafe_values_supply_no_rows_or_property_backlinks() {
    let f = Fixture::new(
        "{:publishing/page-properties? true :block-hidden-properties #{:secret :next}}",
    );
    f.page("Visible/Target", "- Target\n");
    f.page("Visible/Private", "public:: false\n- Hidden\n");
    f.page("Visible/A", "alias:: [[Collision]]\n- A\n");
    f.page("Visible/B", "alias:: [[Collision]]\n- B\n");
    f.page("Visible/Source","mixed:: [[Visible/Target]], [[Visible/Private]]\nambiguous:: [[Collision]]\nsecret:: [[Visible/Target]]\nid:: [[Visible/Target]]\nhl-type:: [[Visible/Target]]\nnext:: [[Visible/Target]]\nunsafe:: {{embed [[Visible/Target]]}}\nasset:: ../assets/local.wav\nfile-path:: file:///sensitive\nblock-ref:: ((a5292345-1111-1111-1111-111111111111))\nlocal:: /Users/private/file\nwindows:: C:\\private\\file.wav\nunc:: \\\\server\\file.wav\nscript:: javascript:alert(1)\ndata:: data:text/plain,hidden\n- Public body\n");
    f.publish();
    let html = f.html("Visible/Source");
    assert!(properties(&html).is_empty());
    assert!(!html.contains("class=\"page-sequence\""));
    for text in [
        "Visible/Private",
        "Collision",
        "sensitive",
        "local.wav",
        "hl-type",
        "Users/private",
        "javascript:",
        "data:text",
    ] {
        assert!(!html.contains(text), "{text}");
    }
    // Only withheld, hidden or unsafe values name the target, so it has no linked references.
    assert!(!f.html("Visible/Target").contains("data-refs=\"linked\""));
}

#[test]
fn property_backlinks_target_the_real_revealable_summary_and_resolve_bare_tags() {
    let f = Fixture::new(
        "{:publishing/page-properties? true :ref/linked-references-collapsed-threshold 0}",
    );
    f.page("Visible/Target", "- Target\n");
    f.page(
        "Visible/Source",
        "category:: [[Visible/Target]]\ntags:: Visible/Target\n- Source\n",
    );
    f.publish();
    let target = f.html("Visible/Target");
    assert!(backlinks(&f, "Visible/Target").contains(&format!(
        "href=\"{}#page-properties\">Page properties",
        route("Visible/Source")
    )));
    let source = f.html("Visible/Source");
    assert_eq!(source.matches("id=\"page-properties\"").count(), 1);
    assert!(properties(&source).contains("<dt>tags</dt><dd><a class=\"page-ref\" href="));
    assert!(target.contains("<h2>1 Linked Reference</h2>"));
}

#[test]
fn defaults_keep_sequence_and_label_property_source_links_honestly() {
    let f = Fixture::new("{}");
    f.page("Visible/One", "next:: [[Visible/Two]]\n- One\n");
    f.page("Visible/Two", "- Two\n");
    f.publish();
    let one = f.html("Visible/One");
    assert!(properties(&one).is_empty());
    assert!(!one.contains("rel=\"lsg-properties\""));
    assert!(!one.contains("data-lsg-properties-start"));
    assert!(f.html("Visible/One").contains("class=\"page-sequence\""));
    assert!(backlinks(&f, "Visible/Two").contains("Page reference"));
    assert!(!backlinks(&f, "Visible/Two").contains("#page-properties"));
}

#[test]
fn disclosure_sequence_overrides_last_values_and_missing_targets_work_generically() {
    let f = Fixture::new(
        "{:publishing/page-properties? true :publishing/page-properties-collapsed? false :publishing/page-sequence? false}",
    );
    f.page("Visible/One","custom:: old\ncustom:: newest\nprev:: [[Visible/Missing]]\nnext:: [[Visible/One]]\n- One\n");
    f.publish();
    let html = f.html("Visible/One");
    let props = properties(&html);
    assert!(props.contains("<details open>"));
    assert!(props.contains("newest"));
    assert!(!props.contains("old"));
    assert!(!props.contains("<dt>prev"));
    assert!(!props.contains("<dt>next"));
    assert!(!html.contains("class=\"page-sequence\""));
}

#[test]
fn properties_controller_is_available_on_empty_pages_and_restores_before_content() {
    let f = Fixture::new(
        "{:publishing/page-properties? true :publishing/page-properties-collapsed? false}",
    );
    f.page("Visible/Empty", "- Only content\n");
    f.page("Visible/Properties", "rating:: 4\n- Content\n");
    f.publish();
    for name in ["Visible/Empty", "Visible/Properties", "Visible"] {
        let html = f.html(name);
        let start = html.find("data-lsg-properties-start").unwrap();
        assert!(start < html.find("<body>").unwrap());
        let route = html
            .split("rel=\"lsg-properties\" href=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert!(route.starts_with("lsg-properties-"));
        assert!(route.ends_with(".mjs"));
        assert!(f.0.join("site").join(route).is_file());
    }
    let html = f.html("Visible/Properties");
    let props = properties(&html);
    assert!(
        props
            .find("window.logseqGardenerInitProperties?.()")
            .unwrap()
            < props.find("<summary").unwrap()
    );
    assert!(props.contains("<details open>"));
}

/// Logseq 0.10.15 hides a page property only when its key is in `hidden-built-in-properties`,
/// in `:block-hidden-properties`, or is `title`, `filters` or `icon`. Every other row shows,
/// and each `alias` value is a link to the page under the name the author wrote.
#[test]
fn page_properties_show_every_key_logseq_shows() {
    let f = Fixture::new("{:publishing/page-properties? true :block-hidden-properties #{:secret}}");
    f.page("Visible/Other", "- Other\n");
    f.page(
        "Visible/Aliased",
        "title:: Visible/Aliased\nalias:: [[Second Name]], Third Name\npublic:: true\nfilters:: {\"visible/other\" true}\nicon:: 🎯\nsearch-exclude:: true\ncustom_id:: 7\nlogseq-proxy-source:: plain text\nfile:: notes\nsecret:: shh\nid:: 6a3f6744-5403-429d-ad4a-4391e01224ea\ncollapsed:: true\nhl-page:: 3\nlogseq.order-list-type:: number\ncard-repeats:: 2\ntags:: Visible/Other\n- Body\n",
    );
    f.publish();
    let html = f.html("Visible/Aliased");
    let props = properties(&html);
    let own = route("Visible/Aliased");
    assert!(
        props.contains(&format!(
            "<dt>alias</dt><dd><a class=\"page-ref\" href=\"{own}\">Second Name</a>, <a class=\"page-ref\" href=\"{own}\">Third Name</a></dd>"
        )),
        "{props}"
    );
    for row in [
        "<dt>public</dt><dd>true</dd>",
        "<dt>search-exclude</dt><dd>true</dd>",
        "<dt>custom_id</dt><dd>7</dd>",
        "<dt>logseq-proxy-source</dt><dd>plain text</dd>",
        "<dt>file</dt><dd>notes</dd>",
        "<dt>tags</dt>",
    ] {
        assert!(props.contains(row), "{row} missing from {props}");
    }
    for key in [
        "title",
        "filters",
        "icon",
        "secret",
        "id",
        "collapsed",
        "hl-page",
        "logseq.order-list-type",
        "card-repeats",
    ] {
        assert!(
            !props.contains(&format!("<dt>{key}</dt>")),
            "{key} shown in {props}"
        );
    }
    assert!(props.find("<dt>alias").unwrap() < props.find("<dt>public").unwrap());
    // An alias names the page itself, which gains no linked reference from it.
    assert!(!html.contains("data-refs=\"linked\""));
}

#[test]
fn page_property_rows_show_names_of_pages_with_no_file() {
    let f = Fixture::new("{:publishing/page-properties? true}");
    f.page("Visible/Target", "- Target\n");
    f.page(
        "Visible/Private",
        "public:: false\nalias:: Private Alias\n- Hidden\n",
    );
    f.page("Visible/Excluded/Page", "- Excluded\n");
    f.page(
        "Visible/Source",
        "tags:: [[No File]]\nsee-also:: [[Other Page]]\nfoo:: bar\nmixed:: [[Visible/Target]], [[No File]]\nwithheld:: [[Visible/Private]]\nwithheld-alias:: [[Private Alias]]\nexcluded:: [[Visible/Excluded/Page]]\n- body\n",
    );
    f.publish();
    let html = f.html("Visible/Source");
    let props = properties(&html);
    // A name with no file links to its reference-only page.
    let link = |name: &str| format!("<a class=\"page-ref\" href=\"{}\">{name}</a>", route(name));
    for row in [
        format!("<dt>tags</dt><dd>{}</dd>", link("No File")),
        format!("<dt>see-also</dt><dd>{}</dd>", link("Other Page")),
        "<dt>foo</dt><dd>bar</dd>".to_owned(),
        format!(
            "<dt>mixed</dt><dd>{}, {}</dd>",
            link("Visible/Target"),
            link("No File")
        ),
    ] {
        assert!(props.contains(&row), "{row} missing from {props}");
    }
    assert!(props.find("<dt>tags").unwrap() < props.find("<dt>see-also").unwrap());
    // A name of a withheld or excluded page keeps its whole row out, as before.
    for text in [
        "<dt>withheld",
        "<dt>excluded",
        "Visible/Private",
        "Private Alias",
        "Visible/Excluded",
    ] {
        assert!(!html.contains(text), "{text} in {props}");
    }
}

/// Logseq 0.10.15 lists in the `alias` row the page's own aliases and the pages that name
/// it as their alias. An alias that is also another page's title opens that page.
#[test]
fn alias_row_lists_every_alias_as_logseq_does() {
    let f = Fixture::new("{:publishing/page-properties? true}");
    f.page(
        "Visible/Garden",
        "alias:: [[Visible/Digital Garden]], [[Zettelkasten]]\n- Garden\n",
    );
    f.page("Visible/Digital Garden", "-\n");
    f.page(
        "Visible/Datascript",
        "alias:: [[Visible/Query/Datascript]]\n- DataScript\n",
    );
    f.page("Visible/Query/Datascript", "-\n");
    f.page("Visible/Source", "alias:: [[Visible/Target]]\n- Source\n");
    f.page(
        "Visible/Target",
        "alias:: [[Other Name]]\ntype:: note\n- Target\n",
    );
    f.page(
        "Visible/Private",
        "public:: false\nalias:: [[Visible/Target]]\n- Hidden\n",
    );
    f.publish();
    let link =
        |route: String, name: &str| format!("<a class=\"page-ref\" href=\"{route}\">{name}</a>");
    let rows = [
        (
            "Visible/Garden",
            format!(
                "<dt>alias</dt><dd>{}, {}</dd>",
                link(route("Visible/Digital Garden"), "Visible/Digital Garden"),
                link(route("Visible/Garden"), "Zettelkasten")
            ),
        ),
        (
            "Visible/Datascript",
            format!(
                "<dt>alias</dt><dd>{}</dd>",
                link(
                    route("Visible/Query/Datascript"),
                    "Visible/Query/Datascript"
                )
            ),
        ),
        (
            "Visible/Source",
            format!(
                "<dt>alias</dt><dd>{}, {}</dd>",
                link(route("Visible/Target"), "Visible/Target"),
                link(route("Visible/Target"), "Other Name")
            ),
        ),
        (
            "Visible/Target",
            format!(
                "<dt>alias</dt><dd>{}, {}</dd>",
                link(route("Visible/Target"), "Other Name"),
                link(route("Visible/Source"), "Visible/Source")
            ),
        ),
    ];
    for (title, row) in rows {
        let html = f.html(title);
        assert!(
            properties(&html).contains(&row),
            "{row} missing from {}",
            properties(&html)
        );
    }
    // A withheld page that names the page as its alias adds no name.
    assert!(!f.html("Visible/Target").contains("Visible/Private"));
    // Only the page's own aliases are references: the source names the target.
    assert!(backlinks(&f, "Visible/Target").contains(&route("Visible/Source")));
    assert!(!f.html("Visible/Source").contains("data-refs=\"linked\""));
}

/// Logseq labels a page reference in a property value with the name as written, so a
/// reference through an alias reads as the alias. A name written as the lower-cased title of
/// the page it opens shows that title.
#[test]
fn property_links_keep_the_name_as_written() {
    let f = Fixture::new("{:publishing/page-properties? true}");
    f.page(
        "Visible/Garden/er",
        "alias:: [[Knowledge Gardener]]\n- Gardener\n",
    );
    f.page("Visible/Tag", "- Tag\n");
    // The links sit on a page outside `Visible/Garden`: a page that names its own namespace
    // parent in another spelling takes that spelling as its title. Logseq's first load reads
    // the page before the pages it links, so they keep their titles.
    f.page(
        "Visible/Doc",
        "tags:: visible/tag\nsee-also:: [[Knowledge Gardener]], [[knowledge gardener]], [[VISIBLE/garden/ER]], [[visible/garden/er]]\n- Garden\n",
    );
    f.publish();
    let html = f.html("Visible/Doc");
    let props = properties(&html);
    let gardener = |name: &str| {
        format!(
            "<a class=\"page-ref\" href=\"{}\">{name}</a>",
            route("Visible/Garden/er")
        )
    };
    for row in [
        format!(
            "<dt>see-also</dt><dd>{}, {}, {}, {}</dd>",
            gardener("Knowledge Gardener"),
            gardener("knowledge gardener"),
            gardener("VISIBLE/garden/ER"),
            gardener("Visible/Garden/er")
        ),
        format!(
            "<dt>tags</dt><dd><a class=\"page-ref\" href=\"{}\">Visible/Tag</a></dd>",
            route("Visible/Tag")
        ),
    ] {
        assert!(props.contains(&row), "{row} missing from {props}");
    }
    // The links still count as references to the page they open.
    assert!(backlinks(&f, "Visible/Garden/er").contains(&route("Visible/Doc")));
}

#[test]
fn a_block_whose_property_name_logseq_rejects_shows_logseq_warning() {
    let f = Fixture::new("{}");
    // Logseq reads `` `logseq-entity `` as a property name, rejects it, and shows the block
    // with no text and a warning that names it.
    f.page(
        "Visible/Asset",
        "- # Frontmatter and body\n\t- `Logseq_Entity:: [[Visible/Asset]]` identifies a local asset.\n\t- kind:: note\n",
    );
    f.publish();
    let html = f.html("Visible/Asset");
    let warning = "<div class=\"invalid-properties mb-2\"><div title=\"Invalid properties\" class=\"warning\">Invalid property names: <button class=\"p-1 mr-2\">`logseq-entity</button></div><code>Property name begins with a non-numeric character and can contain alphanumeric characters and . * + ! - _ ? $ % &amp; = &lt; &gt;. If -, + or . are the first character, the second character (if any) must be non-numeric.</code></div>";
    assert_eq!(html.matches(warning).count(), 1, "{html}");
    assert!(!html.contains("identifies a local asset"), "{html}");
}

/// The report's diagnostics for rejected property names, as `(file, message)`.
fn rejected_property_diagnostics(report: &SiteReport) -> Vec<(String, String)> {
    report
        .diagnostics
        .iter()
        .filter(|d| d.message.starts_with("Invalid property names: "))
        .map(|d| (d.source.display().to_string(), d.message.clone()))
        .collect()
}

#[test]
fn a_block_whose_property_name_logseq_rejects_is_reported() {
    let f = Fixture::new("{}");
    f.page(
        "Visible/Asset",
        "- `Logseq_Entity:: [[Visible/Asset]]` identifies a local asset.\n- kind:: note\n",
    );
    let report = f.publish();
    assert_eq!(
        rejected_property_diagnostics(&report),
        [(
            "pages/Visible___Asset.md".to_owned(),
            "Invalid property names: `logseq-entity".to_owned()
        )]
    );
}

#[test]
fn page_properties_with_two_rejected_names_are_reported_once() {
    let f = Fixture::new("{}");
    f.page(
        "Visible/Note",
        "`owner_name:: x\n`Kind:: y\nkind:: note\n\n- first block\n",
    );
    let report = f.publish();
    assert_eq!(
        rejected_property_diagnostics(&report),
        [(
            "pages/Visible___Note.md".to_owned(),
            "Invalid property names: `owner-name, `kind".to_owned()
        )]
    );
}

#[test]
fn an_embedded_block_reports_rejected_property_names_under_its_own_file() {
    let f = Fixture::new("{}");
    f.page(
        "Visible/Asset",
        "- `logseq-entity:: [[Visible/Asset]]` identifies a local asset.\n",
    );
    f.page("Visible/Hub", "- {{embed [[Visible/Asset]]}}\n");
    let report = f.publish();
    // The embed shows the warning, and the report names only the file that holds the block.
    assert!(
        f.html("Visible/Hub")
            .contains("<div class=\"invalid-properties mb-2\">")
    );
    assert_eq!(
        rejected_property_diagnostics(&report),
        [(
            "pages/Visible___Asset.md".to_owned(),
            "Invalid property names: `logseq-entity".to_owned()
        )]
    );
}

#[test]
fn a_page_property_name_logseq_rejects_shows_logseq_warning_once() {
    let f = Fixture::new("{}");
    // A name that repeats, in another letter case or with an underscore, is listed once.
    f.page(
        "Visible/Note",
        "`Owner_Name:: [[Visible/Asset]]\n`owner-name:: x\nkind:: note\n\n- first block\n\t- kind:: note\n",
    );
    f.publish();
    let html = f.html("Visible/Note");
    assert_eq!(
        html.matches("<div class=\"invalid-properties mb-2\">")
            .count(),
        1,
        "{html}"
    );
    assert!(
        html.contains(
            "Invalid property names: <button class=\"p-1 mr-2\">`owner-name</button></div>"
        ),
        "{html}"
    );
}
