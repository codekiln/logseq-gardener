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

/// The new id an item's command writes when the item is accepted.
fn inserted_id(item: &Value) -> String {
    item["command"]["arguments"][0]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no new id in {item}"))
        .to_owned()
}

/// `text` with `edits` applied, each range read in the original text.
fn edited(text: &str, edits: &Value, utf8: bool) -> String {
    let mut ranges: Vec<_> = edits
        .as_array()
        .unwrap()
        .iter()
        .map(|edit| {
            (
                client::offset_of(text, &edit["range"]["start"], utf8),
                client::offset_of(text, &edit["range"]["end"], utf8),
                edit["newText"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    ranges.sort_by_key(|range| std::cmp::Reverse(range.0));
    let mut out = text.to_owned();
    for (start, end, new) in ranges {
        out.replace_range(start..end, &new);
    }
    out
}

/// Accept `item`: run its command, and answer with the edits the server asks for, by URI.
fn accept(client: &mut Client, item: &Value) -> Vec<(String, Value)> {
    let result = client.request(
        "workspace/executeCommand",
        json!({"command": item["command"]["command"], "arguments": item["command"]["arguments"]}),
    );
    assert!(result.is_null(), "{result}");
    client.wait_for_server_request("workspace/applyEdit");
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .flat_map(|request| {
            request["params"]["edit"]["documentChanges"]
                .as_array()
                .unwrap()
                .iter()
                .map(|change| {
                    (
                        change["textDocument"]["uri"].as_str().unwrap().to_owned(),
                        change["edits"].clone(),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect()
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
            "lsg.linkedReferences",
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
            "lsg.deletePage",
            "lsg.resizeImage",
            "lsg.indentBlocks",
            "lsg.liveView",
            "lsg.liveFollow",
            "lsg.liveCursor",
            "lsg.liveZoom",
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

/// A client that writes the selected item into the line before it is accepted, as
/// blink.cmp does, writes the typed text back; the reference and its id come on accept.
#[test]
fn an_item_for_a_block_without_an_id_leaves_the_typed_text_until_it_is_accepted() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = complete(&mut client, &garden, RECIPES, "- See ((cool|))\n");
    let keeps = item(&answer, KEEPS);
    assert_eq!(keeps["textEdit"]["newText"], "cool", "{keeps}");
    assert_eq!(keeps["textEdit"]["range"]["start"]["character"], 8);
    assert_eq!(keeps["textEdit"]["range"]["end"]["character"], 12);
    assert!(keeps["additionalTextEdits"].is_null(), "{keeps}");
    assert_eq!(keeps["command"]["command"], "lsg.writeBlockId");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_in_the_same_buffer_gets_its_id_and_reference_in_one_edit() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let text = format!("{}- See ((cool|\n", garden.read(APPLE));
    let answer = complete(&mut client, &garden, APPLE, &text);
    let keeps = item(&answer, KEEPS);
    let id = inserted_id(keeps);
    let text = text.replacen('|', "", 1);
    let changes = accept(&mut client, keeps);
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(changes[0].0, garden.uri(APPLE));
    let written = edited(&text, &changes[0].1, client.utf8);
    assert!(
        written.contains(&format!("- {KEEPS}\n  id:: {id}\n\t- Store apart")),
        "{written}"
    );
    assert!(written.ends_with(&format!("- See (({id}))\n")), "{written}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_in_a_closed_file_gets_its_id_and_the_buffer_its_reference() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = complete(&mut client, &garden, RECIPES, "- See ((cool|))\n");
    let keeps = item(&answer, KEEPS);
    let id = inserted_id(keeps);
    let changes = accept(&mut client, keeps);
    assert_eq!(changes.len(), 2, "{changes:?}");
    let (apple, recipes) = (garden.uri(APPLE), garden.uri(RECIPES));
    let id_edit = &changes.iter().find(|(uri, _)| *uri == apple).unwrap().1;
    let reference = &changes.iter().find(|(uri, _)| *uri == recipes).unwrap().1;
    let written = edited(&garden.read(APPLE), id_edit, client.utf8);
    assert!(
        written.contains(&format!("- {KEEPS}\n  id:: {id}\n\t- Store apart")),
        "{written}"
    );
    assert_eq!(
        edited("- See ((cool))\n", reference, client.utf8),
        format!("- See (({id}))\n")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_changed_typed_text_writes_neither_the_id_nor_the_reference() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let recipes = garden.uri(RECIPES);
    let answer = complete(&mut client, &garden, RECIPES, "- See ((cool|))\n");
    let keeps = item(&answer, KEEPS).clone();
    client.replace(&recipes, 2, "- See ((cool))\n", "((cool))", "nothing");
    let refused = client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.writeBlockId", "arguments": keeps["command"]["arguments"]}),
    );
    assert!(refused.is_err(), "{refused:?}");
    assert!(
        !client
            .server_requests
            .iter()
            .any(|r| r["method"] == "workspace/applyEdit")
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

/// With the cursor inside the name, the reference also replaces the rest of the name and
/// `))`, as the item would.
#[test]
fn a_cursor_inside_the_name_leaves_no_text_after_the_reference() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = complete(&mut client, &garden, RECIPES, "- See ((coo|l))\n");
    let keeps = item(&answer, KEEPS);
    let id = inserted_id(keeps);
    let changes = accept(&mut client, keeps);
    let recipes = garden.uri(RECIPES);
    let reference = &changes.iter().find(|(uri, _)| *uri == recipes).unwrap().1;
    assert_eq!(
        edited("- See ((cool))\n", reference, client.utf8),
        format!("- See (({id}))\n")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

/// Typed text with characters outside ASCII, in a client that counts UTF-16 units.
#[test]
fn typed_text_outside_ascii_is_replaced_whole() {
    let garden = Garden::copy();
    garden.write(
        "pages/Desserts.md",
        "- Crème brûlée sets in a cool larder.\n",
    );
    let mut client = Client::start(
        &garden,
        Options {
            utf8: false,
            ..Options::default()
        },
    );
    assert!(!client.utf8);
    let answer = complete(&mut client, &garden, RECIPES, "- See ((crème brû|))\n");
    let creme = item(&answer, "Crème brûlée sets in a cool larder.");
    let id = inserted_id(creme);
    assert_eq!(creme["textEdit"]["newText"], "crème brû");
    let changes = accept(&mut client, creme);
    let recipes = garden.uri(RECIPES);
    let reference = &changes.iter().find(|(uri, _)| *uri == recipes).unwrap().1;
    assert_eq!(
        edited("- See ((crème brû))\n", reference, client.utf8),
        format!("- See (({id}))\n")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_changed_typed_text_in_the_blocks_own_buffer_writes_nothing() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let apple = garden.uri(APPLE);
    let text = format!("{}- See ((cool|\n", garden.read(APPLE));
    let answer = complete(&mut client, &garden, APPLE, &text);
    let keeps = item(&answer, KEEPS).clone();
    let text = text.replacen('|', "", 1);
    client.replace(&apple, 2, &text, "- See ((cool", "- See nothing");
    let refused = client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.writeBlockId", "arguments": keeps["command"]["arguments"]}),
    );
    let error = refused.expect_err("a changed typed text is refused");
    assert!(
        error["message"].as_str().unwrap().contains("neither"),
        "{error}"
    );
    assert!(
        !client
            .server_requests
            .iter()
            .any(|r| r["method"] == "workspace/applyEdit")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
