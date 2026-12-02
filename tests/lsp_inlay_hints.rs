//! End-to-end tests of inlay hints after block references in `lsg lsp`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";
const PEAR: &str = "pages/Fruit___Pear.md";

/// The line, character and label of each hint of a whole document.
fn hints(client: &mut Client, uri: &str) -> Vec<(u64, u64, String)> {
    let answer = client.request(
        "textDocument/inlayHint",
        json!({
            "textDocument": {"uri": uri},
            "range": {
                "start": {"line": 0, "character": 0},
                "end": {"line": 1000, "character": 0},
            },
        }),
    );
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|hint| {
            assert_eq!(hint["paddingLeft"], true, "{hint}");
            (
                hint["position"]["line"].as_u64().unwrap(),
                hint["position"]["character"].as_u64().unwrap(),
                hint["label"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_server_advertises_inlay_hints() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    assert_eq!(
        client.initialize_result["capabilities"]["inlayHintProvider"],
        true
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_hint_follows_each_block_reference_and_embed() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    // `- Compare with ((66f1a2b0-0000-4000-8000-000000000001)).` on line 5.
    assert_eq!(
        hints(&mut client, &garden.uri(PEAR)),
        [(
            5,
            "- Compare with ((66f1a2b0-0000-4000-8000-000000000001))".len() as u64,
            "An apple is red or green.".to_owned()
        )]
    );
    // The embed on line 6 gets the block's text; the reference to a block that is gone on
    // line 14 gets nothing.
    assert_eq!(
        hints(&mut client, &garden.uri(RECIPES)),
        [(
            6,
            "\t\t- {{embed ((66f1a2b0-0000-4000-8000-000000000002))}}".len() as u64,
            "Store apart from [[Fruit/Pear]].".to_owned()
        )]
    );
    assert!(hints(&mut client, &garden.uri("pages/Fruit.md")).is_empty());
    assert!(hints(&mut client, &garden.uri("pages/No Such Page.md")).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_hint_covers_only_the_requested_range() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let range = |start: u64, end: u64| -> Value {
        json!({
            "textDocument": {"uri": garden.uri(PEAR)},
            "range": {
                "start": {"line": start, "character": 0},
                "end": {"line": end, "character": 0},
            },
        })
    };
    let inside = client.request("textDocument/inlayHint", range(5, 6));
    assert_eq!(inside.as_array().map(Vec::len), Some(1), "{inside}");
    let before = client.request("textDocument/inlayHint", range(0, 5));
    assert_eq!(before.as_array().map(Vec::len), Some(0), "{before}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn hints_read_unsaved_edits_of_both_pages() {
    let garden = Garden::copy();
    let options = Options {
        utf8: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let pear = garden.uri(PEAR);
    let apple = garden.uri("pages/Fruit___Apple.md");

    // A reference typed after text that takes two UTF-16 units for one character.
    let text = garden.read(PEAR);
    client.open(&pear, &text);
    let line = "- 🍎 ((66f1a2b0-0000-4000-8000-000000000001))";
    client.replace(
        &pear,
        2,
        &text,
        "- Compare with",
        &format!("{line}\n- Compare with"),
    );
    let found = hints(&mut client, &pear);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(
        found[0],
        (
            5,
            line.encode_utf16().count() as u64,
            "An apple is red or green.".to_owned()
        )
    );

    // The referenced block changes in another unsaved buffer.
    let text = garden.read("pages/Fruit___Apple.md");
    client.open(&apple, &text);
    client.replace(
        &apple,
        2,
        &text,
        "An apple is red or green.",
        "## An apple is gold.",
    );
    let found = hints(&mut client, &pear);
    let labels: Vec<&str> = found.iter().map(|hint| hint.2.as_str()).collect();
    assert_eq!(labels, ["An apple is gold.", "An apple is gold."]);
    assert_eq!(client.shutdown().code(), Some(0));
}
