//! End-to-end tests of `lsg.setPriority`: the block at a position, or every block of a range,
//! gets `[#A]`, `[#B]` or `[#C]`, as Logseq's `/A`, `/B` and `/C` commands write it.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";

/// Run `lsg.setPriority` with `priority` at `inside` characters into the first `needle` of
/// `text`.
fn set(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    inside: usize,
    priority: &str,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.setPriority",
            "arguments": [{
                "textDocument": {"uri": uri},
                "position": client::position_of(text, needle, inside, client.utf8),
                "priority": priority,
            }],
        }),
    )
}

/// Run `lsg.setPriority` with `priority` on the range from the start of `first` to the start
/// of `end` in `text`.
fn set_range(
    client: &mut Client,
    uri: &str,
    text: &str,
    first: &str,
    end: &str,
    priority: &str,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.setPriority",
            "arguments": [{
                "textDocument": {"uri": uri},
                "range": {
                    "start": client::position_of(text, first, 0, client.utf8),
                    "end": client::position_of(text, end, 0, client.utf8),
                },
                "priority": priority,
            }],
        }),
    )
}

fn edits_asked(client: &Client) -> usize {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .count()
}

/// The params of the `workspace/applyEdit` request the server sent after `earlier` others.
fn edit_asked(client: &Client, earlier: usize) -> Value {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .nth(earlier)
        .unwrap_or_else(|| panic!("the server asked for no edit after {earlier} others"))["params"]
        .clone()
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
            .contains(&json!("lsg.setPriority")),
        "{commands}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_in_a_closed_file_gets_a_priority_and_then_another() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let steps = [
        ("B", Value::Null, "- [#B] Pear tart\n"),
        ("A", json!("B"), "- [#A] Pear tart\n"),
    ];
    for (step, (priority, from, line)) in steps.into_iter().enumerate() {
        let text = garden.read(RECIPES);
        let answer = set(&mut client, &uri, &text, "Pear tart", 2, priority).unwrap();
        let title = format!("Set priority {priority}");
        assert_eq!(
            answer,
            json!({"from": from, "to": priority, "title": title})
        );
        let params = edit_asked(&client, step);
        assert_eq!(params["label"], title);
        assert!(params["edit"]["documentChanges"][0]["textDocument"]["version"].is_null());
        client.apply_edit(&params["edit"]);
        client.files_changed(&[(&uri, 2)]);
        let written = garden.read(RECIPES);
        assert!(written.contains(line), "{written}");
        assert!(written.contains("Pear tart\n  type:: recipe\n\t- {{embed"));
    }
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn every_block_of_a_range_in_an_open_buffer_gets_the_priority_in_one_edit() {
    let garden = Garden::copy();
    let mut client = Client::start(
        &garden,
        Options {
            utf8: false,
            ..Options::default()
        },
    );
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let edited = client.replace(&uri, 3, &text, "- Ideas", "- TODO 🍎 Ideas");
    let answer = set_range(
        &mut client,
        &uri,
        &edited,
        "- TODO 🍎 Ideas",
        "\t- `[[Inside Code]]`",
        "C",
    )
    .unwrap();
    assert_eq!(
        answer,
        json!({
            "steps": [
                {"from": null, "to": "C", "title": "Set priority C"},
                {"from": null, "to": "C", "title": "Set priority C"},
                {"from": null, "to": "C", "title": "Set priority C"},
            ],
            "title": "Set priority C on 3 blocks",
        })
    );
    assert_eq!(edits_asked(&client), 1);
    let params = edit_asked(&client, 0);
    assert_eq!(params["label"], "Set priority C on 3 blocks");
    let change = &params["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["version"], 3);
    let line = edited
        .lines()
        .position(|line| line.contains("TODO 🍎 Ideas"))
        .unwrap();
    let insert = |line: usize, character: u32| {
        json!({
            "range": {
                "start": {"line": line, "character": character},
                "end": {"line": line, "character": character},
            },
            "newText": "[#C] ",
        })
    };
    assert_eq!(
        change["edits"],
        json!([insert(line, 7), insert(line + 1, 3), insert(line + 2, 3)])
    );

    // A block that has the priority already stays out of the edit.
    let marked = client.replace(&uri, 4, &edited, "- TODO 🍎 Ideas", "- TODO [#C] 🍎 Ideas");
    let answer = set_range(
        &mut client,
        &uri,
        &marked,
        "- TODO [#C]",
        "\t- A reference",
        "C",
    )
    .unwrap();
    assert_eq!(answer["title"], "Set priority C");
    assert_eq!(
        edit_asked(&client, 1)["edit"]["documentChanges"][0]["edits"],
        json!([insert(line + 1, 3)])
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_priority_that_is_set_already_is_refused_with_a_message() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let edited = client.replace(&uri, 2, &text, "- Pear tart", "- [#A] Pear tart");
    let error =
        set(&mut client, &uri, &edited, "Pear tart", 0, "A").expect_err("the block has priority A");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("has priority A already"),
        "{error}"
    );
    let shown = client.wait_for_notification("window/showMessage");
    assert_eq!(shown["message"], error["message"]);

    let error = set_range(
        &mut client,
        &uri,
        &edited,
        "- [#A] Pear",
        "\t- {{embed [[Fruit/Pear",
        "A",
    )
    .expect_err("every block of the range has priority A");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("has priority A already"),
        "{error}"
    );
    assert_eq!(edits_asked(&client), 0);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_position_without_text_or_another_letter_is_refused() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let error = set(&mut client, &uri, &text, "type:: [[Category]]", 2, "A")
        .expect_err("the page properties are in no block");
    assert!(
        error["message"].as_str().unwrap().contains("in no block"),
        "{error}"
    );

    client.open(&uri, &text);
    let edited = client.replace(&uri, 2, &text, "- Ideas", "-\n- ```rust\n  ```\n- Ideas");
    let error = set(&mut client, &uri, &edited, "```rust", 0, "B").expect_err("a code block");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("no text to mark"),
        "{error}"
    );

    let error = set(&mut client, &uri, &edited, "- Ideas", 2, "D").expect_err("the letter D");
    assert!(
        error["message"].as_str().unwrap().contains("A, B or C"),
        "{error}"
    );
    let outside = client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.setPriority",
            "arguments": [{
                "textDocument": {"uri": "file:///nowhere/pages/None.md"},
                "position": {"line": 0, "character": 0},
                "priority": "A",
            }],
        }),
    );
    assert!(outside.is_err());
    assert_eq!(edits_asked(&client), 0);
    assert_eq!(client.shutdown().code(), Some(0));
}
