//! End-to-end tests of `lsg.recentJournals`, which answers with the journals of Logseq's
//! Journals view, newest first, each with its text and the whole blocks of its linked references.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const DAY_BEFORE: &str = "journals/2030_01_02.md";
const PLAN: &str = "pages/Plan.md";

/// Run `lsg.recentJournals` with `arguments` and return its answer.
fn recent(client: &mut Client, arguments: Value) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.recentJournals", "arguments": arguments}),
    )
}

#[test]
fn the_view_starts_with_today_and_shows_each_journal_with_its_references() {
    let garden = Garden::copy();
    garden.write(DAY_BEFORE, "- Wrote the plan\n");
    garden.write(
        PLAN,
        "- Trip\n\t- Started on [[Jan 2nd, 2030]] #[[Jan 2nd, 2030]]\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let answer = recent(&mut client, json!([{"date": "2030-01-03", "take": 2}])).unwrap();
    assert_eq!(
        answer["journals"],
        json!([
            {
                "date": "2030-01-03",
                "title": "Jan 3rd, 2030",
                "uri": garden.uri("journals/2030_01_03.md"),
                "exists": false,
                "text": "",
                "references": [],
                "template": null,
            },
            {
                "date": "2030-01-02",
                "title": "Jan 2nd, 2030",
                "uri": garden.uri(DAY_BEFORE),
                "exists": true,
                "text": "- Wrote the plan\n",
                "references": [{
                    "uri": garden.uri(PLAN),
                    "range": {
                        "start": {"line": 1, "character": 14},
                        "end": {"line": 1, "character": 31},
                    },
                    "page": "Plan",
                    "text": "Started on [[Jan 2nd, 2030]] #[[Jan 2nd, 2030]]",
                    "breadcrumb": [{"line": 0, "text": "Trip"}],
                    "more_ancestors": false,
                    "lines": [
                        {
                            "line": 1,
                            "depth": 0,
                            "bullet": true,
                            "text": "Started on [[Jan 2nd, 2030]] #[[Jan 2nd, 2030]]",
                            "more": false,
                        },
                    ],
                }],
                "template": null,
            },
        ])
    );
    // The garden's own journals of 2026 follow.
    assert_eq!(answer["more"], true);
    let next = recent(
        &mut client,
        json!([{"date": "2030-01-03", "skip": 2, "take": 1}]),
    )
    .unwrap();
    assert_eq!(next["journals"][0]["date"], "2026-01-03");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_unsaved_buffer_shows_its_text() {
    let garden = Garden::copy();
    garden.write(DAY_BEFORE, "- Notes\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(DAY_BEFORE);
    client.open(&uri, "- Notes\n");
    client.replace(&uri, 2, "- Notes\n", "- Notes\n", "- Notes\n- More\n");
    let answer = recent(&mut client, json!([{"date": "2030-01-02", "take": 1}])).unwrap();
    assert_eq!(answer["journals"][0]["text"], "- Notes\n- More\n");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_count_that_is_not_a_whole_number_is_refused() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    assert!(recent(&mut client, json!([{"take": -1}])).is_err());
    assert!(recent(&mut client, json!([{"skip": "two"}])).is_err());
    let answer = recent(&mut client, json!([])).unwrap();
    assert_eq!(answer["journals"].as_array().unwrap().len(), 3);
    assert_eq!(client.shutdown().code(), Some(0));
}

/// A garden whose `logseq/config.edn` names the template `Daily`.
fn garden_with_journal_template() -> Garden {
    let garden = Garden::copy();
    let config = garden.read("logseq/config.edn");
    let config = config.replacen('{', "{:default-templates {:journals \"Daily\"}\n ", 1);
    garden.write("logseq/config.edn", &config);
    garden.write(
        "pages/Templates.md",
        "- Daily\n  template:: Daily\n  template-including-parent:: false\n\t- Notes for <% current page %>\n",
    );
    garden
}

#[test]
fn todays_journal_with_no_file_gets_the_template_and_no_file_is_written() {
    let garden = garden_with_journal_template();
    let mut client = Client::start(&garden, Options::default());
    let answer = recent(&mut client, json!([{"date": "2030-01-03", "take": 1}])).unwrap();
    assert_eq!(
        answer["journals"][0]["template"],
        json!({"name": "Daily", "text": "- Notes for [[Jan 3rd, 2030]]"})
    );
    assert!(!garden.path("journals/2030_01_03.md").exists());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn todays_empty_journal_gets_the_template_and_a_past_one_with_no_file_does_not() {
    let garden = garden_with_journal_template();
    garden.write("journals/2030_01_03.md", "\n");
    // A link names yesterday's journal, so the view lists it without a file.
    garden.write(PLAN, "- Started on [[Jan 2nd, 2030]]\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = recent(&mut client, json!([{"date": "2030-01-03", "take": 2}])).unwrap();
    assert_eq!(answer["journals"][0]["template"]["name"], "Daily");
    assert_eq!(answer["journals"][1]["date"], "2030-01-02");
    assert_eq!(answer["journals"][1]["template"], Value::Null);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn todays_journal_with_text_gets_no_template() {
    let garden = garden_with_journal_template();
    garden.write("journals/2030_01_03.md", "- Met Ana\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = recent(&mut client, json!([{"date": "2030-01-03", "take": 1}])).unwrap();
    assert_eq!(answer["journals"][0]["template"], Value::Null);
    assert_eq!(client.shutdown().code(), Some(0));
}
