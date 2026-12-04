//! End-to-end tests of folding ranges, document symbols and workspace symbols in `lsg lsp`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";

fn folds(client: &mut Client, uri: &str) -> Vec<(u64, u64, Value, Value)> {
    let answer = client.request(
        "textDocument/foldingRange",
        json!({"textDocument": {"uri": uri}}),
    );
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|range| {
            (
                range["startLine"].as_u64().unwrap(),
                range["endLine"].as_u64().unwrap(),
                range["kind"].clone(),
                range["collapsedText"].clone(),
            )
        })
        .collect()
}

fn names(symbols: &Value) -> Vec<&str> {
    symbols
        .as_array()
        .unwrap_or_else(|| panic!("{symbols}"))
        .iter()
        .map(|symbol| symbol["name"].as_str().unwrap())
        .collect()
}

#[test]
fn the_server_advertises_folding_and_symbols() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    let capabilities = &client.initialize_result["capabilities"];
    assert_eq!(capabilities["foldingRangeProvider"], true);
    assert_eq!(capabilities["documentSymbolProvider"], true);
    assert_eq!(capabilities["workspaceSymbolProvider"], true);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn folding_ranges_follow_the_outline() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let ranges = folds(&mut client, &garden.uri(RECIPES));
    let spans: Vec<_> = ranges
        .iter()
        .map(|(start, end, ..)| (*start, *end))
        .collect();
    // Apple cake with its children, Peel with its embed, Pear tart, Ideas.
    assert_eq!(spans, [(2, 7), (5, 6), (8, 11), (12, 15)]);
    assert_eq!(ranges[0].3, "Apple cake #[[multi word]] #sweet");
    assert!(ranges.iter().all(|range| range.2.is_null()));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn collapsed_blocks_are_regions_and_one_line_blocks_do_not_fold() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Plans.md");
    client.open(
        &uri,
        "- Plan\n  collapsed:: true\n\t- Step\n- Open\n\t- Child\n- One\n- Two\n",
    );
    let ranges = folds(&mut client, &uri);
    assert_eq!(ranges.len(), 2, "{ranges:?}");
    assert_eq!((ranges[0].0, ranges[0].2.as_str()), (0, Some("region")));
    assert_eq!((ranges[1].0, ranges[1].2.is_null()), (3, true));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn each_drawer_folds_as_a_region() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Notes.md");
    client.open(
        &uri,
        "- TODO Pick [[Pear]]\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 15:20:11]\n  :END:\n- Wash\n\t- Rinse\n\t  :notes:\n\t  see [[Pear]]\n\t  :END:\n",
    );
    let ranges = folds(&mut client, &uri);
    let spans: Vec<_> = ranges
        .iter()
        .map(|(start, end, kind, text)| (*start, *end, kind.as_str(), text.as_str()))
        .collect();
    assert_eq!(
        spans,
        [
            (0, 3, None, Some("TODO Pick [[Pear]]")),
            (1, 3, Some("region"), Some(":LOGBOOK:")),
            (4, 8, None, Some("Wash")),
            (5, 8, None, Some("Rinse")),
            (6, 8, Some("region"), Some(":notes:")),
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn folding_reads_an_unsaved_edit() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let before = folds(&mut client, &uri).len();
    client.replace(
        &uri,
        2,
        &text,
        "- Ideas\n",
        "- Ideas\n\t- More\n\t\t- Deeper\n",
    );
    let ranges = folds(&mut client, &uri);
    assert_eq!(ranges.len(), before + 1, "{ranges:?}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn document_symbols_list_the_outline() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = client.request(
        "textDocument/documentSymbol",
        json!({"textDocument": {"uri": garden.uri(RECIPES)}}),
    );
    assert_eq!(
        names(&answer),
        ["Apple cake #[[multi word]] #sweet", "Pear tart", "Ideas"]
    );
    assert_eq!(
        names(&answer[0]["children"]),
        [
            "Peel four [[Malus]] from the cellar.",
            "Café 🍎 notes: see [[Fruit/Apple]] and [the pear page]([[Fruit/Pear]])."
        ]
    );
    // String for an ordinary block.
    assert_eq!(answer[0]["kind"], 15);
    assert_eq!(answer[0]["range"]["start"]["line"], 2);
    assert_eq!(answer[0]["range"]["end"]["line"], 7);
    assert_eq!(answer[0]["selectionRange"]["end"]["line"], 2);

    let uri = garden.uri("pages/Plans.md");
    client.open(&uri, "- ## Plan\n\t- Step\n-\n");
    let answer = client.request(
        "textDocument/documentSymbol",
        json!({"textDocument": {"uri": uri}}),
    );
    assert_eq!(names(&answer), ["Plan", "(empty block)"]);
    // Namespace for a heading, String for its child.
    assert_eq!(answer[0]["kind"], 3);
    assert_eq!(answer[0]["children"][0]["kind"], 15);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn workspace_symbols_find_a_page_by_alias() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = client.request("workspace/symbol", json!({"query": "pomme"}));
    let first = &answer[0];
    assert_eq!(first["name"], "Fruit/Apple", "{answer}");
    assert_eq!(first["containerName"], "Pomme");
    // File for a page.
    assert_eq!(first["kind"], 1);
    assert_eq!(
        first["location"]["uri"],
        garden.uri("pages/Fruit___Apple.md")
    );
    assert_eq!(first["location"]["range"]["start"]["line"], 0);

    let answer = client.request("workspace/symbol", json!({"query": "jan 2"}));
    let journal = answer
        .as_array()
        .unwrap()
        .iter()
        .find(|symbol| symbol["name"] == "Jan 2nd, 2026")
        .unwrap_or_else(|| panic!("{answer}"));
    // Event for a journal.
    assert_eq!(journal["kind"], 24);
    assert_eq!(client.shutdown().code(), Some(0));
}
