//! End-to-end tests of `lsg.linkedReferences`, which answers with the blocks that name a page,
//! each with its children as its page holds them, for an editor to show and write back.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::json;

#[test]
fn the_answer_gives_each_block_that_names_the_page_with_its_children() {
    let garden = Garden::copy();
    garden.write("pages/Linked Target.md", "- The page itself\n");
    garden.write(
        "pages/Linked Source.md",
        "- Trip\n\t- Plan [[Linked Target]]\n\t\t- book it\n- Unrelated\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let answer = client
        .request_raw(
            "workspace/executeCommand",
            json!({
                "command": "lsg.linkedReferences",
                "arguments": [garden.uri("pages/Linked Target.md")],
            }),
        )
        .unwrap();
    assert_eq!(
        answer,
        json!({
            "title": "Linked Target",
            "count": 1,
            "blocks": [{
                "uri": garden.uri("pages/Linked Source.md"),
                "page": "Linked Source",
                "breadcrumb": ["Trip"],
                "start": 1,
                "lines": ["\t- Plan [[Linked Target]]", "\t\t- book it"],
            }],
        })
    );
}

#[test]
fn a_file_outside_the_garden_has_no_linked_references() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = client
        .request_raw(
            "workspace/executeCommand",
            json!({
                "command": "lsg.linkedReferences",
                "arguments": ["file:///nowhere/page.md"],
            }),
        )
        .unwrap();
    assert_eq!(answer, json!({"title": "", "count": 0, "blocks": []}));
}
