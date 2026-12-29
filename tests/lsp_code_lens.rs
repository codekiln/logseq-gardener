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
    // A page with nothing under it and a journal get no namespace lens. Pear's first block
    // has a lens of its own, since a block references it.
    let pear = lenses(&mut client, &garden.uri("pages/Fruit___Pear.md"));
    assert!(
        pear.as_array()
            .unwrap()
            .iter()
            .all(|lens| lens["command"]["command"] != "lsg.namespacePages"),
        "{pear}"
    );
    let journal = lenses(&mut client, &garden.uri("journals/2026_01_02.md"));
    assert!(
        journal
            .as_array()
            .unwrap()
            .iter()
            .all(|lens| lens["command"]["command"] != "lsg.namespacePages"),
        "{journal}"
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

const TARGET: &str = "66f1a2b0-0000-4000-8000-0000000000aa";

/// The title, start line and argument of each block reference lens of a document.
fn block_lenses(client: &mut Client, uri: &str) -> Vec<(String, u64, String)> {
    lenses(client, uri)
        .as_array()
        .unwrap()
        .iter()
        .filter(|lens| lens["command"]["command"] == "lsg.blockReferences")
        .map(|lens| {
            (
                lens["command"]["title"].as_str().unwrap().to_owned(),
                lens["range"]["start"]["line"].as_u64().unwrap(),
                lens["command"]["arguments"][0].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// A garden with a page whose second block has an id that `Uses` references twice in one
/// block and embeds in another, and whose first block has an id no one references.
fn referenced_garden() -> Garden {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Target.md",
        &format!(
            "- Nobody points here\n  id:: 66f1a2b0-0000-4000-8000-0000000000bb\n- Keep the receipts\n  id:: {TARGET}\n"
        ),
    );
    garden.write(
        "pages/Uses.md",
        &format!("- See (({TARGET})) and again (({TARGET}))\n- {{{{embed (({TARGET}))}}}}\n"),
    );
    garden
}

#[test]
fn a_referenced_block_gets_a_lens_that_counts_the_blocks_that_reference_it() {
    let garden = referenced_garden();
    let mut client = Client::start(&garden, Options::default());
    let target = garden.uri("pages/Target.md");
    // Two blocks reference the block, one of them twice; Logseq counts blocks.
    assert_eq!(
        block_lenses(&mut client, &target),
        vec![("2 references".to_owned(), 2, TARGET.to_owned())]
    );
    // The page that only references gets no lens.
    assert_eq!(lenses(&mut client, &garden.uri("pages/Uses.md")), json!([]));

    // The lens command lists every reference and embed.
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.blockReferences", "arguments": [TARGET]}),
    );
    let lines: Vec<u64> = answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|location| location["range"]["start"]["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [0, 0, 1]);
    assert_eq!(
        client.request(
            "workspace/executeCommand",
            json!({"command": "lsg.blockReferences", "arguments": ["66f1a2b0-0000-4000-8000-0000000000bb"]}),
        ),
        json!([])
    );

    // The hover counts blocks too.
    let uses = garden.uri("pages/Uses.md");
    let text = garden.read("pages/Uses.md");
    let at = client.at(&uses, &text, TARGET, 2);
    let hover = client.request("textDocument/hover", at);
    let value = hover["contents"]["value"].as_str().unwrap();
    assert!(value.trim_end().ends_with("2 references"), "{value}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_unsaved_reference_changes_the_count_and_asks_for_lenses_again() {
    let garden = referenced_garden();
    garden.write("pages/Later.md", "- Nothing yet\n");
    let mut client = Client::start(&garden, Options::default());
    let target = garden.uri("pages/Target.md");
    client.open(&target, &garden.read("pages/Target.md"));
    assert_eq!(block_lenses(&mut client, &target)[0].0, "2 references");

    let later = garden.uri("pages/Later.md");
    let text = garden.read("pages/Later.md");
    client.open(&later, &text);
    client.replace(
        &later,
        2,
        &text,
        "Nothing yet",
        &format!("Now (({TARGET}))"),
    );
    client.wait_for_server_request("workspace/codeLens/refresh");
    assert_eq!(block_lenses(&mut client, &target)[0].0, "3 references");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_lens_of_a_nested_block_starts_at_its_bullet() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Target.md",
        &format!("- Parent\n\t- Child\n\t  id:: {TARGET}\n"),
    );
    garden.write("pages/Uses.md", &format!("- (({TARGET}))\n"));
    let mut client = Client::start(&garden, Options::default());
    let answer = lenses(&mut client, &garden.uri("pages/Target.md"));
    assert_eq!(
        answer[0]["range"]["start"],
        json!({"line": 1, "character": 1}),
        "{answer}"
    );
    assert_eq!(answer[0]["command"]["title"], "1 reference");
    assert_eq!(client.shutdown().code(), Some(0));
}
