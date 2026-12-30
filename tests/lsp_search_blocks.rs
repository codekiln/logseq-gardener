//! End-to-end tests of `lsg.searchBlocks`, which finds the blocks whose text holds typed
//! words, each under its page and parent blocks, as Logseq's search box does.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const ROOF: &str = "pages/Roof.md";
const SHED: &str = "pages/Shed.md";

/// Run `lsg.searchBlocks` with `arguments` and return its answer.
fn search(client: &mut Client, arguments: Value) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.searchBlocks", "arguments": arguments}),
    )
}

#[test]
fn the_answer_shows_each_block_under_its_page_and_parents() {
    let garden = Garden::copy();
    garden.write(
        ROOF,
        "- Plans\n  - Meeting notes\n    We chose the zinc roof.\n",
    );
    garden.write(SHED, "- A zinc shed\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = search(&mut client, json!([{"query": "chose zinc"}])).unwrap();
    assert_eq!(
        answer,
        json!([{
            "uri": garden.uri(ROOF),
            "range": {
                "start": {"line": 1, "character": 0},
                "end": {"line": 1, "character": 17},
            },
            "page": "Roof",
            "parents": ["Plans"],
            "text": "Meeting notes\nWe chose the zinc roof.",
            "currentPage": false,
        }])
    );
    // The blocks of the page the search starts from come first.
    let answer = search(
        &mut client,
        json!([{"query": "zinc", "textDocument": {"uri": garden.uri(SHED)}}]),
    )
    .unwrap();
    assert_eq!(answer[0]["page"], json!("Shed"));
    assert_eq!(answer[0]["currentPage"], json!(true));
    assert_eq!(answer[1]["currentPage"], json!(false));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_edited_buffer_counts_before_it_is_saved() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    client.open(&garden.uri(SHED), "- Paint the quokka shed\n");
    let answer = search(&mut client, json!([{"query": "quokka"}])).unwrap();
    assert_eq!(answer[0]["uri"], json!(garden.uri(SHED)));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_missing_query_is_an_error() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let error = search(&mut client, json!([])).unwrap_err();
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("lsg.searchBlocks takes one argument with a query")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
