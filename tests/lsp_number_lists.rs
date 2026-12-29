//! End-to-end tests of `lsg.toggleNumberList`: the block at a position, or every block of a
//! range, gets `logseq.order-list-type:: number` or loses it, as Logseq's `t n` does.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";

/// Run `lsg.toggleNumberList` at the first `needle` of `text`, or on the range from the
/// start of `needle` to the start of `end`.
fn toggle(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    end: Option<&str>,
) -> Result<Value, Value> {
    let at = client::position_of(text, needle, 0, client.utf8);
    let mut argument = json!({"textDocument": {"uri": uri}});
    match end {
        Some(end) => {
            argument["range"] =
                json!({"start": at, "end": client::position_of(text, end, 0, client.utf8)});
        }
        None => argument["position"] = at,
    }
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.toggleNumberList", "arguments": [argument]}),
    )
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
fn a_block_is_numbered_then_numbered_no_more() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let steps = [
        (
            true,
            "Number list",
            "- Pear tart\n  type:: recipe\n  logseq.order-list-type:: number\n\t- {{embed",
        ),
        (
            false,
            "Remove number list",
            "- Pear tart\n  type:: recipe\n\t- {{embed",
        ),
    ];
    for (step, (numbered, title, written)) in steps.into_iter().enumerate() {
        let text = garden.read(RECIPES);
        let answer = toggle(&mut client, &uri, &text, "Pear tart", None).unwrap();
        assert_eq!(
            answer,
            json!({"numbered": numbered, "blocks": 1, "title": title})
        );
        let params = edit_asked(&client, step);
        assert_eq!(params["label"], title);
        client.apply_edit(&params["edit"]);
        client.files_changed(&[(&uri, 2)]);
        let now = garden.read(RECIPES);
        assert!(now.contains(written), "{now}");
    }
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn every_block_of_a_range_is_numbered_in_one_edit() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let answer = toggle(
        &mut client,
        &uri,
        &text,
        "\t- [[Fruit/Quince]]",
        Some("stays text"),
    )
    .unwrap();
    assert_eq!(answer["title"], "Number list on 3 blocks");
    let params = edit_asked(&client, 0);
    assert_eq!(
        params["edit"]["documentChanges"][0]["edits"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_position_in_no_block_is_refused_with_a_message() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let error = toggle(&mut client, &uri, &text, "type:: [[Category]]", None)
        .expect_err("page properties are in no block");
    assert!(
        error["message"].as_str().unwrap().contains("in no block"),
        "{error}"
    );
    let shown = client.wait_for_notification("window/showMessage");
    assert_eq!(shown["message"], error["message"]);
    assert_eq!(client.shutdown().code(), Some(0));
}
