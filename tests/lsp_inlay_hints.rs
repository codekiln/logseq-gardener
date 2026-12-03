//! End-to-end tests of inlay hints after block references in `lsg lsp`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";
const PEAR: &str = "pages/Fruit___Pear.md";

/// The line, character and label of each hint of a whole document.
fn hints(client: &mut Client, uri: &str) -> Vec<(u64, u64, String)> {
    let answer = client.request(
        "textDocument/inlayHint",
        json!({
            "textDocument": {"uri": uri},
            "range": {
                "start": {"line": 0, "character": 0},
                "end": {"line": 1000, "character": 0},
            },
        }),
    );
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|hint| {
            assert_eq!(hint["paddingLeft"], true, "{hint}");
            (
                hint["position"]["line"].as_u64().unwrap(),
                hint["position"]["character"].as_u64().unwrap(),
                hint["label"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_server_advertises_inlay_hints() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    assert_eq!(
        client.initialize_result["capabilities"]["inlayHintProvider"],
        true
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_hint_follows_each_block_reference_and_embed() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    // `- Compare with ((66f1a2b0-0000-4000-8000-000000000001)).` on line 5.
    assert_eq!(
        hints(&mut client, &garden.uri(PEAR)),
        [(
            5,
            "- Compare with ((66f1a2b0-0000-4000-8000-000000000001))".len() as u64,
            "An apple is red or green.".to_owned()
        )]
    );
    // The embed on line 6 gets the block's text; the reference to a block that is gone on
    // line 14 gets nothing.
    assert_eq!(
        hints(&mut client, &garden.uri(RECIPES)),
        [(
            6,
            "\t\t- {{embed ((66f1a2b0-0000-4000-8000-000000000002))}}".len() as u64,
            "Store apart from [[Fruit/Pear]].".to_owned()
        )]
    );
    assert!(hints(&mut client, &garden.uri("pages/Fruit.md")).is_empty());
    assert!(hints(&mut client, &garden.uri("pages/No Such Page.md")).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_hint_covers_only_the_requested_range() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let range = |start: u64, end: u64| -> Value {
        json!({
            "textDocument": {"uri": garden.uri(PEAR)},
            "range": {
                "start": {"line": start, "character": 0},
                "end": {"line": end, "character": 0},
            },
        })
    };
    let inside = client.request("textDocument/inlayHint", range(5, 6));
    assert_eq!(inside.as_array().map(Vec::len), Some(1), "{inside}");
    let before = client.request("textDocument/inlayHint", range(0, 5));
    assert_eq!(before.as_array().map(Vec::len), Some(0), "{before}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn hints_read_unsaved_edits_of_both_pages() {
    let garden = Garden::copy();
    let options = Options {
        utf8: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let pear = garden.uri(PEAR);
    let apple = garden.uri("pages/Fruit___Apple.md");

    // A reference typed after text that takes two UTF-16 units for one character.
    let text = garden.read(PEAR);
    client.open(&pear, &text);
    let line = "- 🍎 ((66f1a2b0-0000-4000-8000-000000000001))";
    client.replace(
        &pear,
        2,
        &text,
        "- Compare with",
        &format!("{line}\n- Compare with"),
    );
    let found = hints(&mut client, &pear);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(
        found[0],
        (
            5,
            line.encode_utf16().count() as u64,
            "An apple is red or green.".to_owned()
        )
    );

    // The referenced block changes in another unsaved buffer.
    let text = garden.read("pages/Fruit___Apple.md");
    client.open(&apple, &text);
    client.replace(
        &apple,
        2,
        &text,
        "An apple is red or green.",
        "## An apple is gold.",
    );
    let found = hints(&mut client, &pear);
    let labels: Vec<&str> = found.iter().map(|hint| hint.2.as_str()).collect();
    assert_eq!(labels, ["An apple is gold.", "An apple is gold."]);
    assert_eq!(client.shutdown().code(), Some(0));
}

const APPLE: &str = "pages/Fruit___Apple.md";
const REFRESH: &str = "workspace/inlayHint/refresh";

/// How many times the server has asked the client to fetch inlay hints again. The server
/// answers in order, so the answer to a request for hints arrives after everything the
/// server sent for the messages before it.
fn refreshes(client: &mut Client, uri: &str) -> usize {
    hints(client, uri);
    let sent = client.server_requests.iter();
    sent.filter(|request| request["method"] == REFRESH).count()
}

fn labels(client: &mut Client, uri: &str) -> Vec<String> {
    let found = hints(client, uri);
    found.into_iter().map(|hint| hint.2).collect()
}

#[test]
fn a_change_to_a_referenced_block_in_another_buffer_asks_for_the_hints_again() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let pear = garden.uri(PEAR);
    let apple = garden.uri(APPLE);
    client.open(&pear, &garden.read(PEAR));
    let text = garden.read(APPLE);
    client.open(&apple, &text);
    assert_eq!(refreshes(&mut client, &pear), 0);

    let text = client.replace(&apple, 2, &text, "red or green", "gold");
    assert_eq!(refreshes(&mut client, &pear), 1);
    assert_eq!(client.wait_for_server_request(REFRESH), Value::Null);
    assert_eq!(labels(&mut client, &pear), ["An apple is gold."]);

    // A block that no open document references.
    client.replace(&apple, 3, &text, "for months", "for weeks");
    assert_eq!(refreshes(&mut client, &pear), 1);

    // Closing the buffer without saving brings the file's text back.
    client.close(&apple);
    assert_eq!(refreshes(&mut client, &pear), 2);
    assert_eq!(labels(&mut client, &pear), ["An apple is red or green."]);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_edit_of_the_page_that_shows_the_hint_asks_for_nothing() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let pear = garden.uri(PEAR);
    let text = garden.read(PEAR);
    client.open(&pear, &text);
    let embed = "- {{embed ((66f1a2b0-0000-4000-8000-000000000002))}}\n- Compare with";
    client.replace(&pear, 2, &text, "- Compare with", embed);
    assert_eq!(
        labels(&mut client, &pear),
        [
            "Store apart from [[Fruit/Pear]].",
            "An apple is red or green."
        ]
    );
    assert_eq!(refreshes(&mut client, &pear), 0);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_change_to_a_referenced_block_on_disk_asks_for_the_hints_again() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let pear = garden.uri(PEAR);
    let apple = garden.uri(APPLE);
    client.open(&pear, &garden.read(PEAR));
    assert_eq!(refreshes(&mut client, &pear), 0);

    garden.write(APPLE, &garden.read(APPLE).replace("red or green", "gold"));
    client.files_changed(&[(&apple, 2)]);
    assert_eq!(refreshes(&mut client, &pear), 1);
    assert_eq!(labels(&mut client, &pear), ["An apple is gold."]);

    // The same text again changes no hint.
    client.files_changed(&[(&apple, 2)]);
    assert_eq!(refreshes(&mut client, &pear), 1);

    garden.remove(APPLE);
    client.files_changed(&[(&apple, 3)]);
    assert_eq!(refreshes(&mut client, &pear), 2);
    assert!(labels(&mut client, &pear).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_client_that_cannot_fetch_hints_again_gets_no_request() {
    let garden = Garden::copy();
    let options = Options {
        refreshes_hints: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let pear = garden.uri(PEAR);
    let apple = garden.uri(APPLE);
    client.open(&pear, &garden.read(PEAR));
    let text = garden.read(APPLE);
    client.open(&apple, &text);
    client.replace(&apple, 2, &text, "red or green", "gold");
    assert_eq!(labels(&mut client, &pear), ["An apple is gold."]);
    assert_eq!(refreshes(&mut client, &pear), 0);
    assert_eq!(client.shutdown().code(), Some(0));
}

const CHORES: &str = "pages/Chores.md";

/// A page with a finished task, a task that runs, and a block reference.
const CHORES_TEXT: &str = "- DONE Prune the pear tree ((66f1a2b0-0000-4000-8000-000000000001))
  :LOGBOOK:
  CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00
  CLOCK: [2026-12-03 Thu 08:00:00]--[2026-12-03 Thu 08:50:00] =>  00:50:00
  :END:
- DOING Rake leaves
  :LOGBOOK:
  CLOCK: [2026-12-03 Thu 09:00:00]--[2026-12-03 Thu 09:10:00] =>  00:10:00
  CLOCK: [2026-12-03 Thu 10:00:00]
  :END:
";

#[test]
fn a_task_shows_the_time_its_logbook_records() {
    let garden = Garden::copy();
    garden.write(CHORES, CHORES_TEXT);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(CHORES);
    let first = "- DONE Prune the pear tree ((66f1a2b0-0000-4000-8000-000000000001))";
    // The block reference's hint and the clock summary share the end of the first line; the
    // running task gets no summary.
    assert_eq!(
        hints(&mut client, &uri),
        [
            (
                0,
                first.len() as u64,
                "An apple is red or green.".to_owned()
            ),
            (0, first.len() as u64, "1h20m".to_owned()),
        ]
    );
    let answer = client.request(
        "textDocument/inlayHint",
        json!({
            "textDocument": {"uri": uri},
            "range": {
                "start": {"line": 0, "character": 0},
                "end": {"line": 1, "character": 0},
            },
        }),
    );
    assert_eq!(
        answer[1]["tooltip"],
        "CLOCK: [2026-12-03 Thu 08:00:00]--[2026-12-03 Thu 08:50:00] =>  00:50:00\nCLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00"
    );

    // The summary follows an unsaved edit: the running task is done.
    client.open(&uri, CHORES_TEXT);
    client.replace(&uri, 2, CHORES_TEXT, "- DOING Rake", "- DONE Rake");
    let labels = labels(&mut client, &uri);
    assert_eq!(labels, ["An apple is red or green.", "1h20m", "10m"]);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_garden_that_tracks_no_time_shows_no_summary() {
    let garden = Garden::copy();
    garden.write(CHORES, CHORES_TEXT);
    let config = garden.read("logseq/config.edn");
    let config = config.trim_end().strip_suffix('}').unwrap();
    garden.write(
        "logseq/config.edn",
        &format!("{config}\n :feature/enable-timetracking? false}}\n"),
    );
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        labels(&mut client, &garden.uri(CHORES)),
        ["An apple is red or green."]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
