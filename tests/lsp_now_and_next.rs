//! End-to-end tests of `lsg.nowAndNext`, which lists the results of the default queries that
//! Logseq shows below today's journal: NOW and NEXT in the fixture garden, as in a new graph.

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
                "text": "🔨 NOW: NOW Draft",
            },
            {
                "uri": garden.uri(TOMORROW),
                "range": {
                    "start": {"line": 0, "character": 0},
                    "end": {"line": 0, "character": 15},
                },
                "text": "📅 NEXT: TODO Buy milk",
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
    assert_eq!(answer[0]["text"], "🔨 NOW: NOW Write");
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

#[test]
fn a_graphs_own_queries_run_over_blocks_and_one_it_cant_run_says_so() {
    let garden = Garden::copy();
    garden.write(
        "logseq/config.edn",
        r#"{:journal/file-name-format "yyyy_MM_dd"
 :default-queries
 {:journals [{:title "Waiting" :query (task WAITING)}
             {:title "Doing" :query [:find (pull ?b [*]) :where [?b :block/marker "DOING"]]}
             {:title "Open" :query [:find (pull ?b [*]) :where [?b :block/created-at ?d]]}
             {:title "Doing count" :query [:find (count ?b) :where [?b :block/marker "DOING"]]}]}}
"#,
    );
    garden.write(TODAY, "- WAITING Reply\n- NOW Draft\n- DOING Review\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = now_next(&mut client, json!([{"date": "2026-12-28"}])).unwrap();
    assert_eq!(answer[0]["text"], "Waiting: WAITING Reply");
    assert_eq!(answer[0]["uri"], json!(garden.uri(TODAY)));
    assert_eq!(answer[1]["text"], "Doing: DOING Review");
    assert_eq!(
        answer[2],
        json!({"text": "Open: lsg can't run this query yet: it uses :block/created-at"})
    );
    // A value has no file, so its item has only a text.
    assert_eq!(answer[3], json!({"text": "Doing count: 1"}));
    assert_eq!(answer.as_array().unwrap().len(), 4);
    assert_eq!(client.shutdown().code(), Some(0));
}
