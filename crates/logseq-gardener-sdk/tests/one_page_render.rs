//! `PreviewSite::render_text` renders one prepared page from new text, byte for byte as a
//! fresh preparation of the garden with that text serves it, or says why the garden must be
//! prepared again.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use logseq_gardener_sdk::journals::JournalDate;
use logseq_gardener_sdk::page_titles::FilenameFormat;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::search::SearchOptions;
use logseq_gardener_sdk::site::{
    PageUrls, PrepareAgain, PreviewSite, RoutePage, SiteOptions, preview_site,
};

static NEXT_GARDEN: AtomicUsize = AtomicUsize::new(0);

const BLOCK_ID: &str = "6750a1b2-0000-4000-8000-000000000001";

/// A small garden in its own folder, removed when the test ends, whether its preview builds
/// search, which anchors every block, whether its pages load the live view's plugin host, and
/// whether a program using the SDK adds a build plugin of its own, and the build date, which is
/// today when it is `None`.
struct Garden(PathBuf, bool, bool, bool, Option<JournalDate>);

impl Garden {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "lsg-one-page-{}-{}",
            std::process::id(),
            NEXT_GARDEN.fetch_add(1, Ordering::Relaxed)
        ));
        let garden = Self(path, true, false, false, None);
        garden.write(
            "logseq/config.edn",
            "{:file/name-format :triple-lowbar :publishing/all-pages-public? true}\n",
        );
        garden.write(
            "pages/Apple.md",
            &format!(
                "- Apple is a fruit\n- It grows on trees\n  - see [[Banana]] too\n- A block with an id\n  id:: {BLOCK_ID}\n- Its own block: (({BLOCK_ID}))\n"
            ),
        );
        garden.write("pages/Banana.md", "- Banana goes with [[Apple]]\n- Tasty\n");
        garden.write("pages/Recipes.md", "- Pie uses [[Apple]]\n  - and sugar\n");
        garden.write("pages/Fruit___Citrus.md", "- Lemons\n");
        garden.write("journals/2026_12_28.md", "- Ate an [[Apple]]\n- Walked\n");
        garden
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    /// Prepare the garden as `lsg preview` does and hand the prepared site to `serve`.
    fn prepare<T>(&self, serve: impl FnOnce(&mut PreviewSite<'_>) -> T) -> T {
        let selection = NamespaceSelection::new(&[], &[]).unwrap().including_all();
        let options = SiteOptions {
            journals: true,
            page_urls: PageUrls::Readable,
            every_page: true,
            search: self.1.then(SearchOptions::default),
            live_host: self.2.then(|| "/_lsg/live/host.mjs".to_owned()),
            build_date: self.4,
            ..SiteOptions::default()
        };
        let mut options = options;
        if self.3 {
            options.build_plugins.push(Silent);
        }
        let mut serve = Some(serve);
        let mut answer = None;
        preview_site(
            &self.0,
            FilenameFormat::TripleLowbar,
            &selection,
            &options,
            &mut |site| answer = Some((serve.take().unwrap())(site)),
        )
        .unwrap();
        answer.unwrap()
    }

    /// The page `get` serves for `source` from a fresh preparation.
    fn served(&self, source: &str) -> String {
        self.prepare(|site| {
            let route = site.route(Path::new(source)).unwrap().to_owned();
            String::from_utf8(site.get(&route).unwrap()).unwrap()
        })
    }

    fn render_text(&self, source: &str, text: &str) -> Result<String, PrepareAgain> {
        self.render_text_with(source, text, &[])
    }

    fn render_text_with(
        &self,
        source: &str,
        text: &str,
        unsaved: &[(&str, &str)],
    ) -> Result<String, PrepareAgain> {
        let unsaved: Vec<(&Path, &str)> = unsaved
            .iter()
            .map(|(path, text)| (Path::new(*path), *text))
            .collect();
        self.prepare(|site| site.render_text_with(Path::new(source), text, &unsaved))
            .map(|bytes| String::from_utf8(bytes).unwrap())
    }

    /// Render `source` from `text`, then write the text and prepare the garden again, and
    /// check that both give the same page.
    fn assert_matches_fresh(&self, source: &str, text: &str) {
        let fast = self.render_text(source, text).unwrap();
        self.write(source, text);
        assert_eq!(fast, self.served(source));
    }
}

/// A build plugin of a program using the SDK that contributes nothing.
struct Silent;

impl logseq_gardener_sdk::contributions::BuildPlugin for Silent {
    fn id(&self) -> &str {
        "silent"
    }
    fn contribute(
        &self,
        _view: &logseq_gardener_sdk::publication::PluginView<'_>,
    ) -> Result<Vec<logseq_gardener_sdk::contributions::Contribution>, String> {
        Ok(Vec::new())
    }
}

impl Drop for Garden {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn apple(edit: impl FnOnce(&str) -> String) -> String {
    edit(&format!(
        "- Apple is a fruit\n- It grows on trees\n  - see [[Banana]] too\n- A block with an id\n  id:: {BLOCK_ID}\n- Its own block: (({BLOCK_ID}))\n"
    ))
}

#[test]
fn typing_inside_a_block_matches_a_fresh_preparation() {
    let garden = Garden::new();
    let text = apple(|text| text.replace("is a fruit", "is a crisp fruit"));
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn new_blocks_move_the_pages_anchors_and_ids() {
    let garden = Garden::new();
    let text = apple(|text| {
        format!("- A new first block\n  - that links to [[Banana]]\n{text}- And a last one\n")
    });
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn without_search_the_anchors_linked_references_open_move_with_the_blocks() {
    let mut garden = Garden::new();
    garden.1 = false;
    let text = apple(|text| format!("- A new first block\n{text}"));
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn a_journal_matches_a_fresh_preparation() {
    let garden = Garden::new();
    garden.assert_matches_fresh(
        "journals/2026_12_28.md",
        "- Ate an [[Apple]] and a [[Banana]]\n- Walked\n  - far\n",
    );
}

#[test]
fn links_to_existing_pages_in_any_case_and_to_namespace_pages_render() {
    let garden = Garden::new();
    let text = apple(|text| format!("{text}- Like [[banana]] and [[Fruit]]\n"));
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn a_link_to_a_new_page_draws_as_a_fresh_preparation_draws_it() {
    // Logseq makes a page for a name as soon as a block writes it (issue #2443).
    let cases = [
        "- Not yet a page: [[Cherry]]\n",
        "- A tag: #Cherry\n",
        "- A block\n  kind:: [[Cherry]]\n",
        "- A block with a new property key\n  colour:: red\n",
        "- Under a parent with no file: [[Stone/Cherry]]\n",
        "- A journal with no file: [[Jan 2nd, 2027]]\n",
        "- Two spellings: [[cherry]] and [[Cherry]]\n",
        "- In a namespace that has a page: [[Fruit/Lime]]\n",
        "- Two new pages: [[Cherry]] and [[Date]]\n",
        "- A page other pages name: [[Fig]]\n",
    ];
    for added in cases {
        let garden = Garden::new();
        garden.write(
            "pages/Banana.md",
            "- Banana goes with [[Apple]] and [[Fig]]\n- Tasty\n",
        );
        let text = apple(|text| format!("{text}{added}"));
        garden.assert_matches_fresh("pages/Apple.md", &text);
    }
}

/// The routes of the reference fragments a page loads, such as `_refs/Cherry-linked-1.html`.
fn fragments(html: &str) -> Vec<String> {
    let mut found: Vec<String> = html
        .match_indices("_refs/")
        .map(|(start, _)| {
            let rest = &html[start..];
            let end = rest.find(['"', '\'', ' ', ')']).unwrap_or(rest.len());
            rest[..end].to_owned()
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The new page at `route` that `text` gives, with its fragments, from `render_new_page` on
/// the prepared garden and from a fresh preparation with the text written, which must match.
fn assert_new_page_matches_fresh(
    garden: &Garden,
    source: &str,
    text: &str,
    route: &str,
    title: &str,
) {
    let (fast_title, fast, fast_files) = garden.prepare(|site| {
        let (title, bytes) = site
            .render_new_page(Path::new(source), text, &[], route)
            .unwrap_or_else(|| panic!("no new page at {route}"));
        let html = String::from_utf8(bytes).unwrap();
        let files: Vec<Vec<u8>> = fragments(&html)
            .iter()
            .map(|file| site.get(file).unwrap_or_else(|| panic!("no {file}")))
            .collect();
        (title, html, files)
    });
    assert_eq!(fast_title, title);
    garden.write(source, text);
    let (fresh, fresh_files) = garden.prepare(|site| {
        assert_eq!(site.page(route), Some(RoutePage::Title(title)));
        let html = String::from_utf8(site.get(route).unwrap()).unwrap();
        let files: Vec<Vec<u8>> = fragments(&html)
            .iter()
            .map(|file| site.get(file).unwrap())
            .collect();
        (html, files)
    });
    assert_eq!(fast, fresh, "{route}");
    assert_eq!(fast_files, fresh_files, "{route}");
}

#[test]
fn a_new_links_page_draws_as_a_fresh_preparation_draws_it() {
    // Logseq opens a page as soon as a block names it (issue #2452).
    let cases: [(&str, &[(&str, &str)]); 6] = [
        (
            "- plant a [[Cherry]] tree\n  - under the sun\n",
            &[("Cherry/", "Cherry")],
        ),
        ("- A tag: #Cherry\n", &[("Cherry/", "Cherry")]),
        ("- A block\n  kind:: [[Cherry]]\n", &[("Cherry/", "Cherry")]),
        (
            "- Under a parent with no file: [[Stone/Cherry]]\n",
            &[("Stone/Cherry/", "Stone/Cherry"), ("Stone/", "Stone")],
        ),
        (
            "- Two new pages: [[Cherry]] and [[Date]]\n",
            &[("Date/", "Date")],
        ),
        (
            "- A new page and one under it: [[Cherry]] and [[Cherry/Pit]]\n",
            &[("Cherry/", "Cherry"), ("Cherry/Pit/", "Cherry/Pit")],
        ),
    ];
    for (added, pages) in cases {
        for (route, title) in pages {
            let garden = Garden::new();
            // A plain mention elsewhere lists in the new page's unlinked references.
            garden.write(
                "pages/Banana.md",
                "- Banana goes with [[Apple]]\n- A cherry pie\n",
            );
            let text = apple(|text| format!("{text}{added}"));
            assert_new_page_matches_fresh(&garden, "pages/Apple.md", &text, route, title);
        }
    }
}

#[test]
fn a_new_pages_references_show_the_new_text_of_the_blocks_they_reference() {
    // The block that names the new page shows a block the same text changes.
    for added in [
        format!("- [[Cherry]] see (({BLOCK_ID}))\n"),
        format!("- [[Cherry]] {{{{embed (({BLOCK_ID}))}}}}\n"),
    ] {
        let garden = Garden::new();
        let text = apple(|text| {
            format!(
                "{}{added}",
                text.replace("A block with an id", "A changed block")
            )
        });
        assert_new_page_matches_fresh(&garden, "pages/Apple.md", &text, "Cherry/", "Cherry");
    }
}

#[test]
fn a_new_journal_dates_page_draws_as_a_fresh_preparation_draws_it() {
    let garden = Garden::new();
    let text = apple(|text| format!("{text}- A journal with no file: [[Jan 2nd, 2027]]\n"));
    let route = garden.prepare(|site| {
        let (_, bytes) = site
            .render_new_page(Path::new("pages/Apple.md"), &text, &[], "")
            .map_or((String::new(), Vec::new()), |page| page);
        assert!(bytes.is_empty());
        let html = String::from_utf8(
            site.render_text(Path::new("pages/Apple.md"), &text)
                .unwrap(),
        )
        .unwrap();
        // The link's address, relative to the page's own folder.
        let at = html.find("Jan 2nd, 2027</a>").unwrap();
        let href = &html[..at].rsplit_once("href=\"").unwrap().1;
        href[..href.find('"').unwrap()]
            .trim_start_matches("../")
            .to_owned()
    });
    assert_new_page_matches_fresh(&garden, "pages/Apple.md", &text, &route, "Jan 2nd, 2027");
}

#[test]
fn a_route_the_new_text_does_not_give_answers_nothing() {
    let garden = Garden::new();
    let text = apple(|text| format!("{text}- [[Cherry]]\n"));
    let query = apple(|text| format!("{text}- [[Cherry]] {{{{query (task TODO)}}}}\n"));
    garden.prepare(|site| {
        let apple = Path::new("pages/Apple.md");
        assert_eq!(site.render_new_page(apple, &text, &[], "Plum/"), None);
        assert_eq!(
            site.render_new_page(apple, &apple_text(), &[], "Cherry/"),
            None
        );
        // A page the prepared site serves is not new.
        assert_eq!(site.render_new_page(apple, &text, &[], "Banana/"), None);
        // A text that waits for a save gives no new page.
        let waits = format!("alias:: Pomme\n{text}");
        assert_eq!(site.render_new_page(apple, &waits, &[], "Cherry/"), None);
        // A block of the new text with a query would show the old text's results.
        assert_eq!(site.render_new_page(apple, &query, &[], "Cherry/"), None);
        assert!(site.render_new_page(apple, &text, &[], "Cherry/").is_some());
    });
}

fn apple_text() -> String {
    apple(str::to_owned)
}

#[test]
fn a_link_to_a_new_page_draws_from_each_keystroke_of_its_name() {
    let garden = Garden::new();
    let typed = ["Ch", "Che", "Cher", "Stone/Cherry", "Cherry"];
    let fast = garden.prepare(|site| {
        typed
            .iter()
            .map(|name| {
                let text = apple(|text| format!("{text}- Typing [[{name}]]\n"));
                site.render_text(Path::new("pages/Apple.md"), &text)
                    .map(|bytes| String::from_utf8(bytes).unwrap())
                    .unwrap()
            })
            .next_back()
            .unwrap()
    });
    let text = apple(|text| format!("{text}- Typing [[Cherry]]\n"));
    garden.write("pages/Apple.md", &text);
    assert_eq!(fast, garden.served("pages/Apple.md"));
}

#[test]
fn a_new_name_that_could_change_another_page_waits_for_a_save() {
    let garden = Garden::new();
    garden.write("pages/Board.md", "- {{query (task TODO)}}\n");
    garden.write(
        "pages/Banana.md",
        "- Banana goes with [[Apple]] and [[Fig]]\n- Tasty\n",
    );
    let cases = [
        // The page `Fig` has no file, and this spelling could retitle it.
        ("pages/Apple.md", "- [[fig]]\n"),
        // The build writes `assets/` at the output root.
        ("pages/Apple.md", "- [[Assets]]\n"),
        // The folder `Fruit` would take another spelling.
        ("pages/Apple.md", "- [[fruit/Lime]]\n"),
        // A new page joins the page's own hierarchy.
        ("pages/Apple.md", "- [[Apple/Core]]\n"),
        // A query that lists pages may list the new page.
        ("pages/Board.md", "- [[Elderberry]]\n"),
    ];
    for (source, added) in cases {
        let text = if source == "pages/Apple.md" {
            apple(|text| format!("{text}{added}"))
        } else {
            format!("- {{{{query (namespace Stone)}}}}\n{added}")
        };
        assert_eq!(
            garden.render_text(source, &text),
            Err(PrepareAgain::PageNames),
            "{added}"
        );
    }
}

#[test]
fn the_prepared_site_keeps_serving_the_file() {
    let garden = Garden::new();
    let before = garden.served("pages/Apple.md");
    let after = garden.prepare(|site| {
        let edited = apple(|text| text.replace("is a fruit", "is a pome"));
        let fast = site
            .render_text(Path::new("pages/Apple.md"), &edited)
            .unwrap();
        assert!(String::from_utf8(fast).unwrap().contains("is a pome"));
        let route = site.route(Path::new("pages/Apple.md")).unwrap().to_owned();
        String::from_utf8(site.get(&route).unwrap()).unwrap()
    });
    assert_eq!(before, after);
}

#[test]
fn edits_that_change_what_other_pages_depend_on_need_a_new_preparation() {
    let garden = Garden::new();
    let cases = [
        (
            apple(|text| format!("{text}- Under its own title: [[Apple/Core]]\n")),
            PrepareAgain::PageNames,
        ),
        (
            apple(|text| format!("alias:: Pomme\n\n{text}")),
            PrepareAgain::PageProperties,
        ),
    ];
    for (text, reason) in cases {
        assert_eq!(garden.render_text("pages/Apple.md", &text), Err(reason));
    }
    assert_eq!(
        garden.render_text("pages/New.md", "- A new page\n"),
        Err(PrepareAgain::NotPrepared)
    );
}

#[test]
fn a_block_reference_from_a_page_the_references_leave_out_renders() {
    let garden = Garden::new();
    garden.write("pages/Quotes.md", &format!("- Quote: (({BLOCK_ID}))\n"));
    let text = apple(|text| text.replace("A block with an id", "A changed block"));
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn a_block_the_references_list_keeps_showing_an_unchanged_block() {
    let garden = Garden::new();
    garden.write(
        "pages/Quotes.md",
        &format!("- From [[Apple]]: (({BLOCK_ID}))\n"),
    );
    let text = apple(|text| text.replace("is a fruit", "is a pome"));
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn a_block_the_references_list_that_shows_the_changed_block_needs_a_new_preparation() {
    let garden = Garden::new();
    garden.write(
        "pages/Quotes.md",
        &format!("- From [[Apple]]: (({BLOCK_ID}))\n"),
    );
    let text = apple(|text| text.replace("A block with an id", "A changed block"));
    assert_eq!(
        garden.render_text("pages/Apple.md", &text),
        Err(PrepareAgain::Transcluded)
    );
}

#[test]
fn an_embed_of_the_page_in_its_references_needs_a_new_preparation() {
    let garden = Garden::new();
    garden.write("pages/Board.md", "- {{embed [[Apple]]}}\n");
    let text = apple(|text| text.replace("is a fruit", "is a pome"));
    assert_eq!(
        garden.render_text("pages/Apple.md", &text),
        Err(PrepareAgain::Transcluded)
    );
}

#[test]
fn a_later_file_that_respells_a_title_needs_a_new_preparation() {
    // Logseq's first load reads `Recipes.md` after `Apple.md` in the same batch, so its
    // spelling titles the page (issue #2062).
    let garden = Garden::new();
    assert_eq!(
        garden.render_text("pages/Recipes.md", "- Pie uses [[apple]]\n  - and sugar\n"),
        Err(PrepareAgain::PageNames)
    );
}

#[test]
fn reordering_how_the_page_names_itself_needs_a_new_preparation() {
    let garden = Garden::new();
    garden.write("pages/Pear.md", "- one [[pear]]\n- two [[PEAR]]\n");
    assert_eq!(
        garden.render_text("pages/Pear.md", "- two [[PEAR]]\n- one [[pear]]\n"),
        Err(PrepareAgain::PageNames)
    );
}

/// A garden whose pages load the live view's plugin host, with `plugins` turned on.
fn with_plugins(plugins: &str) -> Garden {
    let mut garden = Garden::new();
    garden.1 = false;
    garden.2 = true;
    garden.write(
        "logseq/config.edn",
        &format!(
            "{{:file/name-format :triple-lowbar :publishing/all-pages-public? true :lsg/plugins [{plugins}]}}\n"
        ),
    );
    garden
}

/// The page metadata in a page's head.
fn page_metadata(html: &str) -> serde_json::Value {
    let start = html.find(" data-lsg-page>").unwrap();
    let start = start + html[start..].find('>').unwrap() + 1;
    let end = start + html[start..].find("</script>").unwrap();
    serde_json::from_str(&html[start..end]).unwrap()
}

#[test]
fn typing_on_a_page_with_a_maturity_matches_a_fresh_preparation() {
    let garden = with_plugins(":page-maturity");
    garden.write("pages/Fruit.md", "maturity:: budding\n\n- Ripe\n- Sweet\n");
    let text = "maturity:: budding\n\n- Ripe now\n- Sweet\n";
    let fast = garden.render_text("pages/Fruit.md", text).unwrap();
    assert!(fast.contains("Ripe now"));
    assert_eq!(
        page_metadata(&fast)["plugins"]["page-maturity"]["stage"],
        "budding"
    );
    garden.assert_matches_fresh("pages/Fruit.md", text);
}

#[test]
fn an_outline_a_first_party_plugin_starts_to_serve_matches_a_fresh_preparation() {
    let garden = with_plugins(":podcast-episode");
    garden.write(
        "pages/Episode.md",
        "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]\n\n- # Pilot\n\t- notes\n",
    );
    let text = "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]\n\n- # Pilot\n\t- ![recording](https://example.com/pilot.mp3)\n\t- ### 00:01 Intro\n\t- ### 02:00 Main\n";
    let fast = garden.render_text("pages/Episode.md", text).unwrap();
    let chapters = &page_metadata(&fast)["plugins"]["podcast-episode"]["chapters"];
    assert_eq!(chapters.as_array().map(Vec::len), Some(2), "{chapters}");
    garden.assert_matches_fresh("pages/Episode.md", text);
}

#[test]
fn a_new_chapter_moves_the_episodes_anchors() {
    let garden = with_plugins(":podcast-episode");
    let old = "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]\n\n- # Pilot\n\t- ![recording](https://example.com/pilot.mp3)\n\t- ### 00:01 Intro\n";
    garden.write("pages/Episode.md", old);
    let text = old.replace("\t- ### 00:01", "\t- ### 00:00 Cold open\n\t- ### 00:01");
    garden.assert_matches_fresh("pages/Episode.md", &text);
}

#[test]
fn a_set_keeps_its_tracks_when_one_page_is_drawn() {
    let garden = with_plugins(":ableton-set");
    garden.write(
        "pages/Set.md",
        "logseq-entity:: [[Logseq/Entity/Ableton/Set]]\n\n- # Evening\n\t- {{embed [[Drums]]}}\n",
    );
    garden.write(
        "pages/Drums.md",
        "logseq-entity:: [[Logseq/Entity/Ableton/Track/Track]]\n\n- # Drums\n  type:: audio\n",
    );
    let text = "logseq-entity:: [[Logseq/Entity/Ableton/Set]]\n\n- # Evening\n\t- How it was wired.\n\t- {{embed [[Drums]]}}\n";
    let fast = garden.render_text("pages/Set.md", text).unwrap();
    let tracks = &page_metadata(&fast)["plugins"]["ableton-set"]["tracks"];
    assert_eq!(tracks.as_array().map(Vec::len), Some(1), "{tracks}");
    garden.assert_matches_fresh("pages/Set.md", text);
}

#[test]
fn a_build_plugin_that_is_not_first_party_needs_a_new_preparation() {
    let mut garden = with_plugins(":page-maturity");
    garden.3 = true;
    garden.write("pages/Fruit.md", "maturity:: budding\n\n- Ripe\n");
    assert_eq!(
        garden.render_text("pages/Fruit.md", "maturity:: budding\n\n- Ripe now\n"),
        Err(PrepareAgain::Plugins)
    );
}

#[test]
fn typing_on_a_page_in_a_sequence_matches_a_fresh_preparation() {
    let garden = with_plugins(":sequence-header");
    garden.write("pages/Part One.md", "next:: [[Part Two]]\n\n- Start\n");
    garden.write("pages/Part Two.md", "prev:: [[Part One]]\n\n- Middle\n");
    let text = "prev:: [[Part One]]\n\n- Middle part\n";
    let fast = garden.render_text("pages/Part Two.md", text).unwrap();
    assert!(
        page_metadata(&fast)["plugins"]["sequence-header"]["prev"].is_object(),
        "{fast}"
    );
    garden.assert_matches_fresh("pages/Part Two.md", text);
}

#[test]
fn a_query_on_the_page_lists_what_the_new_text_writes() {
    let garden = Garden::new();
    garden.write(
        "pages/Banana.md",
        "- Banana goes with [[Apple]]\n- TODO buy bananas\n",
    );
    let text = apple(|text| format!("{text}- TODO peel the apple\n- {{{{query (task TODO)}}}}\n"));
    let page = garden.render_text("pages/Apple.md", &text).unwrap();
    assert!(
        page.contains("2 results"),
        "the results count the new block"
    );
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn typing_a_query_follows_its_new_text() {
    let garden = Garden::new();
    garden.write(
        "pages/Banana.md",
        "- Banana goes with [[Apple]]\n- TODO buy bananas\n- DONE peel\n",
    );
    garden.write(
        "pages/Apple.md",
        &apple(|text| format!("{text}- {{{{query (task TODO)}}}}\n")),
    );
    let text = apple(|text| format!("{text}- DONE wash\n- {{{{query (task DONE)}}}}\n"));
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn an_advanced_query_on_the_page_matches_a_fresh_preparation() {
    let garden = Garden::new();
    garden.write(
        "pages/Banana.md",
        "- Banana goes with [[Apple]]\n- LATER ripen\n",
    );
    let text = apple(|text| {
        format!(
            "{text}- LATER slice\n- Later\n  #+BEGIN_QUERY\n  {{:title \"Later\" :query (task LATER)}}\n  #+END_QUERY\n"
        )
    });
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn todays_journal_shows_its_default_queries_as_you_type() {
    let mut garden = Garden::new();
    garden.4 = JournalDate::new(2026, 12, 28);
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :publishing/all-pages-public? true :default-queries {:journals [{:title \"Tasks\" :query (task TODO DOING)}]}}\n",
    );
    garden.write(
        "pages/Banana.md",
        "- Banana goes with [[Apple]]\n- TODO buy bananas\n",
    );
    let text = "- Ate an [[Apple]]\n- DOING write the journal\n";
    let page = garden.render_text("journals/2026_12_28.md", text).unwrap();
    assert!(page.contains("lsg-default-queries"));
    garden.assert_matches_fresh("journals/2026_12_28.md", text);
}

#[test]
fn a_new_page_on_todays_journal_with_default_queries_draws_as_you_type() {
    let mut garden = Garden::new();
    garden.4 = JournalDate::new(2026, 12, 28);
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :publishing/all-pages-public? true :default-queries {:journals [{:title \"Tasks\" :query (task TODO DOING)}]}}\n",
    );
    let text = "- Ate an [[Apple]]\n- DOING plant a [[Cherry]] tree\n";
    garden.assert_matches_fresh("journals/2026_12_28.md", text);
    let garden = Garden::new();
    garden.write("pages/Board.md", "- {{query (task DOING)}}\n");
    garden.assert_matches_fresh(
        "pages/Board.md",
        "- {{query [[Cherry]]}}\n- DOING pick [[Cherry]]\n",
    );
}

#[test]
fn a_new_page_under_a_slash_alias_waits_for_a_save() {
    // With no pages under its title, the hierarchy shows the pages under its alias.
    let garden = Garden::new();
    garden.write("pages/Pear.md", "alias:: Fruit/Pear\n\n- sweet\n");
    assert_eq!(
        garden.render_text(
            "pages/Pear.md",
            "alias:: Fruit/Pear\n\n- sweet [[Fruit/Pear/Seed]]\n"
        ),
        Err(PrepareAgain::PageNames)
    );
}

#[test]
fn a_query_another_page_shows_still_waits_for_a_save() {
    let garden = Garden::new();
    garden.write(
        "pages/Recipes.md",
        "- Pie uses [[Apple]]\n  - {{query (task TODO)}}\n",
    );
    garden.write("pages/Board.md", "- {{query (task DONE)}}\n");
    let listed = apple(|text| text.replace("is a fruit", "is a crisp fruit"));
    assert_eq!(
        garden.render_text("pages/Apple.md", &listed),
        Err(PrepareAgain::Queries)
    );
    let garden = Garden::new();
    garden.write("pages/Board.md", "- {{query (task DONE)}}\n");
    let embedded =
        apple(|text| format!("{text}- {{{{embed [[Board]]}}}}\n- {{{{query (task TODO)}}}}\n"));
    assert_eq!(
        garden.render_text("pages/Apple.md", &embedded),
        Err(PrepareAgain::Queries)
    );
}

#[test]
fn a_query_another_pages_references_copy_waits_for_a_save() {
    for saved in [
        "- see [[Banana]] {{query (task TODO)}}\n",
        "- see [[Banana]]\n  - {{query (task TODO)}}\n",
    ] {
        let garden = Garden::new();
        garden.write(
            "pages/Banana.md",
            "- Banana goes with [[Apple]]\n- TODO buy bananas\n",
        );
        let text = apple(|text| format!("{text}{saved}"));
        garden.write("pages/Apple.md", &text);
        assert_eq!(
            garden.render_text("pages/Apple.md", &format!("{text}- TODO peel\n")),
            Err(PrepareAgain::Queries)
        );
    }
}

#[test]
fn renders_on_one_site_follow_each_new_text() {
    let garden = Garden::new();
    garden.write(
        "pages/Banana.md",
        "- TODO buy bananas\n- {{query (task TODO)}}\n",
    );
    let first = apple(|text| format!("{text}- TODO peel\n- {{{{query (task TODO)}}}}\n"));
    let second = apple(|text| format!("{text}- DONE peel\n- {{{{query (task TODO)}}}}\n"));
    let banana = "- TODO buy bananas\n- TODO ripen\n- {{query (task TODO)}}\n";
    let (again, other) = garden.prepare(|site| {
        let apple = Path::new("pages/Apple.md");
        site.render_text(apple, &first).unwrap();
        let again = site.render_text(apple, &second).unwrap();
        let other = site
            .render_text(Path::new("pages/Banana.md"), banana)
            .unwrap();
        let back = site.render_text(apple, &second).unwrap();
        assert_eq!(again, back);
        (
            String::from_utf8(again).unwrap(),
            String::from_utf8(other).unwrap(),
        )
    });
    garden.write("pages/Apple.md", &second);
    assert_eq!(again, garden.served("pages/Apple.md"));
    let garden = Garden::new();
    garden.write("pages/Banana.md", banana);
    assert_eq!(other, garden.served("pages/Banana.md"));
}

#[test]
fn a_route_names_its_page_s_file_or_title() {
    let garden = Garden::new();
    garden.prepare(|site| {
        let apple = site.route(Path::new("pages/Apple.md")).unwrap().to_owned();
        assert_eq!(
            site.page(&apple),
            Some(RoutePage::File(Path::new("pages/Apple.md")))
        );
        let citrus = site
            .route(Path::new("pages/Fruit___Citrus.md"))
            .unwrap()
            .to_owned();
        // The namespace parent has no file, so its page is named by its title.
        let parent = citrus.trim_end_matches('/').rsplit_once('/').unwrap().0;
        assert_eq!(
            site.page(&format!("{parent}/")),
            Some(RoutePage::Title("Fruit"))
        );
        assert_eq!(site.page("index.html"), None);
        assert_eq!(site.page("no-such-page/"), None);
    });
}

#[test]
fn the_home_route_names_the_page_default_home_names() {
    let garden = Garden::new();
    let selection = NamespaceSelection::new(&[], &[]).unwrap().including_all();
    let options = SiteOptions {
        homepage: Some("Recipes".to_owned()),
        page_urls: PageUrls::Readable,
        every_page: true,
        ..SiteOptions::default()
    };
    preview_site(
        &garden.0,
        FilenameFormat::TripleLowbar,
        &selection,
        &options,
        &mut |site| {
            assert_eq!(
                site.page("index.html"),
                Some(RoutePage::File(Path::new("pages/Recipes.md")))
            );
        },
    )
    .unwrap();
}

const NEW_ID: &str = "6750a1b2-0000-4000-8000-0000000000ff";

#[test]
fn a_new_block_id_that_the_page_refers_to_renders() {
    let garden = Garden::new();
    let text = apple(|text| {
        text.replace(
            "- It grows on trees\n",
            &format!("- It grows on trees\n  id:: {NEW_ID}\n"),
        ) + &format!("- See (({NEW_ID}))\n")
    });
    let fast = garden.render_text("pages/Apple.md", &text).unwrap();
    assert!(!fast.contains(&format!("(({NEW_ID}))")), "{fast}");
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn a_removed_block_id_renders() {
    let garden = Garden::new();
    let text = apple(|text| text.replace(&format!("  id:: {BLOCK_ID}\n"), ""));
    garden.assert_matches_fresh("pages/Apple.md", &text);
}

#[test]
fn a_new_block_id_another_file_holds_or_refers_to_needs_a_new_preparation() {
    let text = apple(|text| {
        text.replace(
            "- It grows on trees\n",
            &format!("- It grows on trees\n  id:: {NEW_ID}\n"),
        )
    });
    let held = Garden::new();
    held.write("pages/Banana.md", &format!("- Banana\n  id:: {NEW_ID}\n"));
    assert_eq!(
        held.render_text("pages/Apple.md", &text),
        Err(PrepareAgain::BlockIds)
    );
    let twice = format!("{text}- Again\n  id:: {NEW_ID}\n");
    assert_eq!(
        Garden::new().render_text("pages/Apple.md", &twice),
        Err(PrepareAgain::BlockIds)
    );
    let referred = Garden::new();
    referred.write("pages/Quotes.md", &format!("- Quote: (({NEW_ID}))\n"));
    assert_eq!(
        referred.render_text("pages/Apple.md", &text),
        Err(PrepareAgain::BlockIds)
    );
}

#[test]
fn a_reference_shows_a_block_whose_id_only_another_unsaved_page_holds() {
    let garden = Garden::new();
    garden.write("pages/Pie.md", "- apple pie recipe\n  - bake it\n");
    let pie = format!("- apple pie recipe\n  id:: {NEW_ID}\n  - bake it\n");
    let reference = apple(|text| format!("{text}- Try (({NEW_ID}))\n"));
    let alone = garden.render_text("pages/Apple.md", &reference).unwrap();
    let with_pie = garden
        .render_text_with("pages/Apple.md", &reference, &[("pages/Pie.md", &pie)])
        .unwrap();
    assert!(alone.contains(&format!("(({NEW_ID}))")), "{alone}");
    assert!(!with_pie.contains(&format!("(({NEW_ID}))")), "{with_pie}");
    assert!(with_pie.contains("apple pie recipe"), "{with_pie}");
    let embed = apple(|text| format!("{text}- {{{{embed (({NEW_ID}))}}}}\n"));
    let embedded = garden
        .render_text_with("pages/Apple.md", &embed, &[("pages/Pie.md", &pie)])
        .unwrap();
    assert!(embedded.contains("bake it"), "{embedded}");
    // Both match a fresh preparation with every text in its file.
    garden.write("pages/Pie.md", &pie);
    garden.write("pages/Apple.md", &reference);
    assert_eq!(with_pie, garden.served("pages/Apple.md"));
    garden.write("pages/Apple.md", &embed);
    assert_eq!(embedded, garden.served("pages/Apple.md"));
}

#[test]
fn unsaved_pages_that_are_not_prepared_or_the_page_itself_are_ignored() {
    let garden = Garden::new();
    let text = apple(|text| text.replace("is a fruit", "is a pome"));
    let alone = garden.render_text("pages/Apple.md", &text).unwrap();
    let with = garden
        .render_text_with(
            "pages/Apple.md",
            &text,
            &[
                ("pages/Apple.md", "- other\n"),
                ("pages/New.md", &format!("- new\n  id:: {NEW_ID}\n")),
            ],
        )
        .unwrap();
    assert_eq!(alone, with);
}

/// Render `source`, a file the garden doesn't have yet, from `text` as the page `title` that
/// `render_empty_page` placed, then write the text and prepare the garden again, and check
/// that both give the same page at the same route.
fn assert_unsaved_page_matches_fresh(garden: &Garden, source: &str, title: &str, text: &str) {
    let (route, fast) = garden.prepare(|site| {
        let route = site.render_empty_page(title).expect("an empty page");
        let bytes = site
            .render_unsaved_page(Path::new(source), title, &route, text, &[])
            .unwrap_or_else(|reason| panic!("{source} waits on {text:?}: {reason}"));
        (route, String::from_utf8(bytes).unwrap())
    });
    garden.write(source, text);
    let fresh = garden.prepare(|site| {
        assert_eq!(site.route(Path::new(source)), Some(route.as_str()));
        String::from_utf8(site.get(&route).unwrap()).unwrap()
    });
    assert_eq!(fast, fresh);
}

#[test]
fn a_new_pages_text_draws_before_its_first_save() {
    // Logseq shows a new page's blocks as soon as they are typed, before any file exists.
    let cases = [
        "- ripe\n",
        "- ripe\n- soft\n  - with [[Apple]]\n",
        "- links to a namespace page: [[Fruit]]\n",
        "- a new page: [[Cherry]]\n",
        "- a block\n  colour:: red\n",
    ];
    for text in cases {
        let garden = Garden::new();
        assert_unsaved_page_matches_fresh(&garden, "pages/Quince.md", "Quince", text);
    }
}

#[test]
fn a_new_journals_text_draws_before_its_first_save() {
    let garden = Garden::new();
    assert_unsaved_page_matches_fresh(
        &garden,
        "journals/2026_12_29.md",
        "Dec 29th, 2026",
        "- Ate an [[Apple]]\n",
    );
}

#[test]
fn a_new_pages_text_waits_for_the_save_when_the_garden_must_know_the_page() {
    let garden = Garden::new();
    garden.prepare(|site| {
        let route = site.render_empty_page("Quince").unwrap();
        let quince = Path::new("pages/Quince.md");
        let mut unsaved =
            |text: &str| site.render_unsaved_page(quince, "Quince", &route, text, &[]);
        assert_eq!(
            unsaved("alias:: Q\n\n- ripe\n").err(),
            Some(PrepareAgain::PageProperties)
        );
        assert_eq!(
            unsaved("- see [[quince]]\n").err(),
            Some(PrepareAgain::PageNames)
        );
        assert_eq!(
            unsaved("- {{query [[Apple]]}}\n").err(),
            Some(PrepareAgain::Queries)
        );
        assert_eq!(unsaved("  \n").err(), Some(PrepareAgain::NotPrepared));
        // A file with a page, or a route another page holds, isn't a new page.
        let apple = Path::new("pages/Apple.md");
        assert_eq!(
            site.render_unsaved_page(apple, "Apple", "Apple/", "- x\n", &[])
                .err(),
            Some(PrepareAgain::NotPrepared)
        );
        assert_eq!(
            site.render_unsaved_page(quince, "Quince", "Banana/", "- x\n", &[])
                .err(),
            Some(PrepareAgain::NotPrepared)
        );
    });
}
