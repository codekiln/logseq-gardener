//! `PreviewSite::render_text` renders one prepared page from new text, byte for byte as a
//! fresh preparation of the garden with that text serves it, or says why the garden must be
//! prepared again.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use logseq_gardener_sdk::page_titles::FilenameFormat;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::search::SearchOptions;
use logseq_gardener_sdk::site::{PageUrls, PrepareAgain, PreviewSite, SiteOptions, preview_site};

static NEXT_GARDEN: AtomicUsize = AtomicUsize::new(0);

const BLOCK_ID: &str = "6750a1b2-0000-4000-8000-000000000001";

/// A small garden in its own folder, removed when the test ends, and whether its preview
/// builds search, which anchors every block.
struct Garden(PathBuf, bool);

impl Garden {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "lsg-one-page-{}-{}",
            std::process::id(),
            NEXT_GARDEN.fetch_add(1, Ordering::Relaxed)
        ));
        let garden = Self(path, true);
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
            ..SiteOptions::default()
        };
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
        self.prepare(|site| site.render_text(Path::new(source), text))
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
            apple(|text| format!("{text}- Not yet a page: [[Cherry]]\n")),
            PrepareAgain::PageNames,
        ),
        (
            apple(|text| format!("alias:: Pomme\n\n{text}")),
            PrepareAgain::PageProperties,
        ),
        (
            apple(|text| format!("{text}- {{{{query (task TODO)}}}}\n")),
            PrepareAgain::Queries,
        ),
        (
            apple(|text| text.replace(&format!("  id:: {BLOCK_ID}\n"), "")),
            PrepareAgain::BlockIds,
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

#[test]
fn an_outline_a_first_party_plugin_starts_to_serve_needs_a_new_preparation() {
    let mut garden = Garden::new();
    garden.1 = false;
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :publishing/all-pages-public? true :lsg/plugins [:podcast-episode]}\n",
    );
    garden.write(
        "pages/Episode.md",
        "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]\n\n- # Pilot\n\t- notes\n",
    );
    let text = "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]\n\n- # Pilot\n\t- ![recording](https://example.com/pilot.mp3)\n\t- ### 00:01 Intro\n\t- ### 02:00 Main\n";
    assert_eq!(
        garden.render_text("pages/Episode.md", text),
        Err(PrepareAgain::Plugins)
    );
}
