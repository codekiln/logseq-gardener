//! End-to-end tests of the code lens `lsg lsp` puts on the first line of a page with pages
//! under it, and of `lsg.namespacePages`, which the lens runs: both follow the rows of the
//! page's Hierarchy, as Logseq lists them at the bottom of the page.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn lenses(client: &mut Client, uri: &str) -> Value {
    client.request(
        "textDocument/codeLens",
        json!({"textDocument": {"uri": uri}}),
    )
}

/// The name, garden-relative file and `exists` of each page `lsg.namespacePages` lists.
fn pages(client: &mut Client, garden: &Garden, uri: &str) -> Vec<(String, String, bool)> {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.namespacePages", "arguments": [uri]}),
    );
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|page| {
            assert_eq!(page["range"]["start"], json!({"line": 0, "character": 0}));
            let path = client::uri_to_path(page["uri"].as_str().unwrap());
            let relative = path
                .strip_prefix(&garden.root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (
                page["name"].as_str().unwrap().to_owned(),
                relative,
                page["exists"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_page_with_pages_under_it_gets_a_lens_that_lists_them() {
    let garden = Garden::copy();
    garden.write("pages/Fruit___Apple___Red Delicious.md", "- A red apple.\n");
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        client.initialize_result["capabilities"]["codeLensProvider"],
        json!({"resolveProvider": false})
    );
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands
            .as_array()
            .unwrap()
            .contains(&json!("lsg.namespacePages"))
    );

    let fruit = garden.uri("pages/Fruit.md");
    let answer = lenses(&mut client, &fruit);
    assert_eq!(
        answer,
        json!([{
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}},
            "command": {
                "title": "4 pages under Fruit",
                "command": "lsg.namespacePages",
                "arguments": [fruit],
            },
        }])
    );
    assert_eq!(
        pages(&mut client, &garden, &fruit),
        vec![
            (
                "Fruit/Apple".to_owned(),
                "pages/Fruit___Apple.md".to_owned(),
                true
            ),
            (
                "Fruit/Apple/Red Delicious".to_owned(),
                "pages/Fruit___Apple___Red Delicious.md".to_owned(),
                true
            ),
            (
                "Fruit/Pear".to_owned(),
                "pages/Fruit___Pear.md".to_owned(),
                true
            ),
            // A page only links name leads to the file Logseq would create.
            (
                "Fruit/Quince".to_owned(),
                "pages/Fruit___Quince.md".to_owned(),
                false
            ),
        ]
    );

    let apple = garden.uri("pages/Fruit___Apple.md");
    assert_eq!(
        lenses(&mut client, &apple)[0]["command"]["title"],
        "1 page under Fruit/Apple"
    );
    // A page with nothing under it and a journal get no lens.
    assert_eq!(
        lenses(&mut client, &garden.uri("pages/Fruit___Pear.md")),
        json!([])
    );
    assert_eq!(
        lenses(&mut client, &garden.uri("journals/2026_01_02.md")),
        json!([])
    );
    assert_eq!(
        pages(&mut client, &garden, &garden.uri("pages/Fruit___Pear.md")),
        vec![]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn with_files_the_lens_counts_only_the_pages_with_a_file() {
    let garden = Garden::copy();
    let config = std::fs::read_to_string(garden.path("logseq/config.edn")).unwrap();
    let config = config.trim_end().trim_end_matches('}').to_owned()
        + "\n :lsg/hierarchy-rows :with-files}\n";
    garden.write("logseq/config.edn", &config);
    let mut client = Client::start(&garden, Options::default());
    let fruit = garden.uri("pages/Fruit.md");
    assert_eq!(
        lenses(&mut client, &fruit)[0]["command"]["title"],
        "2 pages under Fruit"
    );
    let names: Vec<String> = pages(&mut client, &garden, &fruit)
        .into_iter()
        .map(|page| page.0)
        .collect();
    assert_eq!(names, ["Fruit/Apple", "Fruit/Pear"]);
    assert_eq!(client.shutdown().code(), Some(0));
}
