//! End-to-end tests of `lsg.indentBlocks`: the server answers with the lines that move a block,
//! or the blocks of a range, one level in or out, and sends no edit of its own.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const PAGE: &str = "pages/Outline scratch.md";

/// Open `text` as a page and run `lsg.indentBlocks` on the lines from `top` to `bottom`,
/// counted from 0, with `extra` added to the argument.
fn indent(
    garden: &Garden,
    text: &str,
    top: u32,
    bottom: u32,
    indent: bool,
    extra: Value,
) -> (Client, Value) {
    garden.write(PAGE, text);
    let mut client = Client::start(garden, Options::default());
    let uri = garden.uri(PAGE);
    client.open(&uri, text);
    let mut argument = json!({"textDocument": {"uri": uri}, "indent": indent});
    if top == bottom {
        argument["position"] = json!({"line": top, "character": 0});
    } else {
        argument["range"] = json!({
            "start": {"line": top, "character": 0},
            "end": {"line": bottom, "character": 0},
        });
    }
    if let Value::Object(extra) = extra {
        for (key, value) in extra {
            argument[key] = value;
        }
    }
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.indentBlocks", "arguments": [argument]}),
    );
    (client, answer)
}

/// `text`'s lines after the answer replaces some of them.
fn applied(text: &str, answer: &Value) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let start = usize::try_from(answer["start"].as_u64().unwrap()).unwrap();
    let end = usize::try_from(answer["end"].as_u64().unwrap()).unwrap();
    let new = answer["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| line.as_str().unwrap().to_owned());
    lines.splice(start..end, new);
    lines
}

fn no_edit_sent(client: &Client) {
    assert!(
        !client
            .server_requests
            .iter()
            .any(|request| request["method"] == "workspace/applyEdit"),
        "{:?}",
        client.server_requests
    );
}

#[test]
fn the_server_offers_the_command_and_indents_a_block_with_its_child() {
    let garden = Garden::copy();
    let text = "- Apple\n- Pear\n\t- Asian\n";
    let (client, answer) = indent(&garden, text, 1, 1, true, json!({}));
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands
            .as_array()
            .unwrap()
            .contains(&json!("lsg.indentBlocks")),
        "{commands}"
    );
    assert_eq!(answer["start"], 1);
    assert_eq!(answer["end"], 3);
    assert_eq!(answer["lines"], json!(["\t- Pear", "\t\t- Asian"]));
    assert_eq!(answer["line"], 1);
    assert_eq!(answer["moved"], 0);
    no_edit_sent(&client);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn indenting_under_a_collapsed_block_opens_it() {
    let garden = Garden::copy();
    let text = "- Apple\n  collapsed:: true\n\t- Kiwi\n- Pear\n";
    let (client, answer) = indent(&garden, text, 3, 3, true, json!({}));
    assert_eq!(applied(text, &answer), ["- Apple", "\t- Kiwi", "\t- Pear"]);
    assert_eq!(answer["moved"], -1);
    assert_eq!(answer["line"], 2);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn outdenting_follows_logical_outdenting() {
    let garden = Garden::copy();
    let text = "- Apple\n\t- Kiwi\n\t- Pear\n";
    let (client, direct) = indent(&garden, text, 1, 1, false, json!({}));
    assert_eq!(applied(text, &direct), ["- Apple", "- Kiwi", "\t- Pear"]);
    assert_eq!(client.shutdown().code(), Some(0));
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :editor/logical-outdenting? true}\n",
    );
    let (client, logical) = indent(&garden, text, 1, 1, false, json!({}));
    assert_eq!(applied(text, &logical), ["- Apple", "\t- Pear", "- Kiwi"]);
    assert_eq!(logical["line"], 2);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_indents_each_block_it_starts() {
    let garden = Garden::copy();
    let text = "- Apple\n- Pear\n- Plum\n";
    let (client, answer) = indent(&garden, text, 1, 2, true, json!({}));
    assert_eq!(applied(text, &answer), ["- Apple", "\t- Pear", "\t- Plum"]);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn spaces_indent_when_the_editor_asks_for_them() {
    let garden = Garden::copy();
    let text = "- Apple\n- Pear\n";
    let options = json!({"options": {"tabSize": 2, "insertSpaces": true}});
    let (client, answer) = indent(&garden, text, 1, 1, true, options);
    assert_eq!(applied(text, &answer), ["- Apple", "  - Pear"]);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_line_in_no_block_gets_null() {
    let garden = Garden::copy();
    let text = "title:: Outline scratch\n\n- code\n  ```\n  - not a block\n  ```\n";
    let (client, properties) = indent(&garden, text, 0, 0, true, json!({}));
    assert_eq!(properties, Value::Null);
    assert_eq!(client.shutdown().code(), Some(0));
    let (client, fenced) = indent(&garden, text, 4, 4, true, json!({}));
    assert_eq!(fenced, Value::Null);
    no_edit_sent(&client);
    assert_eq!(client.shutdown().code(), Some(0));
}
