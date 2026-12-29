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
	  {:query [:find (pull ?b [*]) :where (task ?b #{\"TODO\"})]}
	  #+END_QUERY
	- #+BEGIN_QUERY
	  {:query [:find (pull ?b [*]) :where [?b :block/created-at ?d]]}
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
fn a_datalog_query_that_calls_a_built_in_rule_lists_its_blocks() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        places(
            &mut client,
            &garden,
            "{:query [:find (pull ?b [*]) :where (task",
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
        (
            "{:query [:find (pull ?b [*]) :where [?b :block/created-at",
            ":block/created-at",
        ),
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
    // The table of pages below sorts by `updated-at`, newest first.
    garden.touch("pages/Recipes.md");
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
            (25, 27),
            (28, 37)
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
    // A query for pages shows a table, as in Logseq, with the dates of each page's file.
    let pages = &found[2].2;
    assert_eq!(pages[0].0, "┃ Live query for pages · 2 results");
    assert!(
        pages[1]
            .0
            .starts_with("┃ page    │ type         │ created-at       │ updated-at ↓"),
        "{pages:?}"
    );
    assert!(
        pages[2].0.starts_with("┃ ────────┼──────────────┼"),
        "{pages:?}"
    );
    let rows: Vec<(&str, &str)> = pages[3..]
        .iter()
        .map(|(text, place)| (&text[..text.find(" │ 20").unwrap()], place.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("┃ Recipes │ [[Category]]", "pages/Recipes.md:0"),
            ("┃ Fruit   │ [[Category]]", "pages/Fruit.md:0")
        ]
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
    // A Datalog query over blocks shows its blocks as a simple query does, and so does one
    // that calls Logseq's `task` rule.
    assert_eq!(found[8].2, found[7].2);
    assert_eq!(found[9].2, found[7].2);
    for failed in &found[10..12] {
        assert!(failed.2[0].0.starts_with("┃ Query failed: "), "{failed:?}");
    }
    assert_eq!(
        found[12].2,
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

const TABLE: &str = "\
- {{query [[Quince]]}}
  query-table:: true
- notes
	- A [[Quince]] note
	  rating:: 3
	  kind:: fresh
	- B [[Quince]] note
	  rating:: 10
	- C [[Quince]] note
	  rating:: 9
	  id:: 66f1a2b0-0000-4000-8000-0000000000aa
";

/// Run `lsg.queryTable` on the query's block with `change`, apply its edit, and tell the
/// server the file changed.
fn change_table(client: &mut Client, garden: &Garden, step: usize, change: Value) -> Value {
    let uri = garden.uri(QUERIES);
    let text = garden.read(QUERIES);
    let mut argument = change;
    argument["textDocument"] = json!({"uri": uri});
    argument["position"] = client::position_of(&text, "query-table", 0, client.utf8);
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.queryTable", "arguments": [argument]}),
    );
    let params = client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .nth(step)
        .unwrap_or_else(|| panic!("no edit for step {step}"))["params"]
        .clone();
    client.apply_edit(&params["edit"]);
    client.files_changed(&[(&uri, 2)]);
    answer
}

#[test]
fn a_block_with_query_table_shows_its_results_as_a_table() {
    let garden = Garden::copy();
    garden.write(QUERIES, TABLE);
    let mut client = Client::start(&garden, Options::default());
    let table = |client: &mut Client| views(client, &garden)[0].2.clone();
    // `block`, `page`, then each property of the results but `id`, in the query's order:
    // every row has the same `updated-at`.
    assert_eq!(
        table(&mut client),
        pairs(&[
            ("┃ Live query · 3 results", ""),
            ("┃ block             │ page    │ rating │ kind", ""),
            ("┃ ──────────────────┼─────────┼────────┼──────", ""),
            (
                "┃ A [[Quince]] note │ Queries │ 3      │ fresh",
                "pages/Queries.md:3"
            ),
            ("┃ B [[Quince]] note │ Queries │ 10", "pages/Queries.md:6"),
            ("┃ C [[Quince]] note │ Queries │ 9", "pages/Queries.md:8"),
        ])
    );
    let answer = client.request(
        "lsg/queries",
        json!({"textDocument": {"uri": garden.uri(QUERIES)}}),
    );
    let query = &answer[0];
    assert_eq!(query["table"], true);
    assert_eq!(query["switch"], true);
    assert_eq!(query["keys"], json!(["block", "page", "rating", "kind"]));
    assert_eq!(query["sortBy"], "updated-at");
    assert_eq!(query["block"], json!({"start": 0, "end": 1}));

    // A click on a column's title sorts by it, the other way from the table's direction.
    let answer = change_table(
        &mut client,
        &garden,
        0,
        json!({"change": "sort", "column": "rating"}),
    );
    assert_eq!(answer["title"], "Sort by rating, ascending");
    assert!(garden.read(QUERIES).starts_with(
        "- {{query [[Quince]]}}\n  query-table:: true\n  query-sort-by:: rating\n  query-sort-desc:: false\n- notes"
    ));
    let sorted = table(&mut client);
    assert_eq!(
        sorted[1].0,
        "┃ block             │ page    │ rating ↑ │ kind"
    );
    let order: Vec<&str> = sorted[3..].iter().map(|(text, _)| &text[4..5]).collect();
    assert_eq!(order, ["A", "C", "B"]);

    // Hiding a column writes every other column into `query-properties::`.
    change_table(
        &mut client,
        &garden,
        1,
        json!({"change": "column", "column": "page", "shown": false}),
    );
    assert!(
        garden
            .read(QUERIES)
            .contains("  query-properties:: [:block :rating :kind]\n")
    );
    assert_eq!(
        table(&mut client)[1].0,
        "┃ block             │ rating ↑ │ kind"
    );

    // The switch goes back to the list.
    let answer = change_table(&mut client, &garden, 2, json!({"change": "switch"}));
    assert_eq!(answer["title"], "Switch to list view");
    assert!(garden.read(QUERIES).contains("  query-table:: false\n"));
    assert_eq!(table(&mut client)[1].0, "┃ Queries");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_keys_write_a_query_blocks_properties_before_begin_query() {
    let garden = Garden::copy();
    garden.write(
        QUERIES,
        "- #+BEGIN_QUERY\n  {:query [[Quince]]}\n  #+END_QUERY\n- A [[Quince]] note\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(QUERIES);
    let text = garden.read(QUERIES);
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.queryTable", "arguments": [{
            "textDocument": {"uri": uri},
            "position": client::position_of(&text, ":query", 0, client.utf8),
            "change": "switch",
        }]}),
    );
    let params = client
        .server_requests
        .iter()
        .find(|request| request["method"] == "workspace/applyEdit")
        .expect("an edit")["params"]
        .clone();
    client.apply_edit(&params["edit"]);
    client.files_changed(&[(&uri, 2)]);
    assert_eq!(
        garden.read(QUERIES),
        "- query-table:: true\n  #+BEGIN_QUERY\n  {:query [[Quince]]}\n  #+END_QUERY\n- A [[Quince]] note\n"
    );
    let found = views(&mut client, &garden);
    assert_eq!(found[0].2[1].0, "┃ block             │ page");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_query_that_ends_with_table_shows_a_table_without_a_property() {
    let garden = Garden::copy();
    garden.write(
        QUERIES,
        "- {{query (and [[Quince]]) table}}\n- #+BEGIN_QUERY\n  {:query [[Quince]] :table-view? true}\n  #+END_QUERY\n- A [[Quince]] note\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let answer = client.request(
        "lsg/queries",
        json!({"textDocument": {"uri": garden.uri(QUERIES)}}),
    );
    // A query that ends with `table` stays a table, so it has no switch.
    assert_eq!(answer[0]["table"], true);
    assert_eq!(answer[0]["switch"], false);
    assert_eq!(answer[0]["lines"][1]["kind"], "header");
    // `:table-view?` keeps the table and takes away the switch too.
    assert_eq!(answer[1]["table"], true);
    assert_eq!(answer[1]["switch"], false);
    let text = garden.read(QUERIES);
    let error = client
        .request_raw(
            "workspace/executeCommand",
            json!({"command": "lsg.queryTable", "arguments": [{
                "textDocument": {"uri": garden.uri(QUERIES)},
                "position": client::position_of(&text, ":table-view?", 0, client.utf8),
                "change": "switch",
            }]}),
        )
        .expect_err("the map sets :table-view?");
    assert!(
        error["message"].as_str().unwrap().contains("always shows"),
        "{error}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

/// Run `lsg.queryResults` on the query that `needle` starts in the queries page.
fn results(client: &mut Client, garden: &Garden, needle: &str) -> Value {
    let text = garden.read(QUERIES);
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.queryResults", "arguments": [{
            "textDocument": {"uri": garden.uri(QUERIES)},
            "position": client::position_of(&text, needle, 0, client.utf8),
        }]}),
    )
}

#[test]
fn query_results_give_each_block_with_its_children_as_its_page_holds_them() {
    let garden = Garden::copy();
    garden.write(
        QUERIES,
        "- {{query (task WAIT)}}\n- Project X\n\t- WAIT a\n\t  note:: kept\n\t\t- a child\n\t\t\t- WAIT nested\n\t- WAIT b\n- WAIT c\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let answer = results(&mut client, &garden, "{{query");
    assert_eq!(answer["title"], "Live query");
    let blocks: Vec<(String, Value, u64, Value)> = answer["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| {
            (
                relative(&garden, block),
                block["breadcrumb"].clone(),
                block["start"].as_u64().unwrap(),
                block["lines"].clone(),
            )
        })
        .collect();
    // In the order Logseq shows them: the top-level results first. `WAIT nested` shows inside
    // `WAIT a`, so it is not a block of its own.
    assert_eq!(
        blocks,
        [
            (
                "pages/Queries.md".to_owned(),
                json!([]),
                7,
                json!(["- WAIT c"])
            ),
            (
                "pages/Queries.md".to_owned(),
                json!(["Project X"]),
                2,
                json!([
                    "\t- WAIT a",
                    "\t  note:: kept",
                    "\t\t- a child",
                    "\t\t\t- WAIT nested"
                ])
            ),
            (
                "pages/Queries.md".to_owned(),
                json!(["Project X"]),
                6,
                json!(["\t- WAIT b"])
            ),
        ]
    );
    assert_eq!(answer["blocks"][0]["page"], "Queries");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn query_results_refuse_a_query_for_pages() {
    let garden = Garden::copy();
    garden.write(QUERIES, "- {{query (page-property type [[Category]])}}\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = results(&mut client, &garden, "{{query");
    assert!(
        answer["refusal"]
            .as_str()
            .unwrap()
            .contains("matches pages"),
        "{answer}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn query_results_show_a_nested_result_once_when_the_query_does_not_group_by_page() {
    let garden = Garden::copy();
    garden.write(
        QUERIES,
        "- #+BEGIN_QUERY\n  {:query (task WAIT) :result-transform (fn [r] r) :remove-block-children? false}\n  #+END_QUERY\n- WAIT parent\n\t- WAIT child\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let answer = results(&mut client, &garden, "#+BEGIN_QUERY");
    let lines: Vec<Value> = answer["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| block["lines"].clone())
        .collect();
    assert_eq!(
        lines,
        [json!(["- WAIT parent", "\t- WAIT child"])],
        "{answer}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn query_results_give_a_page_properties_result_with_every_property_line() {
    let garden = Garden::copy();
    garden.write(
        "pages/Book.md",
        "type:: waiting\nauthor:: Ann\n\n- First block\n",
    );
    garden.write(QUERIES, "- {{query (property type waiting)}}\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = results(&mut client, &garden, "{{query");
    let book: Vec<&Value> = answer["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|block| relative(&garden, block) == "pages/Book.md")
        .collect();
    assert_eq!(book.len(), 1, "{answer}");
    assert_eq!(book[0]["lines"], json!(["type:: waiting", "author:: Ann"]));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn references_on_a_query_that_counts_show_the_count_in_a_message() {
    // Logseq's guide to advanced queries, example 19: count the blocks of the current page.
    const COUNT: &str = "pages/Count.md";
    const COUNT_TEXT: &str = "\
- #+BEGIN_QUERY
  {:inputs [:current-page]
   :query [:find (count ?b) :in $ ?current-page :where [?p :block/name ?current-page] [?b :block/page ?p]]}
  #+END_QUERY
- One
- Two
";
    let garden = Garden::copy();
    garden.write(COUNT, COUNT_TEXT);
    let mut client = Client::start(&garden, Options::default());
    let mut params = client.at(&garden.uri(COUNT), COUNT_TEXT, "#+BEGIN_QUERY", 3);
    params["context"] = json!({"includeDeclaration": false});
    let answer = client.request("textDocument/references", params);
    assert_eq!(answer, json!([]));
    let shown = client.wait_for_notification("window/showMessage");
    assert_eq!(shown["type"], 3, "an info message");
    assert_eq!(shown["message"], "The query found:\n3");
    assert_eq!(client.shutdown().code(), Some(0));
}
