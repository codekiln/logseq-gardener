//! End-to-end tests of the flashcard review commands: `lsg.cardDecks` lists decks with their
//! counts, `lsg.deckCards` lists a deck's due cards, and `lsg.scoreCard` writes a card's
//! schedule as Logseq 0.10.15 does. `lsg.resetCard` writes the values of Logseq's Reset, and
//! `lsg.writeReviewSummary` writes Logseq's `Summary: …` block under a deck.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const VIM: &str = "pages/Vim Folds.md";
const OTHER: &str = "pages/Other.md";
const MATRIX: &str = "logseq/srs-of-matrix.edn";

/// Five cards, four of them due: three tagged `[[vim]]`, two of those due.
fn garden() -> Garden {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:meta/version 1}\n");
    garden.write("pages/Decks.md", "- {{cards [[vim]]}}\n");
    garden.write(
        VIM,
        "- What does zc do? #card [[vim]]\n  card-repeats:: 1\n  card-next-schedule:: 2000-01-01T00:00:00.000Z\n\t- Closes a fold\n\
         - What does zo do? #card [[vim]]\n  id:: 6763a000-0000-4000-8000-000000000001\n\t- Opens a fold\n\
         - What does za do? #card [[vim]]\n  card-repeats:: 2\n  card-next-schedule:: 2999-01-01T00:00:00.000Z\n\t- Toggles a fold\n",
    );
    garden.write(
        OTHER,
        "- Capital of France? #card\n\t- Paris\n- Use {{cloze zo}} to open a fold #card\n  card-repeats:: 1\n  card-next-schedule:: 2001-01-01T00:00:00.000Z\n",
    );
    garden
}

fn command(client: &mut Client, name: &str, argument: Value) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({ "command": name, "arguments": [argument] }),
    )
}

fn edits(client: &Client) -> Vec<Value> {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .map(|request| request["params"]["edit"].clone())
        .collect()
}

#[test]
fn lists_decks_with_counts() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let answer = command(&mut client, "lsg.cardDecks", json!({})).unwrap();
    assert_eq!(
        answer,
        json!({"decks": [
            {"query": "[[vim]]", "due": 2, "total": 3},
            {"query": "All", "due": 4, "total": 5},
        ], "here": null, "hereBlock": null})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_garden_without_cards_has_only_all() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:meta/version 1}\n");
    garden.write("pages/Plain.md", "- Nothing to learn\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = command(&mut client, "lsg.cardDecks", json!({})).unwrap();
    assert_eq!(
        answer,
        json!({"decks": [{"query": "All", "due": 0, "total": 0}], "here": null, "hereBlock": null})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn names_the_deck_under_the_cursor() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Decks.md");
    client.open(&uri, &garden.read("pages/Decks.md"));
    let at = |line: u32| json!({"textDocument": {"uri": uri}, "position": {"line": line, "character": 3}});
    let answer = command(&mut client, "lsg.cardDecks", at(0)).unwrap();
    assert_eq!(answer["here"], "[[vim]]");
    assert_eq!(answer["decks"][0]["query"], "[[vim]]");
    assert_eq!(
        answer["hereBlock"],
        json!({"path": "pages/Decks.md", "blockStart": 0, "firstLine": "{{cards [[vim]]}}"})
    );
    // A file outside the garden names no deck, and the decks still come.
    let elsewhere = json!({"textDocument": {"uri": "file:///elsewhere.md"}, "position": {"line": 0, "character": 0}});
    let answer = command(&mut client, "lsg.cardDecks", elsewhere).unwrap();
    assert_eq!(answer["here"], Value::Null);
    assert_eq!(answer["hereBlock"], Value::Null);
    assert_eq!(answer["decks"].as_array().unwrap().len(), 2);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn lists_due_cards_unscheduled_first() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let answer = command(&mut client, "lsg.deckCards", json!({"deck": "[[vim]]"})).unwrap();
    assert_eq!(answer["total"], 3);
    assert_eq!(answer["nextDue"], "2999-01-01T00:00:00.000Z");
    let cards = answer["cards"].as_array().unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0]["front"], "What does zo do? [[vim]]");
    assert_eq!(cards[0]["back"], "- Opens a fold");
    assert_eq!(cards[0]["breadcrumb"], json!(["Vim Folds"]));
    assert_eq!(cards[1]["firstLine"], "What does zc do? #card [[vim]]");
    let all = command(&mut client, "lsg.deckCards", json!({"deck": "All"})).unwrap();
    let cloze: Vec<&Value> = all["cards"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|card| card["cloze"] == true)
        .collect();
    assert_eq!(cloze.len(), 1);
    assert_eq!(cloze[0]["front"], "Use {{cloze zo}} to open a fold");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn scores_a_card_in_a_closed_file() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let answer = command(&mut client, "lsg.deckCards", json!({"deck": "[[vim]]"})).unwrap();
    let card = answer["cards"][0].clone();
    let scored = command(
        &mut client,
        "lsg.scoreCard",
        json!({
            "path": card["path"],
            "blockStart": card["blockStart"],
            "firstLine": card["firstLine"],
            "score": 5,
        }),
    )
    .unwrap();
    let edits = edits(&client);
    assert_eq!(edits.len(), 1);
    client.apply_edit(&edits[0]);
    let text = garden.read(VIM);
    let block = text
        .split("- What does zo do?")
        .nth(1)
        .unwrap()
        .split("\t- Opens")
        .next()
        .unwrap();
    let keys: Vec<&str> = block
        .lines()
        .skip(1)
        .map(|line| line.trim().split("::").next().unwrap())
        .collect();
    assert_eq!(
        keys,
        [
            "id",
            "card-last-interval",
            "card-repeats",
            "card-ease-factor",
            "card-next-schedule",
            "card-last-reviewed",
            "card-last-score"
        ]
    );
    assert!(
        block.contains("  card-last-interval:: 4\n  card-repeats:: 1\n  card-ease-factor:: 2.6\n")
    );
    assert!(block.contains(&format!(
        "card-next-schedule:: {}",
        scored["nextSchedule"].as_str().unwrap()
    )));
    assert_eq!(garden.read(MATRIX), "{0 {2.5 4.14}}");
    // The other cards and the answers are untouched.
    assert!(text.starts_with("- What does zc do? #card [[vim]]\n  card-repeats:: 1\n"));
    assert!(text.contains("\t- Opens a fold\n- What does za do?"));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_open_buffer_gets_a_versioned_edit() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(VIM);
    let text = garden.read(VIM);
    client.open(&uri, &text);
    // An unsaved change above the cards moves them; the edit still finds the card.
    let changed = client.replace(
        &uri,
        2,
        &text,
        "- What does zc do?",
        "- New thought\n- What does zc do?",
    );
    let scored = command(
        &mut client,
        "lsg.scoreCard",
        json!({
            "path": VIM,
            "blockStart": 0,
            "firstLine": "What does zc do? #card [[vim]]",
            "score": 1,
        }),
    )
    .unwrap();
    assert_eq!(scored["blockStart"], "- New thought\n".len());
    let edit = &edits(&client)[0];
    assert_eq!(edit["documentChanges"][0]["textDocument"]["version"], 2);
    assert!(changed.starts_with("- New thought\n"));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn refuses_a_card_edited_away() {
    let garden = garden();
    garden.write(MATRIX, "{1 {2.5 4.4}}");
    let mut client = Client::start(&garden, Options::default());
    let refused = command(
        &mut client,
        "lsg.scoreCard",
        json!({"path": VIM, "blockStart": 0, "firstLine": "Deleted card #card", "score": 5}),
    )
    .unwrap_err();
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("Deleted card"),
        "{refused}"
    );
    assert!(edits(&client).is_empty());
    assert_eq!(garden.read(MATRIX), "{1 {2.5 4.4}}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn refuses_an_unreadable_matrix() {
    let garden = garden();
    garden.write(MATRIX, "{1 {2.5");
    let mut client = Client::start(&garden, Options::default());
    let refused = command(
        &mut client,
        "lsg.scoreCard",
        json!({"path": VIM, "blockStart": 0, "firstLine": "What does zc do? #card [[vim]]", "score": 5}),
    )
    .unwrap_err();
    assert!(
        refused["message"].as_str().unwrap().contains(MATRIX),
        "{refused}"
    );
    assert!(edits(&client).is_empty());
    assert_eq!(garden.read(MATRIX), "{1 {2.5");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn lists_every_card_on_request() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let answer = command(
        &mut client,
        "lsg.deckCards",
        json!({"deck": "[[vim]]", "all": true}),
    )
    .unwrap();
    assert_eq!(answer["total"], 3);
    let first_lines: Vec<&str> = answer["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| card["firstLine"].as_str().unwrap())
        .collect();
    assert_eq!(
        first_lines,
        [
            "What does zc do? #card [[vim]]",
            "What does zo do? #card [[vim]]",
            "What does za do? #card [[vim]]"
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn resets_a_card_and_leaves_the_matrix() {
    let garden = garden();
    garden.write(MATRIX, "{1 {2.5 4.4}}");
    let mut client = Client::start(&garden, Options::default());
    command(
        &mut client,
        "lsg.resetCard",
        json!({"path": VIM, "blockStart": 0, "firstLine": "What does za do? #card [[vim]]"}),
    )
    .unwrap();
    let edits = edits(&client);
    assert_eq!(edits.len(), 1);
    client.apply_edit(&edits[0]);
    let text = garden.read(VIM);
    assert!(
        text.ends_with(
            "- What does za do? #card [[vim]]\n  card-repeats:: 0\n  card-next-schedule:: nil\n  card-last-interval:: -1\n  card-ease-factor:: 2.5\n  card-last-reviewed:: nil\n  card-last-score:: nil\n\t- Toggles a fold\n"
        ),
        "{text}"
    );
    assert_eq!(garden.read(MATRIX), "{1 {2.5 4.4}}");
    // The reset card is due again once the server reads the saved file.
    let uri = garden.uri(VIM);
    client.files_changed(&[(&uri, 2)]);
    let answer = command(&mut client, "lsg.cardDecks", json!({})).unwrap();
    assert_eq!(
        answer["decks"][0],
        json!({"query": "[[vim]]", "due": 3, "total": 3})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn refuses_to_reset_a_card_edited_away() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let refused = command(
        &mut client,
        "lsg.resetCard",
        json!({"path": VIM, "blockStart": 0, "firstLine": "Deleted card #card"}),
    )
    .unwrap_err();
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("Deleted card"),
        "{refused}"
    );
    assert!(edits(&client).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn writes_a_review_summary_under_the_deck() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let answer = command(
        &mut client,
        "lsg.writeReviewSummary",
        json!({"path": "pages/Decks.md", "blockStart": 0, "firstLine": "{{cards [[vim]]}}",
               "cards": 2, "forgotten": 1, "hard": 0, "remembered": 1}),
    )
    .unwrap();
    assert_eq!(answer["blockStart"], 0);
    let edits = edits(&client);
    assert_eq!(edits.len(), 1);
    client.apply_edit(&edits[0]);
    let text = garden.read("pages/Decks.md");
    let opening = "- {{cards [[vim]]}}\n\t- Summary: 2 items, 2 review counts [[";
    let rest = text
        .strip_prefix(opening)
        .unwrap_or_else(|| panic!("{text}"));
    let (date, after) = rest.split_once("]]").unwrap();
    assert!(date.chars().any(|c| c.is_ascii_digit()), "{text}");
    assert_eq!(
        after,
        "\n\t\t- Remembered:   1 (50%)\n\t\t- Forgotten :   1 (50%)\n"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn refuses_a_summary_for_a_deck_edited_away() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let refused = command(
        &mut client,
        "lsg.writeReviewSummary",
        json!({"path": "pages/Decks.md", "blockStart": 0, "firstLine": "{{cards [[gone]]}}",
               "cards": 1, "forgotten": 0, "hard": 0, "remembered": 1}),
    )
    .unwrap_err();
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("the block \"{{cards [[gone]]}}\""),
        "{refused}"
    );
    assert!(edits(&client).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}
