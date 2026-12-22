//! End-to-end tests of document and range formatting in `lsg lsp`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn edits(answer: &Value) -> Vec<(u64, u64, u64, u64, String)> {
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|edit| {
            let range = &edit["range"];
            (
                range["start"]["line"].as_u64().unwrap(),
                range["start"]["character"].as_u64().unwrap(),
                range["end"]["line"].as_u64().unwrap(),
                range["end"]["character"].as_u64().unwrap(),
                edit["newText"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_server_advertises_document_and_range_formatting() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    let capabilities = &client.initialize_result["capabilities"];
    assert_eq!(capabilities["documentFormattingProvider"], true);
    assert_eq!(capabilities["documentRangeFormattingProvider"], true);
    assert!(capabilities["documentOnTypeFormattingProvider"].is_null());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn formatting_aligns_a_table_inside_a_bullet_and_keeps_its_tab() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Tables.md");
    client.open(
        &uri,
        "- Fruit\n\t- | Name | Colour |\n\t  | Apple | red |\n",
    );
    let answer = client.request(
        "textDocument/formatting",
        json!({"textDocument": {"uri": uri}, "options": {"tabSize": 2, "insertSpaces": true}}),
    );
    assert_eq!(
        edits(&answer),
        [
            (1, 0, 1, 20, "\t- | Name  | Colour |".to_owned()),
            (2, 0, 2, 18, "\t  | Apple | red    |".to_owned()),
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn range_formatting_aligns_only_the_table_in_the_range() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Tables.md");
    client.open(
        &uri,
        "- | a | bb |\n  | ccc | d |\n- between\n- | e | ff |\n  | ggg | h |\n",
    );
    let answer = client.request(
        "textDocument/rangeFormatting",
        json!({
            "textDocument": {"uri": uri},
            "range": {"start": {"line": 4, "character": 3}, "end": {"line": 4, "character": 5}},
            "options": {"tabSize": 4, "insertSpaces": false},
        }),
    );
    let found = edits(&answer);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|edit| edit.0 >= 3), "{found:?}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn formatting_a_formatted_page_returns_no_edit() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Recipes.md");
    let answer = client.request(
        "textDocument/formatting",
        json!({"textDocument": {"uri": uri}, "options": {"tabSize": 2, "insertSpaces": true}}),
    );
    assert_eq!(answer, json!([]));
    assert_eq!(client.shutdown().code(), Some(0));
}
