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
