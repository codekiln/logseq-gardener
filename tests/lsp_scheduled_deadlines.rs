//! End-to-end tests of `lsg.scheduledDeadlines`, which lists the blocks scheduled or due in
//! the coming days, as Logseq's list on today's journal does.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const KITCHEN: &str = "pages/Kitchen.md";

/// Run `lsg.scheduledDeadlines` with `arguments` and return its answer.
fn scheduled(client: &mut Client, arguments: Value) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.scheduledDeadlines", "arguments": arguments}),
    )
}

#[test]
fn a_task_due_this_week_is_listed_with_its_date() {
    let garden = Garden::copy();
    garden.write(
        KITCHEN,
        "- TODO Pay rent\n  DEADLINE: <2026-12-30 Wed>\n- DONE Paid\n  DEADLINE: <2026-12-30 Wed>\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let answer = scheduled(&mut client, json!([{"date": "2026-12-28"}])).unwrap();
    assert_eq!(
        answer,
        json!([{
            "uri": garden.uri(KITCHEN),
            "range": {
                "start": {"line": 0, "character": 0},
                "end": {"line": 0, "character": 15},
            },
            "text": "TODO Pay rent  DEADLINE: <2026-12-30 Wed>",
        }])
    );
    // A week later the deadline has passed, and the task does not repeat.
    let answer = scheduled(&mut client, json!([{"date": "2027-01-04"}])).unwrap();
    assert_eq!(answer, json!([]));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_unsaved_buffer_counts() {
    let garden = Garden::copy();
    garden.write(KITCHEN, "- Notes\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(KITCHEN);
    client.open(&uri, "- Notes\n");
    client.replace(
        &uri,
        2,
        "- Notes\n",
        "- Notes\n",
        "- Notes\n\t- LATER Call\n\t  SCHEDULED: <2026-12-29 Tue>\n",
    );
    let answer = scheduled(&mut client, json!([{"date": "2026-12-28"}])).unwrap();
    assert_eq!(answer[0]["text"], "LATER Call  SCHEDULED: <2026-12-29 Tue>");
    assert_eq!(
        answer[0]["range"]["start"],
        json!({"line": 1, "character": 1})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_date_that_is_not_a_day_is_refused() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    assert!(scheduled(&mut client, json!([{"date": "soon"}])).is_err());
    assert!(scheduled(&mut client, json!(["2026-12-28"])).is_err());
    // Without a date the list counts from today, which the fixture leaves empty.
    assert!(scheduled(&mut client, json!([])).unwrap().is_array());
    assert_eq!(client.shutdown().code(), Some(0));
}
