//! End-to-end tests of writing a new block id when `lsg lsp` completes a reference to a block
//! that writes none.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const APPLE: &str = "pages/Fruit___Apple.md";
const RECIPES: &str = "pages/Recipes.md";
const KEEPS: &str = "Keeps for months in a cool cellar.";

/// Open `file` with `text`, whose `|` marks the cursor, and ask for completion there.
fn complete(client: &mut Client, garden: &Garden, file: &str, typed: &str) -> Value {
    let offset = typed.find('|').unwrap();
    let text = typed.replacen('|', "", 1);
    let uri = garden.uri(file);
    client.open(&uri, &text);
    client.request(
        "textDocument/completion",
        json!({
            "textDocument": {"uri": uri},
            "position": client::position_at(&text, offset, client.utf8),
        }),
    )
}

fn item<'a>(answer: &'a Value, label: &str) -> &'a Value {
    answer["items"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .find(|item| item["label"] == label)
        .unwrap_or_else(|| panic!("no item {label} in {answer}"))
}

/// The id an item inserts.
fn inserted_id(item: &Value) -> String {
    item["textEdit"]["newText"]
        .as_str()
        .unwrap()
        .strip_suffix("))")
        .unwrap()
        .to_owned()
}

#[test]
fn the_server_advertises_the_block_id_command() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    assert_eq!(
        client.initialize_result["capabilities"]["executeCommandProvider"]["commands"],
        json!([
            "lsg.writeBlockId",
            "lsg.openJournal",
            "lsg.blockReference",
            "lsg.cycleTask",
            "lsg.toggleTaskDone",
            "lsg.switchTask",
            "lsg.setPriority",
            "lsg.setHeading",
            "lsg.toggleNumberList",
            "lsg.unlinkedReferences",
            "lsg.scheduledDeadlines",
            "lsg.nowAndNext",
            "lsg.recentJournals",
            "lsg.namespacePages",
            "lsg.blockReferences",
            "lsg.namespace",
            "lsg.namespaceFiles",
            "lsg.searchBlocks",
            "lsg.journalFiles",
            "lsg.openPage",
            "lsg.pageNames",
            "lsg.assetLink",
            "lsg.addAsset",
            "lsg.links",
            "lsg.moveBlocks",
            "lsg.pageTitles",
            "lsg.pageGraph",
            "lsg.home",
            "lsg.favorites",
            "lsg.toggleFavorite",
            "lsg.resizeImage",
            "lsg.liveView",
            "lsg.queryTable",
            "lsg.queryResults",
            "lsg.cardDecks",
            "lsg.deckCards",
            "lsg.scoreCard",
            "lsg.resetCard",
            "lsg.writeReviewSummary",
            "lsg.pageMaturity",
            "lsg.podcastEpisode"
        ])
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_in_the_same_buffer_gets_its_id_with_the_item() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let text = format!("{}- See ((cool|\n", garden.read(APPLE));
    let answer = complete(&mut client, &garden, APPLE, &text);
    let keeps = item(&answer, KEEPS);
    let id = inserted_id(keeps);
    assert!(keeps["command"].is_null(), "{keeps}");
    let edits = keeps["additionalTextEdits"].as_array().unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0]["newText"], format!("  id:: {id}\n"));
    // The line after `- Keeps for months in a cool cellar.`, before its child.
    let line = text
        .lines()
        .position(|line| line.starts_with("- Keeps"))
        .unwrap();
    assert_eq!(edits[0]["range"]["start"]["line"], line + 1);
    assert_eq!(edits[0]["range"]["start"]["character"], 0);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_in_a_closed_file_gets_its_id_from_the_command() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = complete(&mut client, &garden, RECIPES, "- See ((cool|))\n");
    let keeps = item(&answer, KEEPS);
    let id = inserted_id(keeps);
    assert!(keeps["additionalTextEdits"].is_null(), "{keeps}");
    let command = &keeps["command"];
    assert_eq!(command["command"], "lsg.writeBlockId");
    let result = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.writeBlockId", "arguments": command["arguments"]}),
    );
    assert!(result.is_null(), "{result}");
    let params = client.wait_for_server_request("workspace/applyEdit");
    let change = &params["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["uri"], garden.uri(APPLE));
    assert!(change["textDocument"]["version"].is_null());
    client.apply_edit(&params["edit"]);
    let written = garden.read(APPLE);
    assert!(
        written.contains(&format!("- {KEEPS}\n  id:: {id}\n\t- Store apart")),
        "{written}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_open_unsaved_buffer_gets_its_id_at_its_own_lines_and_version() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let apple = garden.uri(APPLE);
    let text = garden.read(APPLE);
    client.open(&apple, &text);
    let edited = client.replace(&apple, 7, &text, "- Keeps", "- New first\n- Keeps");
    let answer = complete(&mut client, &garden, RECIPES, "- See ((cool|\n");
    let command = &item(&answer, KEEPS)["command"];
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.writeBlockId", "arguments": command["arguments"]}),
    );
    let params = client.wait_for_server_request("workspace/applyEdit");
    let change = &params["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["version"], 7);
    let line = edited
        .lines()
        .position(|line| line.starts_with("- Keeps"))
        .unwrap();
    assert_eq!(change["edits"][0]["range"]["start"]["line"], line + 1);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_with_properties_gets_its_id_after_them() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = complete(&mut client, &garden, APPLE, "- See ((pear tart|\n");
    let tart = item(&answer, "Pear tart");
    let id = inserted_id(tart);
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.writeBlockId", "arguments": tart["command"]["arguments"]}),
    );
    let params = client.wait_for_server_request("workspace/applyEdit");
    client.apply_edit(&params["edit"]);
    let written = garden.read(RECIPES);
    assert!(
        written.contains(&format!(
            "- Pear tart\n  type:: recipe\n  id:: {id}\n\t- {{{{embed"
        )),
        "{written}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn two_typed_characters_offer_no_block_without_an_id() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = complete(&mut client, &garden, RECIPES, "- See ((co|\n");
    let labels: Vec<_> = answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["label"].as_str().unwrap())
        .collect();
    assert!(!labels.contains(&KEEPS), "{labels:?}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_changed_block_is_refused_with_a_message() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = complete(&mut client, &garden, RECIPES, "- See ((cool|\n");
    let mut arguments = item(&answer, KEEPS)["command"]["arguments"].clone();
    arguments[0]["firstLine"] = json!("Keeps for weeks.");
    let refused = client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.writeBlockId", "arguments": arguments}),
    );
    let error = refused.expect_err("a changed block is refused");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("Fruit___Apple.md"),
        "{error}"
    );
    let shown = client.wait_for_notification("window/showMessage");
    assert!(
        shown["message"].as_str().unwrap().contains("first line"),
        "{shown}"
    );
    assert!(
        !client
            .server_requests
            .iter()
            .any(|r| r["method"] == "workspace/applyEdit")
    );
    let before = garden.read(APPLE);
    assert!(!before.contains("Keeps for months in a cool cellar.\n  id::"));
    assert_eq!(client.shutdown().code(), Some(0));
}
