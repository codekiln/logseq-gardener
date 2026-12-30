use logseq_gardener_sdk::{
    journals::JournalDate,
    page_titles::FilenameFormat,
    publishing::NamespaceSelection,
    site::{SiteOptions, SiteReport, publish_site_with_options},
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-queries-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("garden/pages")).unwrap();
        fs::create_dir_all(root.join("garden/journals")).unwrap();
        Self(root)
    }
    fn write(&self, path: &str, text: &str) {
        let path = self.0.join("garden").join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn publish(&self) -> SiteReport {
        publish_site_with_options(
            self.0.join("garden"),
            self.0.join("site"),
            FilenameFormat::TripleLowbar,
            &NamespaceSelection::new(&["Notes"], &[]).unwrap(),
            &SiteOptions {
                journals: true,
                build_date: JournalDate::new(2026, 10, 27),
                ..SiteOptions::default()
            },
        )
        .unwrap()
    }
    fn route(title: &str) -> String {
        let hash = title
            .as_bytes()
            .iter()
            .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
                (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
            });
        format!("p-{hash:016x}")
    }
    fn html(&self, title: &str) -> String {
        fs::read_to_string(self.0.join(format!("site/{}.html", Self::route(title)))).unwrap()
    }
    fn file(&self, route: &str) -> String {
        fs::read_to_string(self.0.join("site").join(route)).unwrap()
    }
    fn fragments(&self, title: &str) -> Vec<String> {
        let stem = format!("{}-q", Self::route(title));
        let mut names: Vec<_> = fs::read_dir(self.0.join("site/_refs"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(&stem))
            .collect();
        names.sort();
        names
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn garden() -> Fixture {
    let fixture = Fixture::new();
    fixture.write(
        "pages/Notes___tmux.md",
        "alias:: terminal multiplexer\ntags:: [[Notes/Tool]]\n\n- tmux splits panes\n",
    );
    fixture.write(
        "pages/Notes___yazi.md",
        "tags:: [[Notes/Tool]]\nkind:: file manager\n\n- TODO try [[Notes/tmux]] with yazi\n\t- child names [[Notes/tmux]] again\n- yazi is a lightweight database of files\n",
    );
    fixture.write("pages/Notes___Tool.md", "- Tools I use\n");
    fixture.write("pages/Notes___Plain.md", "- No query on this page\n");
    fixture.write(
        "journals/2026_10_20.md",
        "- DOING read about [[Notes/tmux]]\n",
    );
    fixture.write("journals/2026_08_01.md", "- old note on [[Notes/tmux]]\n");
    fixture
}

#[test]
fn simple_query_shows_header_clause_row_and_groups() {
    let fixture = garden();
    fixture.write(
        "pages/Notes___Queries.md",
        "- Tools\n\t- {{query (and [[Notes/tmux]] (not [[Notes/Plain]]))}}\n",
    );
    let report = fixture.publish();
    let html = fixture.html("Notes/Queries");
    assert!(html.contains("<div class=\"custom-query\" data-lsg-query=\"q1\">"));
    assert!(html.contains("Live query</div>"));
    // tmux's properties and its block, the task on yazi, and the two journals.
    assert!(html.contains("<span class=\"results-count\">5 results</span>"));
    assert!(html.contains(
        "<div class=\"query-builder\">( AND [[Notes/tmux]] ( NOT [[Notes/Plain]] ) )</div>"
    ));
    // Journals first, newest first, then pages by name.
    let order: Vec<_> = [
        "Oct 20th, 2026",
        "Aug 1st, 2026",
        "Notes/tmux",
        "Notes/yazi",
    ]
    .iter()
    .map(|title| html.find(&format!(">{title}</a></summary>")).expect(title))
    .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
    let groups = html.matches("class=\"custom-query-page-result\"").count();
    assert_eq!(groups, 4);
    // The child of the task repeats the reference, but its parent is already a result: it
    // shows once, under the task.
    assert_eq!(html.matches("child names").count(), 1);
    assert!(html.contains("<link rel=\"stylesheet\" href=\"lsg-queries.css\">"));
    assert!(!html.contains("{{query"));
    assert!(fixture.file("lsg-queries.js").len() <= 2000);
    // A table view for the toggle, fetched from a fragment.
    let alt = fixture
        .fragments("Notes/Queries")
        .into_iter()
        .find(|name| name.contains("-alt-"))
        .unwrap();
    assert!(html.contains(&format!("data-alt=\"_refs/{alt}\"")));
    assert!(
        fixture
            .file(&format!("_refs/{alt}"))
            .contains("<table class=\"table-auto query-table\">")
    );
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|d| d.source.ends_with("Notes___Queries.md")),
        "{:?}",
        report.diagnostics
    );
    // Pages without a query are unchanged by this feature.
    let plain = fixture.html("Notes/Plain");
    assert!(!plain.contains("lsg-queries"));
}

#[test]
fn page_queries_render_tables_and_chosen_columns() {
    let fixture = garden();
    fixture.write(
        "pages/Notes___Queries.md",
        "- {{query (page-tags [[Notes/Tool]])}}\n- {{query (page-tags [[Notes/Tool]])}}\n  query-properties:: [:page :kind]\n  query-sort-by:: page\n  query-sort-desc:: false\n",
    );
    fixture.publish();
    let html = fixture.html("Notes/Queries");
    assert_eq!(html.matches("Live query for pages").count(), 2);
    assert_eq!(html.matches("2 results").count(), 2);
    assert!(!html.contains("lsg-query-view"));
    let second = &html[html.rfind("data-lsg-query=\"q2\"").unwrap()..];
    assert!(second.contains("<thead><tr><th aria-sort=\"ascending\"><button type=\"button\" class=\"sort\">page</button></th><th><button type=\"button\" class=\"sort\">kind</button></th></tr></thead>"));
    let tmux = second.find(">Notes/tmux</a>").unwrap();
    let yazi = second.find(">Notes/yazi</a>").unwrap();
    assert!(tmux < yazi);
    assert!(second.contains("<td>file manager</td>"));
}

#[test]
fn relative_dates_text_tasks_and_empty_results() {
    let fixture = garden();
    fixture.write(
        "pages/Notes___Queries.md",
        "- {{query (between -30d today)}}\n- {{query \"lightweight database\"}}\n- {{query (task TODO DOING)}}\n- {{query [[Notes/Missing]]}}\n- {{query }}\n",
    );
    fixture.publish();
    let html = fixture.html("Notes/Queries");
    let boxes: Vec<_> = html.split("data-lsg-query=").skip(1).collect();
    assert_eq!(boxes.len(), 5);
    assert!(boxes[0].contains("1 result<"), "{}", boxes[0]);
    assert!(boxes[0].contains("between: -30d ~ today"));
    assert!(boxes[1].contains("1 result<"));
    assert!(boxes[2].contains("2 results"));
    assert!(boxes[3].contains("<div class=\"lsg-query-empty\">No matched result</div>"));
    assert!(boxes[3].contains("<span class=\"results-count\"></span>"));
    // A blank query shows its header and nothing else.
    assert!(!boxes[4].contains("No matched result"));
    assert!(boxes[4].contains("<div class=\"custom-query-results\"></div>"));
}

#[test]
fn advanced_queries_titles_collapse_and_errors() {
    let fixture = garden();
    fixture.write(
        "pages/Notes___Queries.md",
        concat!(
            "- #+BEGIN_QUERY\n  {:title [:h3 \"Blocks that mention tmux\"]\n   :query [[Notes/tmux]]\n   :collapsed? true}\n  #+END_QUERY\n",
            "- #+BEGIN_QUERY\n  {:title \"Open tasks\" :query [:find (pull ?b [*]) :where [?b :block/marker \"TODO\"]]}\n  #+END_QUERY\n",
            "- #+BEGIN_QUERY\n  {:title \"Broken\" :query (and [[Notes/tmux]]}\n  #+END_QUERY\n",
            "- {{query (and [[Notes/tmux]] \"x\"}}\n",
            "- {{query (between created-at -7d today)}}\n",
            "- #+BEGIN_QUERY\n  {:title \"Target\" :query [[Notes/Query Target]]}\n  #+END_QUERY\n",
        ),
    );
    fixture.write("pages/Notes___Query Target.md", "- target text\n");
    let report = fixture.publish();
    let html = fixture.html("Notes/Queries");
    // Collapsed: title, no count until opened, results only in fragments.
    assert!(html.contains("<details class=\"custom-query lsg-query-collapsed\" data-lsg-query=\"q1\" data-count=\"5 results\"><summary class=\"th\"><div class=\"title\"><div class=\"custom-query-title\"><h3>Blocks that mention tmux</h3></div></div><div class=\"flex\"><span class=\"results-count\"></span>"));
    assert!(!html.contains("tmux splits panes"));
    let first = fixture
        .fragments("Notes/Queries")
        .into_iter()
        .find(|name| name.contains("-q1-1"))
        .unwrap();
    assert!(
        fixture
            .file(&format!("_refs/{first}"))
            .contains("tmux splits panes")
    );
    assert!(html.contains("<div class=\"custom-query-title\">Open tasks</div>"));
    assert!(html.contains("<div class=\"warning my-1\">Query failed:<p>the published site does not support the query form (:block/marker)</p>"));
    assert!(html.contains("<h5>Invalid query:</h5>"));
    assert!(html.contains(
        "<h5>Query Error:</h5><pre><code>(and [[Notes/tmux]] &quot;x&quot;</code></pre>"
    ));
    // Logseq 0.10.15 runs `(between created-at …)` and matches no block.
    assert!(!html.contains("the query form (between created-at)"));
    let messages: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.source.ends_with("Notes___Queries.md"))
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(messages.len(), 3, "{messages:?}");
    assert!(messages.iter().all(|m| m.contains("(line ")));
    // A page named only inside an advanced query has no linked references from it.
    assert!(
        !fixture
            .html("Notes/Query Target")
            .contains("Linked Reference")
    );
}

#[test]
fn large_results_keep_the_rest_in_fragments() {
    let fixture = garden();
    let mut source = String::new();
    for page in 0..120 {
        let mut text = String::new();
        for block in 0..20 {
            text.push_str(&format!(
                "- block {block} on page {page} names [[Notes/tmux]] with some padding text {}\n",
                "lorem ipsum dolor sit amet ".repeat(4)
            ));
        }
        fixture.write(&format!("pages/Notes___Many {page:03}.md"), &text);
    }
    source.push_str("- {{query [[Notes/tmux]]}}\n");
    fixture.write("pages/Notes___Queries.md", &source);
    fixture.publish();
    let html = fixture.html("Notes/Queries");
    assert!(html.contains("2405 results"));
    let fragments: Vec<_> = fixture
        .fragments("Notes/Queries")
        .into_iter()
        .filter(|name| !name.contains("-alt-"))
        .collect();
    assert!(!fragments.is_empty());
    let in_page = html
        .matches("names <span class=\"page-reference\">")
        .count();
    assert!(in_page > 0 && in_page < 2400, "{in_page}");
    assert!(html.contains(&format!("data-next=\"_refs/{}\"", fragments[0])));
    // Every block is in the page or a fragment, once.
    let mut all = html.clone();
    for name in &fragments {
        all.push_str(&fixture.file(&format!("_refs/{name}")));
    }
    // The 2,400 filler blocks and yazi's child, shown under its task.
    assert_eq!(
        all.matches("names <span class=\"page-reference\">").count(),
        2401
    );
}

#[test]
fn datalog_default_journal_queries_are_skipped_with_a_diagnostic() {
    let fixture = garden();
    fixture.write(
        "logseq/config.edn",
        "{:publishing/all-pages-public? true :default-queries {:journals [{:title \"NOW\" :query [:find (pull ?b [*]) :where [?b :block/marker ?m]]} {:title \"Tasks\" :query (task TODO DOING)}]}}",
    );
    fixture.write("journals/2026_10_27.md", "- today\n");
    let report = fixture.publish();
    let skipped = report
        .diagnostics
        .iter()
        .filter(|d| d.message.starts_with("Default journal query skipped"))
        .count();
    assert_eq!(skipped, 1);
    // The simple-language default query renders collapsed with its count under today's journal.
    let today = fixture.html("Oct 27th, 2026");
    assert!(today.contains(
        "<div class=\"lsg-default-queries\"><details class=\"custom-query lsg-query-collapsed\""
    ));
    assert!(today.contains("<span class=\"results-count\">2 results</span>"));
    assert!(fixture.file("index.html").contains("lsg-default-queries"));
}

/// Logseq 0.10.15 draws a query box wherever its block renders, linked references included:
/// `macro-cp` in `src/main/frontend/components/block.cljs` calls `macro-query-cp` with no
/// check for `:ref?`. The copied query runs as its own block, so its block stays out of its
/// results.
#[test]
fn a_query_in_a_linked_reference_renders_as_a_query_box() {
    let fixture = Fixture::new();
    fixture.write(
        "logseq/config.edn",
        "{:publishing/all-pages-public? true}\n",
    );
    fixture.write(
        "pages/A.md",
        "- see [[B]]\n\t- {{query (task TODO)}}\n\t- #+BEGIN_QUERY\n\t  {:title \"Open tasks\" :query (task TODO)}\n\t  #+END_QUERY\n- TODO write the report\n",
    );
    fixture.write("pages/B.md", "- b\n");
    fixture.write("pages/C.md", "- c\n");
    fixture.write("pages/D.md", "- mentions C\n\t- {{query (task TODO)}}\n");
    let report = publish_site_with_options(
        fixture.0.join("garden"),
        fixture.0.join("site"),
        FilenameFormat::TripleLowbar,
        &NamespaceSelection::new(&[], &[]).unwrap().including_all(),
        &SiteOptions {
            build_date: JournalDate::new(2026, 10, 27),
            ..SiteOptions::default()
        },
    )
    .unwrap();
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("Unsupported")),
        "{:?}",
        report.diagnostics
    );
    let section = |title: &str, kind: &str| {
        let path = fixture.0.join(format!(
            "site/_refs/{}-{kind}-1.html.gz",
            Fixture::route(title)
        ));
        let mut html = String::new();
        std::io::Read::read_to_string(
            &mut flate2::read::GzDecoder::new(fs::File::open(path).unwrap()),
            &mut html,
        )
        .unwrap();
        html
    };
    let linked = section("B", "linked");
    assert!(!linked.contains("{{query"), "{linked}");
    assert!(!linked.contains("BEGIN_QUERY"), "{linked}");
    assert_eq!(
        linked
            .matches("class=\"custom-query\" data-lsg-query")
            .count(),
        2,
        "{linked}"
    );
    assert!(linked.contains("Open tasks"), "{linked}");
    assert_eq!(linked.matches("write the report").count(), 2, "{linked}");
    // The query boxes load with the references, so their file links the query script and
    // styles, and the page's head stays the same whichever blocks its references list.
    assert!(
        linked.starts_with(
            "<link rel=\"stylesheet\" href=\"lsg-queries.css\"><script defer src=\"lsg-queries.js\"></script>"
        ),
        "{linked}"
    );
    assert!(!fixture.html("B").contains("lsg-queries.js"));
    assert!(fixture.0.join("site/lsg-queries.js").exists());
    // An unlinked reference copies the block the same way.
    let unlinked = section("C", "unlinked");
    assert!(!unlinked.contains("{{query"), "{unlinked}");
    assert!(
        unlinked.contains("class=\"custom-query\" data-lsg-query"),
        "{unlinked}"
    );
}

/// Logseq 0.10.15 draws a query box inside an embed too: `macro-cp` in
/// `src/main/frontend/components/block.cljs` calls `macro-query-cp` with no check for
/// `:embed?`. The query runs as its own block on the embedded page, so that block's
/// `query-table:: true` shows the results as a table wherever the query is embedded.
#[test]
fn a_query_in_an_embed_renders_as_a_query_box() {
    let fixture = Fixture::new();
    fixture.write(
        "logseq/config.edn",
        "{:publishing/all-pages-public? true}\n",
    );
    fixture.write(
        "pages/A.md",
        "- Tasks\n  id:: 6512a1b2-0000-4000-8000-0000000000a1\n\t- {{query (task TODO)}}\n\t  query-table:: true\n- #+BEGIN_QUERY\n  {:title \"Open tasks\" :query (task TODO)}\n  #+END_QUERY\n- TODO write the report\n",
    );
    fixture.write(
        "pages/B.md",
        "- {{embed [[A]]}}\n- {{embed ((6512a1b2-0000-4000-8000-0000000000a1))}}\n",
    );
    // A query after an embed in the same block runs as that block.
    fixture.write(
        "pages/C.md",
        "- {{embed [[A]]}} {{query (task TODO)}}\n  query-table:: true\n",
    );
    let report = publish_site_with_options(
        fixture.0.join("garden"),
        fixture.0.join("site"),
        FilenameFormat::TripleLowbar,
        &NamespaceSelection::new(&[], &[]).unwrap().including_all(),
        &SiteOptions {
            build_date: JournalDate::new(2026, 10, 27),
            ..SiteOptions::default()
        },
    )
    .unwrap();
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("Unsupported")),
        "{:?}",
        report.diagnostics
    );
    let b = fixture.html("B");
    assert!(!b.contains("{{query"), "{b}");
    assert!(!b.contains("BEGIN_QUERY"), "{b}");
    // The page embed shows both of A's queries and the block embed shows the simple one.
    assert_eq!(
        b.matches("class=\"custom-query\" data-lsg-query").count(),
        3,
        "{b}"
    );
    assert!(b.contains("Open tasks"), "{b}");
    assert_eq!(
        b.matches("<table class=\"table-auto query-table\">")
            .count(),
        2,
        "{b}"
    );
    assert!(b.contains("write the report"), "{b}");
    assert!(b.contains("<script defer src=\"lsg-queries.js\"></script>"));
    // An embed shows the box of the embedded page, numbered as on that page.
    let a = fixture.html("A");
    for id in ["q1", "q2"] {
        let id = format!("data-lsg-query=\"{id}\"");
        assert!(a.contains(&id) && b.contains(&id), "{id}");
    }
    let c = fixture.html("C");
    assert_eq!(
        c.matches("<table class=\"table-auto query-table\">")
            .count(),
        2,
        "{c}"
    );
}

/// Logseq 0.10.15 shows a deck in a query's results as a deck, and a query there as a code
/// line: `{{query …}}` with the query's text, or `{{query hidden}}` for an advanced query
/// in an advanced query's results.
#[test]
fn a_deck_or_a_query_in_query_results_renders_as_logseq_shows_it() {
    let fixture = Fixture::new();
    fixture.write(
        "logseq/config.edn",
        "{:publishing/all-pages-public? true}\n",
    );
    fixture.write("pages/A.md", "- {{cards [[A]]}} #deck\n- q? #card\n\t- a\n");
    fixture.write("pages/B.md", "- {{query [[deck]]}}\n");
    fixture.write("pages/T.md", "- {{query [[deck]]}}\n  query-table:: true\n");
    fixture.write(
        "pages/N.md",
        "- holds [[nested]]\n\t- {{query (task TODO)}}\n\t- #+BEGIN_QUERY\n\t  {:title \"Open\"\n\t   :query [:find (pull ?b [*])\n\t           :where [?b :block/marker \"TODO\"]]}\n\t  #+END_QUERY\n\t- #+BEGIN_QUERY\n\t  {:title \"Broken\"\n\t  #+END_QUERY\n- TODO write the report\n",
    );
    fixture.write("pages/S.md", "- {{query [[nested]]}}\n");
    fixture.write(
        "pages/V.md",
        "- #+BEGIN_QUERY\n  {:title \"Nested\" :query [[nested]]}\n  #+END_QUERY\n",
    );
    let report = publish_site_with_options(
        fixture.0.join("garden"),
        fixture.0.join("site"),
        FilenameFormat::TripleLowbar,
        &NamespaceSelection::new(&[], &[]).unwrap().including_all(),
        &SiteOptions {
            build_date: JournalDate::new(2026, 10, 27),
            ..SiteOptions::default()
        },
    )
    .unwrap();
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("Unsupported")),
        "{:?}",
        report.diagnostics
    );
    let deck = fixture.html("B");
    assert!(deck.contains("class=\"cards-review\""), "{deck}");
    assert!(!deck.contains("{{cards"), "{deck}");
    assert!(deck.contains("lsg-flashcards-widget.css"), "{deck}");
    // A table's list view loads from a fragment file, which links the deck's styles
    // where `lsg-queries.js` moves them into the page.
    let list = fixture
        .fragments("T")
        .into_iter()
        .find(|name| name.contains("-alt-"))
        .map(|name| fixture.file(&format!("_refs/{name}")))
        .unwrap();
    assert!(
        list.contains(
            "<div class=\"query-fragment\"><link rel=\"stylesheet\" href=\"lsg-flashcards-widget.css\">"
        ),
        "{list}"
    );
    assert!(list.contains("class=\"cards-review\""), "{list}");
    let simple = fixture.html("S");
    assert_eq!(
        simple
            .matches("class=\"custom-query\" data-lsg-query")
            .count(),
        1,
        "{simple}"
    );
    assert!(
        simple.contains("<code>{{query (task TODO)}}</code>"),
        "{simple}"
    );
    assert!(
        simple.contains(
            "<code>{{query [:find (pull ?b [*]) :where [?b :block/marker &quot;TODO&quot;]]}}</code>"
        ),
        "{simple}"
    );
    // Logseq reads the map first, so a map it cannot read shows as an invalid query.
    assert!(simple.contains("<h5>Invalid query:</h5>"), "{simple}");
    let advanced = fixture.html("V");
    assert_eq!(
        advanced
            .matches("class=\"custom-query\" data-lsg-query")
            .count(),
        1,
        "{advanced}"
    );
    assert!(
        advanced.contains("<code>{{query (task TODO)}}</code>"),
        "{advanced}"
    );
    assert!(
        advanced.contains("<code>{{query hidden}}</code>"),
        "{advanced}"
    );
    assert!(!advanced.contains("write the report"), "{advanced}");
}
