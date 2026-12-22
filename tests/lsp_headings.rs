//! End-to-end tests of `lsg.setHeading`: the block at a position, or every block of a range,
//! gets the heading Logseq's heading menu sets, or loses it.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";

/// Run `lsg.setHeading` with `heading` at the first `needle` of `text`, or on the range from
/// the start of `needle` to the start of `end`.
fn set(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    end: Option<&str>,
    heading: &str,
) -> Result<Value, Value> {
    let at = client::position_of(text, needle, 0, client.utf8);
    let mut argument = json!({"textDocument": {"uri": uri}, "heading": heading});
    match end {
        Some(end) => {
            argument["range"] =
                json!({"start": at, "end": client::position_of(text, end, 0, client.utf8)});
        }
        None => argument["position"] = at,
    }
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.setHeading", "arguments": [argument]}),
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
fn a_block_gets_a_level_then_auto_then_none() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let steps = [
        (
            "2",
            "none",
            "2",
            "Set heading 2",
            "- ## Pear tart\n  type:: recipe\n",
        ),
        (
            "auto",
            "2",
            "auto",
            "Set auto heading",
            "- Pear tart\n  type:: recipe\n  heading:: true\n\t- {{embed",
        ),
        (
            "none",
            "auto",
            "none",
            "Remove heading",
            "- Pear tart\n  type:: recipe\n\t- {{embed",
        ),
    ];
    for (step, (heading, from, to, title, written)) in steps.into_iter().enumerate() {
        let text = garden.read(RECIPES);
        let answer = set(&mut client, &uri, &text, "Pear tart", None, heading).unwrap();
        assert_eq!(answer, json!({"from": from, "to": to, "title": title}));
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
fn every_block_of_a_range_gets_the_heading_in_one_edit() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let answer = set(
        &mut client,
        &uri,
        &text,
        "- Ideas",
        Some("\t- A reference"),
        "3",
    )
    .unwrap();
    assert_eq!(answer["title"], "Set heading 3 on 2 blocks");
    let params = edit_asked(&client, 0);
    assert_eq!(
        params["edit"]["documentChanges"][0]["edits"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let error = set(&mut client, &uri, &text, "- Ideas", None, "7").expect_err("7 is no heading");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("heading 1 to 6"),
        "{error}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_heading_that_is_set_already_is_refused_with_a_message() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let error = set(&mut client, &uri, &text, "- Ideas", None, "none").expect_err("no heading");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("has no heading"),
        "{error}"
    );
    let shown = client.wait_for_notification("window/showMessage");
    assert_eq!(shown["message"], error["message"]);
    assert_eq!(client.shutdown().code(), Some(0));
}
