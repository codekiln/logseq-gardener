//! End-to-end tests of `lsg.nowAndNext`, which lists the tasks of the NOW and NEXT lists that
//! Logseq's default queries show below today's journal.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const TODAY: &str = "journals/2026_12_28.md";
const TOMORROW: &str = "journals/2026_12_29.md";

/// Run `lsg.nowAndNext` with `arguments` and return its answer.
fn now_next(client: &mut Client, arguments: Value) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.nowAndNext", "arguments": arguments}),
    )
}

#[test]
fn a_task_in_progress_comes_before_a_task_for_tomorrow() {
    let garden = Garden::copy();
    garden.write(TODAY, "- NOW Draft\n- DONE Paid\n");
    garden.write(TOMORROW, "- TODO Buy milk\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = now_next(&mut client, json!([{"date": "2026-12-28"}])).unwrap();
    assert_eq!(
        answer,
        json!([
            {
                "uri": garden.uri(TODAY),
                "range": {
                    "start": {"line": 0, "character": 0},
                    "end": {"line": 0, "character": 11},
                },
                "text": "NOW: NOW Draft",
            },
            {
                "uri": garden.uri(TOMORROW),
                "range": {
                    "start": {"line": 0, "character": 0},
                    "end": {"line": 0, "character": 15},
                },
                "text": "NEXT: TODO Buy milk",
            },
        ])
    );
    // Three weeks later both journals are out of reach.
    let answer = now_next(&mut client, json!([{"date": "2027-01-18"}])).unwrap();
    assert_eq!(answer, json!([]));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_unsaved_buffer_counts() {
    let garden = Garden::copy();
    garden.write(TODAY, "- Notes\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(TODAY);
    client.open(&uri, "- Notes\n");
    client.replace(&uri, 2, "- Notes\n", "- Notes\n", "- Notes\n- NOW Write\n");
    let answer = now_next(&mut client, json!([{"date": "2026-12-28"}])).unwrap();
    assert_eq!(answer[0]["text"], "NOW: NOW Write");
    assert_eq!(
        answer[0]["range"]["start"],
        json!({"line": 1, "character": 0})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_date_that_is_not_a_day_is_refused() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    assert!(now_next(&mut client, json!([{"date": "soon"}])).is_err());
    assert!(now_next(&mut client, json!(["2026-12-28"])).is_err());
    assert!(now_next(&mut client, json!([])).unwrap().is_array());
    assert_eq!(client.shutdown().code(), Some(0));
}
