//! End-to-end tests of `lsg.blockReference`: the reference to the block at a position, with
//! a new `id::` line for a block that writes none.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const APPLE: &str = "pages/Fruit___Apple.md";
const RECIPES: &str = "pages/Recipes.md";
const RED: &str = "66f1a2b0-0000-4000-8000-000000000001";
const KEEPS: &str = "- Keeps for months in a cool cellar.\n";

/// Run `lsg.blockReference` at `inside` characters into the first `needle` of `text`.
fn reference(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    inside: usize,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.blockReference",
            "arguments": [{
                "textDocument": {"uri": uri},
                "position": client::position_of(text, needle, inside, client.utf8),
            }],
        }),
    )
}

fn asked_for_an_edit(client: &Client) -> bool {
    client
        .server_requests
        .iter()
        .any(|request| request["method"] == "workspace/applyEdit")
}

#[test]
fn the_server_advertises_the_command() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands
            .as_array()
            .unwrap()
            .contains(&json!("lsg.blockReference")),
        "{commands}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_with_an_id_gives_its_reference_and_no_edit() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let text = garden.read(APPLE);
    // From the block's first line and from its last property line, in a file that is not
    // open.
    for needle in ["An apple", "colour:: red"] {
        let answer = reference(&mut client, &garden.uri(APPLE), &text, needle, 3).unwrap();
        assert_eq!(
            answer,
            json!({
                "id": RED,
                "reference": format!("(({RED}))"),
                "embed": format!("{{{{embed (({RED}))}}}}"),
                "wroteId": false,
            })
        );
    }
    assert!(!asked_for_an_edit(&client));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_without_an_id_in_an_open_buffer_gets_one_at_the_buffer_version() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let apple = garden.uri(APPLE);
    let text = garden.read(APPLE);
    client.open(&apple, &text);
    let edited = client.replace(&apple, 7, &text, "- Keeps", "- New first\n- Keeps");
    let answer = reference(&mut client, &apple, &edited, "cool cellar", 0).unwrap();
    let id = answer["id"].as_str().unwrap().to_owned();
    assert_eq!(answer["reference"], format!("(({id}))"));
    assert_eq!(answer["wroteId"], true);
    let params = client.wait_for_server_request("workspace/applyEdit");
    let change = &params["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["uri"], apple);
    assert_eq!(change["textDocument"]["version"], 7);
    let line = edited
        .lines()
        .position(|line| line.starts_with("- Keeps"))
        .unwrap();
    assert_eq!(
        change["edits"][0],
        json!({
            "range": {
                "start": {"line": line + 1, "character": 0},
                "end": {"line": line + 1, "character": 0},
            },
            "newText": format!("  id:: {id}\n"),
        })
    );

    // Once the buffer holds the line, the block gives the same id and no edit.
    let with_id = client.replace(&apple, 8, &edited, KEEPS, &format!("{KEEPS}  id:: {id}\n"));
    let again = reference(&mut client, &apple, &with_id, "cool cellar", 0).unwrap();
    assert_eq!(again["id"], id.as_str());
    assert_eq!(again["wroteId"], false);
    let edits = client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .count();
    assert_eq!(edits, 1);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_nested_block_in_a_closed_file_gets_its_id_at_utf16_positions() {
    let garden = Garden::copy();
    let mut client = Client::start(
        &garden,
        Options {
            utf8: false,
            ..Options::default()
        },
    );
    let text = garden.read(RECIPES);
    // After the emoji, which is one character and two UTF-16 units.
    let answer = reference(&mut client, &garden.uri(RECIPES), &text, "🍎 notes", 3).unwrap();
    let id = answer["id"].as_str().unwrap().to_owned();
    assert_eq!(answer["wroteId"], true);
    let params = client.wait_for_server_request("workspace/applyEdit");
    let change = &params["edit"]["documentChanges"][0];
    assert!(change["textDocument"]["version"].is_null());
    client.apply_edit(&params["edit"]);
    let written = garden.read(RECIPES);
    assert!(
        written.contains(&format!(
            "[the pear page]([[Fruit/Pear]]).\n\t  id:: {id}\n- Pear tart"
        )),
        "{written}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_position_outside_a_block_is_refused_with_a_message() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let text = garden.read(APPLE);
    // The page properties come before the first block.
    let refused = reference(&mut client, &garden.uri(APPLE), &text, "alias::", 2);
    let error = refused.expect_err("the page properties are in no block");
    assert!(
        error["message"].as_str().unwrap().contains("in no block"),
        "{error}"
    );
    let shown = client.wait_for_notification("window/showMessage");
    assert_eq!(shown["message"], error["message"]);
    assert!(!asked_for_an_edit(&client));

    let outside = client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.blockReference",
            "arguments": [{
                "textDocument": {"uri": "file:///nowhere/pages/None.md"},
                "position": {"line": 0, "character": 0},
            }],
        }),
    );
    assert!(outside.is_err(), "{outside:?}");
    let no_argument = client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.blockReference", "arguments": []}),
    );
    assert!(no_argument.is_err(), "{no_argument:?}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_gives_every_block_as_logseq_copies_a_selection_and_writes_missing_ids_in_one_edit() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(APPLE);
    let text = garden.read(APPLE);
    let answer = client
        .request_raw(
            "workspace/executeCommand",
            json!({
                "command": "lsg.blockReference",
                "arguments": [{
                    "textDocument": {"uri": uri},
                    "range": {
                        "start": client::position_of(&text, "- An apple", 0, client.utf8),
                        "end": client::position_of(&text, "\t  id:: ", 0, client.utf8),
                    },
                }],
            }),
        )
        .unwrap();
    let ids = answer["ids"].as_array().unwrap();
    assert_eq!(ids.len(), 3, "{answer}");
    let keeps = ids[1].as_str().unwrap();
    let store = "66f1a2b0-0000-4000-8000-000000000002";
    assert_eq!(ids[0], RED);
    assert_eq!(ids[2], store);
    assert_eq!(
        answer["reference"],
        format!("- (({RED}))\n\n- (({keeps}))\n\n\t- (({store}))")
    );
    assert_eq!(
        answer["embed"],
        format!(
            "{{{{embed (({RED}))}}}}\n\n{{{{embed (({keeps}))}}}}\n\n{{{{embed (({store}))}}}}"
        )
    );
    assert_eq!(answer["wroteIds"], 1);
    let params = client
        .server_requests
        .iter()
        .find(|request| request["method"] == "workspace/applyEdit")
        .expect("the server asked for no edit")["params"]
        .clone();
    assert_eq!(params["label"], "Write the block id");
    client.apply_edit(&params["edit"]);
    let written = garden.read(APPLE);
    assert!(
        written.contains(&format!("{KEEPS}  id:: {keeps}\n\t- Store")),
        "{written}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_without_a_block_is_refused() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(APPLE);
    let text = garden.read(APPLE);
    let error = client
        .request_raw(
            "workspace/executeCommand",
            json!({
                "command": "lsg.blockReference",
                "arguments": [{
                    "textDocument": {"uri": uri},
                    "range": {
                        "start": client::position_of(&text, "alias::", 0, client.utf8),
                        "end": client::position_of(&text, "tags::", 0, client.utf8),
                    },
                }],
            }),
        )
        .expect_err("the page properties hold no block");
    assert!(
        error["message"].as_str().unwrap().contains("no block"),
        "{error}"
    );
    assert!(!asked_for_an_edit(&client));
    assert_eq!(client.shutdown().code(), Some(0));
}
