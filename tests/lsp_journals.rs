//! End-to-end tests of the journal helpers in `lsg lsp`: `[[today`, `[[tomorrow` and
//! `[[yesterday` complete to a journal title, and `lsg.openJournal` shows a day's journal.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";

/// Run `lsg.openJournal` with `arguments` and return its result.
fn open_journal(client: &mut Client, arguments: Value) -> Value {
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.openJournal", "arguments": arguments}),
    )
}

/// The `window/showDocument` requests the server has sent.
fn shown(client: &Client) -> Vec<Value> {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "window/showDocument")
        .map(|request| request["params"].clone())
        .collect()
}

/// Open `pages/Recipes.md` with `typed`, whose `|` marks the cursor, and return the first
/// completion item there.
fn first_item(client: &mut Client, garden: &Garden, typed: &str) -> Value {
    let offset = typed.find('|').unwrap();
    let text = typed.replacen('|', "", 1);
    let uri = garden.uri(RECIPES);
    client.open(&uri, &text);
    let answer = client.request(
        "textDocument/completion",
        json!({
            "textDocument": {"uri": uri},
            "position": client::position_at(&text, offset, client.utf8),
        }),
    );
    client.close(&uri);
    answer["items"][0].clone()
}

#[test]
fn the_command_shows_a_journal_with_a_file() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let journal = open_journal(&mut client, json!(["2026-01-02"]));
    assert_eq!(
        journal,
        json!({
            "uri": garden.uri("journals/2026_01_02.md"),
            "title": "Jan 2nd, 2026",
            "exists": true,
            "template": null,
        })
    );
    let params = client.wait_for_server_request("window/showDocument");
    assert_eq!(
        params,
        json!({"uri": garden.uri("journals/2026_01_02.md"), "takeFocus": true})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_command_shows_the_file_logseq_would_create() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let journal = open_journal(&mut client, json!(["Jan 4th, 2026"]));
    assert_eq!(journal["uri"], garden.uri("journals/2026_01_04.md"));
    assert_eq!(journal["exists"], false);
    let params = client.wait_for_server_request("window/showDocument");
    assert_eq!(params["uri"], garden.uri("journals/2026_01_04.md"));
    assert!(!garden.path("journals/2026_01_04.md").exists());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_words_for_a_day_name_three_days_in_a_row() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let today = open_journal(&mut client, json!([]));
    assert_eq!(open_journal(&mut client, json!(["today"])), today);
    let yesterday = open_journal(&mut client, json!(["Yesterday"]));
    let tomorrow = open_journal(&mut client, json!(["tomorrow"]));
    // The fixture names journal files `yyyy_MM_dd`, which sorts by date.
    let file = |journal: &Value| journal["uri"].as_str().unwrap().to_owned();
    assert!(file(&yesterday) < file(&today) && file(&today) < file(&tomorrow));
    assert_eq!(shown(&client).len(), 4);

    // Completion offers the same journals by the same words.
    for (typed, word, journal) in [
        ("today", "today", &today),
        ("tom", "tomorrow", &tomorrow),
        ("Yester", "yesterday", &yesterday),
    ] {
        let item = first_item(&mut client, &garden, &format!("- See [[{typed}|]]\n"));
        let title = journal["title"].as_str().unwrap();
        assert_eq!(item["label"], title, "{item}");
        assert_eq!(item["detail"], word);
        assert_eq!(item["filterText"], typed);
        assert_eq!(item["textEdit"]["newText"], format!("{title}]]"));
    }
    let item = first_item(&mut client, &garden, "- See [[to|]]\n");
    assert_ne!(item["label"], today["title"], "{item}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_client_that_shows_no_documents_gets_the_file_in_the_answer() {
    let garden = Garden::copy();
    let options = Options {
        show_document: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let journal = open_journal(&mut client, json!(["2026-01-03"]));
    assert_eq!(journal["uri"], garden.uri("journals/2026_01_03.md"));
    // A later request's answer arrives after any request the command would have sent.
    client.request("lsg/status", Value::Null);
    assert!(shown(&client).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_command_refuses_text_that_names_no_day() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    for arguments in [json!(["someday"]), json!([{"day": "today"}])] {
        let refused = client.request_raw(
            "workspace/executeCommand",
            json!({"command": "lsg.openJournal", "arguments": arguments}),
        );
        let error = refused.expect_err("the argument names no day");
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("lsg.openJournal takes"),
            "{error}"
        );
    }
    assert!(shown(&client).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

/// A copy of the fixture garden whose `logseq/config.edn` names the template `Daily`, which
/// `pages/Templates.md` holds.
fn garden_with_journal_template() -> Garden {
    let garden = Garden::copy();
    let config = garden.read("logseq/config.edn");
    let config = config.replacen('{', "{:default-templates {:journals \"Daily\"}\n ", 1);
    garden.write("logseq/config.edn", &config);
    garden.write(
        "pages/Templates.md",
        "- Daily\n  template:: Daily\n  template-including-parent:: false\n\t- Notes for <% current page %>\n\t- Tasks\n",
    );
    garden
}

#[test]
fn todays_new_journal_gets_the_default_journal_template() {
    let garden = garden_with_journal_template();
    let mut client = Client::start(&garden, Options::default());
    let journal = open_journal(&mut client, json!(["today"]));
    assert_eq!(journal["exists"], false);
    assert_eq!(journal["template"], "Daily");
    let params = client.wait_for_server_request("workspace/applyEdit");
    client.apply_edit(&params["edit"]);
    let path = client::uri_to_path(journal["uri"].as_str().unwrap());
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        format!(
            "- Notes for [[{}]]\n- Tasks",
            journal["title"].as_str().unwrap()
        )
    );
    assert_eq!(shown(&client).len(), 1);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_later_days_new_journal_gets_the_default_journal_template() {
    let garden = garden_with_journal_template();
    let mut client = Client::start(&garden, Options::default());
    let tomorrow = open_journal(&mut client, json!(["tomorrow"]));
    assert_eq!(tomorrow["template"], "Daily");
    let params = client.wait_for_server_request("workspace/applyEdit");
    client.apply_edit(&params["edit"]);
    let path = client::uri_to_path(tomorrow["uri"].as_str().unwrap());
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        format!(
            "- Notes for [[{}]]\n- Tasks",
            tomorrow["title"].as_str().unwrap()
        )
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_earlier_day_or_a_journal_with_text_gets_no_template() {
    let garden = garden_with_journal_template();
    let mut client = Client::start(&garden, Options::default());
    let yesterday = open_journal(&mut client, json!(["yesterday"]));
    assert_eq!(yesterday["template"], Value::Null);
    let today = open_journal(&mut client, json!(["today"]));
    let uri = today["uri"].as_str().unwrap().to_owned();
    client.open(&uri, "- Already started\n");
    let reopened = open_journal(&mut client, json!(["today"]));
    assert_eq!(reopened["template"], Value::Null);
    let edits = client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .count();
    assert_eq!(edits, 1, "only the first request for today sends an edit");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn next_and_previous_count_from_the_documents_journal() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let file = |journal: Value| journal["uri"].as_str().unwrap().to_owned();
    let from = |path| json!(garden.uri(path));
    // A journal with a file, and one that has no file yet.
    for (word, document, expected) in [
        ("next", "journals/2026_01_02.md", "journals/2026_01_03.md"),
        (
            "Previous",
            "journals/2026_01_02.md",
            "journals/2026_01_01.md",
        ),
        ("next", "journals/2026_02_28.md", "journals/2026_03_01.md"),
        (
            "previous",
            "journals/2026_03_01.md",
            "journals/2026_02_28.md",
        ),
    ] {
        let journal = open_journal(&mut client, json!([word, from(document)]));
        assert_eq!(
            file(journal),
            garden.uri(expected),
            "{word} from {document}"
        );
    }
    // A page, or no document, counts from today.
    let tomorrow = file(open_journal(&mut client, json!(["tomorrow"])));
    let yesterday = file(open_journal(&mut client, json!(["yesterday"])));
    assert_eq!(
        file(open_journal(&mut client, json!(["next", from(RECIPES)]))),
        tomorrow
    );
    assert_eq!(
        file(open_journal(&mut client, json!(["previous"]))),
        yesterday
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
