//! End-to-end tests of find references on a `{{query …}}` and a `#+BEGIN_QUERY` block in
//! `lsg lsp`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const QUERIES: &str = "pages/Queries.md";
const TEXT: &str = "\
- Queries
	- {{query [[Fruit/Pear]]}}
	- {{query (task TODO)}}
	- {{query (page-property type [[Category]])}}
	- {{query (and [[Fruit/Pear]]}}
	- {{query }}
- Advanced
	- #+BEGIN_QUERY
	  {:title \"Pears\" :query [[Fruit/Pear]]}
	  #+END_QUERY
	- #+BEGIN_QUERY
	  {:query [[Fruit/Pear]] :remove-block-children? false}
	  #+END_QUERY
	- #+BEGIN_QUERY
	  {:query \"(task TODO)\"}
	  #+END_QUERY
	- #+BEGIN_QUERY
	  {:query [:find (pull ?b [*]) :where [?b :block/marker \"TODO\"]]}
	  #+END_QUERY
	- #+BEGIN_QUERY
	  {:query [:find (pull ?b [*]) :where (not [?b :block/marker \"DONE\"])]}
	  #+END_QUERY
	- #+BEGIN_QUERY
	  {:query (and [[Fruit/Pear]]}
	  #+END_QUERY
	- #+BEGIN_QUERY
	  {:title [:h2 \"Categories\"]
	   :query [:find (pull ?p [*])
	           :where
	           [?p :block/name]
	           [?p :block/properties ?props]
	           [(get ?props :type) ?type]
	           [(contains? ?type \"Category\")]]
	   :view (fn [rows] [:ul (for [r rows] [:li (:block/original-name r)])])}
	  #+END_QUERY
";

fn relative(garden: &Garden, location: &Value) -> String {
    let path = client::uri_to_path(location["uri"].as_str().unwrap());
    path.strip_prefix(&garden.root)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

/// Find references at `inside` characters into `needle` of the queries page.
fn request(
    client: &mut Client,
    garden: &Garden,
    needle: &str,
    inside: usize,
) -> Result<Value, Value> {
    let mut params = client.at(&garden.uri(QUERIES), TEXT, needle, inside);
    params["context"] = json!({"includeDeclaration": false});
    client.request_raw("textDocument/references", params)
}

/// Each location as its file and the text of its range.
fn places(
    client: &mut Client,
    garden: &Garden,
    needle: &str,
    inside: usize,
) -> Vec<(String, String)> {
    let answer = request(client, garden, needle, inside).unwrap();
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|location| {
            let file = relative(garden, location);
            let text = garden.read(&file);
            let start = client::offset_of(&text, &location["range"]["start"], client.utf8);
            let end = client::offset_of(&text, &location["range"]["end"], client.utf8);
            (file, text[start..end].to_owned())
        })
        .collect()
}

fn garden() -> Garden {
    let garden = Garden::copy();
    garden.write(QUERIES, TEXT);
    garden
}

#[test]
fn references_on_a_query_list_the_blocks_it_matches() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    // A nested block whose parent matches is left out: `also called [[Pyrus]]` under
    // `[[Fruit/Pear]]` in `pages/Fruit.md`.
    let expected = [
        (
            "journals/2026_01_02.md",
            "\t- Used [[Pyrus]] from the market #sweet",
        ),
        ("pages/Fruit.md", "\t- [[Fruit/Pear]]"),
        (
            "pages/Fruit___Apple.md",
            "\t- Store apart from [[Fruit/Pear]].",
        ),
        ("pages/Fruit___Pear.md", "alias:: Pyrus"),
        ("pages/Fruit___Pear.md", "- A pear ripens after picking."),
        (
            "pages/Fruit___Pear.md",
            "- Compare with ((66f1a2b0-0000-4000-8000-000000000001)).",
        ),
        (
            "pages/Recipes.md",
            "\t- Café 🍎 notes: see [[Fruit/Apple]] and [the pear page]([[Fruit/Pear]]).",
        ),
        ("pages/Recipes.md", "\t- {{embed [[Fruit/Pear]]}}"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(file, text)| (file.to_string(), text.to_string()))
        .collect();
    let query = "{{query [[Fruit/Pear]]}}";
    assert_eq!(places(&mut client, &garden, query, 3), expected);
    // Just after the closing braces still counts.
    assert_eq!(places(&mut client, &garden, query, query.len()), expected);
    assert_eq!(
        places(&mut client, &garden, "{{query (task TODO)}}", 10),
        [(
            "journals/2026_01_02.md".to_owned(),
            "- TODO buy more [[fruit/apple]]".to_owned()
        )]
    );
    assert!(places(&mut client, &garden, "{{query }}", 3).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_query_for_pages_lists_the_start_of_each_page() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        places(&mut client, &garden, "{{query (page-property", 3),
        [
            ("pages/Fruit.md".to_owned(), String::new()),
            ("pages/Recipes.md".to_owned(), String::new()),
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_link_inside_a_query_lists_what_the_query_matches() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let on_link = places(&mut client, &garden, "[[Fruit/Pear]]}}", 3);
    let on_name = places(&mut client, &garden, "{{query [[Fruit/Pear]]}}", 3);
    assert_eq!(on_link, on_name);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_query_that_does_not_parse_answers_with_an_error() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let error = request(&mut client, &garden, "{{query (and", 3).unwrap_err();
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .starts_with("lsg lsp could not run the query"),
        "{error}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_query_reads_the_buffers_changed_since_the_last_query() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let query = "{{query [[Fruit/Pear]]}}";
    let files = |found: &[(String, String)]| -> Vec<String> {
        found.iter().map(|(file, _)| file.clone()).collect()
    };
    assert!(files(&places(&mut client, &garden, query, 3)).contains(&"pages/Fruit.md".to_owned()));
    // A text edit: the link in Fruit.md now names another page, so the nested block
    // `also called [[Pyrus]]` matches in its place.
    let fruit = garden.uri("pages/Fruit.md");
    let text = garden.read("pages/Fruit.md");
    client.open(&fruit, &text);
    client.replace(
        &fruit,
        2,
        &text,
        "\t- [[Fruit/Pear]]",
        "\t- [[Fruit/Quince]]",
    );
    let found = places(&mut client, &garden, query, 3);
    let line = |text: &str| ("pages/Fruit.md".to_owned(), text.to_owned());
    assert!(!found.contains(&line("\t- [[Fruit/Pear]]")), "{found:?}");
    assert!(
        found.contains(&line("\t\t- also called [[Pyrus]]")),
        "{found:?}"
    );
    // An alias change: `[[Pyrus]]` in the journal no longer names the pear.
    let pear = garden.uri("pages/Fruit___Pear.md");
    let text = garden.read("pages/Fruit___Pear.md");
    client.open(&pear, &text);
    client.replace(&pear, 2, &text, "alias:: Pyrus", "alias:: Perry");
    let found = places(&mut client, &garden, query, 3);
    assert!(
        !files(&found).contains(&"journals/2026_01_02.md".to_owned()),
        "{found:?}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn references_on_a_query_block_list_what_its_query_matches() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let simple = places(&mut client, &garden, "{{query [[Fruit/Pear]]}}", 3);
    // On the bullet, inside the map and on the last line, as on the macro.
    assert_eq!(
        places(&mut client, &garden, "- #+BEGIN_QUERY\n\t  {:title", 0),
        simple
    );
    assert_eq!(
        places(&mut client, &garden, "{:title \"Pears\"", 12),
        simple
    );
    assert_eq!(
        places(
            &mut client,
            &garden,
            "#+END_QUERY\n\t- #+BEGIN_QUERY\n\t  {:query [[",
            4
        ),
        simple
    );
    assert_eq!(
        places(&mut client, &garden, "{:query \"(task TODO)\"}", 10),
        [(
            "journals/2026_01_02.md".to_owned(),
            "- TODO buy more [[fruit/apple]]".to_owned()
        )]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_query_block_can_keep_the_matches_whose_parent_matches() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let simple = places(&mut client, &garden, "{{query [[Fruit/Pear]]}}", 3);
    let kept = places(&mut client, &garden, ":remove-block-children? false", 3);
    let child = (
        "pages/Fruit.md".to_owned(),
        "\t\t- also called [[Pyrus]]".to_owned(),
    );
    assert!(!simple.contains(&child), "{simple:?}");
    assert!(kept.contains(&child), "{kept:?}");
    assert!(simple.iter().all(|place| kept.contains(place)), "{kept:?}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_datalog_query_block_lists_the_start_of_each_page_it_matches() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    // The `:view` is left out: the rows are the places, in page-name order.
    assert_eq!(
        places(&mut client, &garden, "[:h2 \"Categories\"]", 3),
        [
            ("pages/Fruit.md".to_owned(), String::new()),
            ("pages/Recipes.md".to_owned(), String::new()),
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_datalog_query_block_over_blocks_lists_each_blocks_first_line() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        places(
            &mut client,
            &garden,
            "{:query [:find (pull ?b [*]) :where [?b :block/marker",
            3
        ),
        [(
            "journals/2026_01_02.md".to_owned(),
            "- TODO buy more [[fruit/apple]]".to_owned()
        )]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_datalog_query_outside_the_subset_or_a_map_that_does_not_read_answers_with_an_error() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    for (needle, says) in [
        ("{:query [:find (pull ?b [*]) :where (not", "(not)"),
        ("{:query (and [[Fruit", "lsg lsp could not run the query"),
    ] {
        let error = request(&mut client, &garden, needle, 3).unwrap_err();
        assert!(error["message"].as_str().unwrap().contains(says), "{error}");
    }
    assert_eq!(client.shutdown().code(), Some(0));
}

/// The files of the blocks `{{query [[Ann Lee]]}}` on `pages/Shelf.md` matches.
fn ann_lee_matches(client: &mut Client, garden: &Garden) -> Vec<String> {
    let shelf = "pages/Shelf.md";
    let mut params = client.at(&garden.uri(shelf), &garden.read(shelf), "{{query", 3);
    params["context"] = json!({"includeDeclaration": false});
    let answer = client.request("textDocument/references", params);
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|location| relative(garden, location))
        .collect()
}

#[test]
fn a_query_matches_names_under_the_garden_comma_separated_keys() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("pages/Notes.md", "- Book\n  authors:: Ann Lee, Bo Chen\n");
    garden.write("pages/Ann Lee.md", "- A writer\n");
    garden.write("pages/Shelf.md", "- {{query [[Ann Lee]]}}\n");
    let mut client = Client::start(&garden, Options::default());
    // A query for a page also matches the blocks of that page.
    assert_eq!(ann_lee_matches(&mut client, &garden), ["pages/Ann Lee.md"]);

    garden.write(
        "logseq/config.edn",
        "{:property/separated-by-commas #{:authors}}\n",
    );
    client.files_changed(&[(&garden.uri("logseq/config.edn"), 2)]);
    assert_eq!(
        ann_lee_matches(&mut client, &garden),
        ["pages/Ann Lee.md", "pages/Notes.md"]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

/// Each query's start and end lines, and its lines as prefix then text, with the file and
/// line each result line opens.
/// A query's start line, end line, and each line's text with the place it opens.
type View = (u64, u64, Vec<(String, String)>);

fn views(client: &mut Client, garden: &Garden) -> Vec<View> {
    let answer = client.request(
        "lsg/queries",
        json!({"textDocument": {"uri": garden.uri(QUERIES)}}),
    );
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|query| {
            let lines = query["lines"].as_array().unwrap().iter();
            (
                query["position"]["line"].as_u64().unwrap(),
                query["end"]["line"].as_u64().unwrap(),
                lines
                    .map(|line| {
                        let place = match line["uri"].as_str() {
                            Some(uri) => format!(
                                "{}:{}",
                                relative(garden, &json!({"uri": uri})),
                                line["line"].as_u64().unwrap()
                            ),
                            None => String::new(),
                        };
                        (
                            format!(
                                "{}{}",
                                line["prefix"].as_str().unwrap(),
                                line["text"].as_str().unwrap()
                            ),
                            place,
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

fn pairs(lines: &[(&str, &str)]) -> Vec<(String, String)> {
    lines
        .iter()
        .map(|(text, place)| (text.to_string(), place.to_string()))
        .collect()
}

#[test]
fn each_query_gets_its_results_under_it_grouped_by_page() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let found = views(&mut client, &garden);
    // Every query of the page, macros and blocks, in source order; a block's lines go under
    // its `#+END_QUERY` line.
    let starts: Vec<(u64, u64)> = found.iter().map(|(start, end, _)| (*start, *end)).collect();
    assert_eq!(
        starts,
        [
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 5),
            (7, 9),
            (10, 12),
            (13, 15),
            (16, 18),
            (19, 21),
            (22, 24),
            (25, 34)
        ]
    );
    // The title and count, then each page's title above its blocks: journals first, then
    // pages by title. A block under another shows its parents above it, and a matching
    // block shows its children.
    let pear = &found[0].2;
    assert_eq!(
        pear[0],
        ("┃ Live query · 8 results".to_owned(), String::new())
    );
    assert_eq!(
        pear[1..8].to_vec(),
        pairs(&[
            ("┃ Jan 2nd, 2026", "journals/2026_01_02.md:0"),
            (
                "┃ Baked the pear tart from [[Recipes]].",
                "journals/2026_01_02.md:0"
            ),
            (
                "┃ • Used [[Pyrus]] from the market #sweet",
                "journals/2026_01_02.md:2"
            ),
            ("┃ Fruit", "pages/Fruit.md:0"),
            ("┃ Kinds", "pages/Fruit.md:3"),
            ("┃ • [[Fruit/Pear]]", "pages/Fruit.md:5"),
            ("┃   • also called [[Pyrus]]", "pages/Fruit.md:6"),
        ])
    );
    // A page's properties before its first bullet show as its first block.
    let at = pear
        .iter()
        .position(|(text, _)| text == "┃ Fruit/Pear")
        .unwrap();
    assert_eq!(
        pear[at + 1..at + 3].to_vec(),
        pairs(&[
            ("┃ • alias:: Pyrus", "pages/Fruit___Pear.md:0"),
            ("┃   tags:: [[Fruit]]", "pages/Fruit___Pear.md:1"),
        ])
    );
    assert_eq!(
        found[1].2,
        pairs(&[
            ("┃ Live query · 1 result", ""),
            ("┃ Jan 2nd, 2026", "journals/2026_01_02.md:0"),
            (
                "┃ • TODO buy more [[fruit/apple]]",
                "journals/2026_01_02.md:3"
            ),
        ])
    );
    assert_eq!(
        found[2].2,
        pairs(&[
            ("┃ Live query for pages · 2 results", ""),
            ("┃ • Fruit", "pages/Fruit.md:0"),
            ("┃ • Recipes", "pages/Recipes.md:0"),
        ])
    );
    assert_eq!(
        found[3].2,
        pairs(&[
            ("┃ Live query", ""),
            ("┃ Query failed: unclosed ( at byte 0", ""),
        ])
    );
    // A query of no clause shows its title alone, as in Logseq.
    assert_eq!(found[4].2, pairs(&[("┃ Live query", "")]));
    assert_eq!(
        found[5].2[0],
        ("┃ Pears · 8 results".to_owned(), String::new())
    );
    // A map without `:title` shows only its count.
    assert_eq!(
        found[7].2,
        pairs(&[
            ("┃ 1 result", ""),
            ("┃ Jan 2nd, 2026", "journals/2026_01_02.md:0"),
            (
                "┃ • TODO buy more [[fruit/apple]]",
                "journals/2026_01_02.md:3"
            ),
        ])
    );
    // A Datalog query over blocks shows its blocks as a simple query does.
    assert_eq!(found[8].2, found[7].2);
    for failed in &found[9..11] {
        assert!(
            failed.2[0].0.starts_with("┃ Query failed: "),
            "{failed:?}"
        );
    }
    assert_eq!(
        found[11].2,
        pairs(&[
            ("┃ Categories · 2 results", ""),
            ("┃ • Fruit", "pages/Fruit.md:0"),
            ("┃ • Recipes", "pages/Recipes.md:0"),
        ])
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_query_that_matches_nothing_says_so() {
    let garden = Garden::copy();
    garden.write(QUERIES, "- {{query [[Nothing links here]]}}\n");
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        views(&mut client, &garden),
        [(
            0,
            0,
            pairs(&[("┃ Live query", ""), ("┃ No matched result", "")])
        )]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_results_follow_a_change_in_another_buffer() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let todo = |client: &mut Client| views(client, &garden)[1].2.clone();
    assert_eq!(todo(&mut client)[0].0, "┃ Live query · 1 result");
    let journal = garden.uri("journals/2026_01_03.md");
    let mut text = garden.read("journals/2026_01_03.md");
    client.open(&journal, &text);
    if !text.ends_with('\n') {
        text.push('\n');
    }
    let line = text.lines().count() as u64;
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": journal, "version": 2},
            "contentChanges": [{"text": format!("{text}- TODO peel the pears\n")}],
        }),
    );
    let after = todo(&mut client);
    assert_eq!(after[0].0, "┃ Live query · 2 results");
    assert!(
        after.contains(&(
            "┃ • TODO peel the pears".to_owned(),
            format!("journals/2026_01_03.md:{line}")
        )),
        "{after:?}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_page_shows_its_top_level_results_first_and_one_breadcrumb_for_each_parent() {
    let garden = Garden::copy();
    garden.write(
        QUERIES,
        "- {{query (task WAIT)}}\n- Project X\n\t- WAIT a\n\t- WAIT b\n- WAIT c\n",
    );
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        views(&mut client, &garden),
        [(
            0,
            0,
            pairs(&[
                ("┃ Live query · 3 results", ""),
                ("┃ Queries", "pages/Queries.md:0"),
                ("┃ • WAIT c", "pages/Queries.md:4"),
                ("┃ Project X", "pages/Queries.md:1"),
                ("┃ • WAIT a", "pages/Queries.md:2"),
                ("┃ • WAIT b", "pages/Queries.md:3"),
            ])
        )]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_result_transform_lists_the_results_without_grouping_them() {
    let garden = Garden::copy();
    garden.write(
        QUERIES,
        "- #+BEGIN_QUERY\n  {:query (task WAIT) :result-transform (fn [r] r)}\n  #+END_QUERY\n- Project X\n\t- WAIT a\n",
    );
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        views(&mut client, &garden),
        [(
            0,
            2,
            pairs(&[
                ("┃ 1 result", ""),
                ("┃ Queries › Project X", "pages/Queries.md:3"),
                ("┃ • WAIT a", "pages/Queries.md:4"),
            ])
        )]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
