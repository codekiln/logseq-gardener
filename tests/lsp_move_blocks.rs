//! End-to-end tests of `lsg.moveBlocks`: the block at a position, or the blocks of a range,
//! go with their children to the end of another page, as dragging a bullet does in Logseq.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";

/// Run `lsg.moveBlocks` to `page` at the first `needle` of `text`, or on the range from the
/// start of `needle` to the start of `end`.
fn move_to(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    end: Option<&str>,
    page: &str,
) -> Result<Value, Value> {
    let at = client::position_of(text, needle, 0, client.utf8);
    let mut argument = json!({"textDocument": {"uri": uri}, "page": page});
    match end {
        Some(end) => {
            argument["range"] =
                json!({"start": at, "end": client::position_of(text, end, 0, client.utf8)});
        }
        None => argument["position"] = at,
    }
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.moveBlocks", "arguments": [argument]}),
    )
}

fn edits_asked(client: &Client) -> Vec<Value> {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .map(|request| request["params"].clone())
        .collect()
}

#[test]
fn a_block_moves_with_its_children_to_a_page_with_a_file() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands
            .as_array()
            .unwrap()
            .contains(&json!("lsg.moveBlocks")),
        "{commands}"
    );
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let answer = move_to(&mut client, &uri, &text, "Peel four", None, "fruit").unwrap();
    assert_eq!(answer["title"], "Move the block to Fruit");
    assert_eq!(answer["name"], "Fruit");
    assert_eq!(answer["created"], false);
    assert_eq!(answer["blocks"], 1);
    let params = edits_asked(&client).pop().unwrap();
    assert_eq!(params["label"], "Move the block to Fruit");
    client.apply_edit(&params["edit"]);
    let recipes = garden.read(RECIPES);
    assert!(!recipes.contains("Peel four"), "{recipes}");
    assert!(recipes.contains("\t- Café"), "{recipes}");
    let fruit = garden.read("pages/Fruit.md");
    assert!(
        fruit.ends_with(
            "- Peel four [[Malus]] from the cellar.\n\t- {{embed ((66f1a2b0-0000-4000-8000-000000000002))}}\n"
        ),
        "{fruit}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_of_blocks_moves_to_a_new_page() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let answer = move_to(
        &mut client,
        &uri,
        &text,
        "- Pear tart",
        Some("\t- [[Fruit/Quince]]"),
        "Kitchen/Later",
    )
    .unwrap();
    assert_eq!(answer["title"], "Move 2 blocks to Kitchen/Later");
    assert_eq!(answer["created"], true);
    let params = edits_asked(&client).pop().unwrap();
    assert_eq!(params["edit"]["documentChanges"][0]["kind"], "create");
    client.apply_edit(&params["edit"]);
    let later = garden.read("pages/Kitchen___Later.md");
    assert!(
        later.starts_with("- Pear tart\n  type:: recipe\n"),
        "{later}"
    );
    assert!(later.contains("- Ideas\n\t- [[Fruit/Quince]]"), "{later}");
    let recipes = garden.read(RECIPES);
    assert!(
        !recipes.contains("Pear tart") && !recipes.contains("Ideas"),
        "{recipes}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_move_to_the_same_page_is_refused_with_a_message() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let error =
        move_to(&mut client, &uri, &text, "- Ideas", None, "recipes").expect_err("the same page");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("already on Recipes"),
        "{error}"
    );
    let shown = client.wait_for_notification("window/showMessage");
    assert_eq!(shown["message"], error["message"]);
    let error = move_to(&mut client, &uri, &text, "type::", None, "Fruit")
        .expect_err("above the first block");
    assert!(error.to_string().contains("no block"), "{error}");
    assert!(edits_asked(&client).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}
