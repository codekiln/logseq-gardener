//! End-to-end tests of `lsg.toggleTaskDone`: the task at a position, or the tasks of a
//! range, are checked or unchecked, as a click on Logseq's checkbox does.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";
const CONFIG: &str = "logseq/config.edn";

/// A copy of the fixture garden whose settings end with `settings`.
fn garden_with(settings: &str) -> Garden {
    let garden = Garden::copy();
    let config = garden.read(CONFIG);
    let config = config.trim_end().strip_suffix('}').unwrap();
    garden.write(CONFIG, &format!("{config}\n {settings}}}\n"));
    garden
}

/// Run `lsg.toggleTaskDone` at `inside` characters into the first `needle` of `text`.
fn toggle(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    inside: usize,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.toggleTaskDone",
            "arguments": [{
                "textDocument": {"uri": uri},
                "position": client::position_of(text, needle, inside, client.utf8),
            }],
        }),
    )
}

/// Run `lsg.toggleTaskDone` on the range from the start of `first` to the start of `end`.
fn toggle_range(
    client: &mut Client,
    uri: &str,
    text: &str,
    first: &str,
    end: &str,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.toggleTaskDone",
            "arguments": [{
                "textDocument": {"uri": uri},
                "range": {
                    "start": client::position_of(text, first, 0, client.utf8),
                    "end": client::position_of(text, end, 0, client.utf8),
                },
            }],
        }),
    )
}

fn edits(client: &Client) -> Vec<Value> {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .map(|request| request["params"].clone())
        .collect()
}

#[test]
fn the_server_advertises_the_command() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands
            .as_array()
            .unwrap()
            .contains(&json!("lsg.toggleTaskDone")),
        "{commands}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_todo_is_checked_and_unchecked_in_a_closed_file() {
    let garden = garden_with(":preferred-workflow :todo\n :feature/enable-timetracking? false");
    let text = garden
        .read(RECIPES)
        .replace("- Pear tart", "- TODO Pear tart");
    garden.write(RECIPES, &text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let steps = [
        ("TODO", "DONE", "- DONE Pear tart\n"),
        ("DONE", "TODO", "- TODO Pear tart\n"),
    ];
    for (step, (from, to, line)) in steps.into_iter().enumerate() {
        let text = garden.read(RECIPES);
        let answer = toggle(&mut client, &uri, &text, "Pear tart", 2).unwrap();
        let title = format!("Mark as {to}");
        assert_eq!(answer, json!({"from": from, "to": to, "title": title}));
        let params = &edits(&client)[step];
        assert_eq!(params["label"], title);
        client.apply_edit(&params["edit"]);
        client.files_changed(&[(&uri, 2)]);
        assert!(garden.read(RECIPES).contains(line));
    }
    assert_eq!(garden.read(RECIPES), text);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn every_open_marker_is_checked_and_done_reopens_as_later() {
    // The fixture garden has no workflow setting, so it starts tasks with LATER.
    let garden = garden_with(":feature/enable-timetracking? false");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let mut current = text.clone();
    let mut old = "- Pear tart".to_owned();
    let markers = [
        "TODO",
        "LATER",
        "DOING",
        "NOW",
        "IN-PROGRESS",
        "WAIT",
        "WAITING",
        "DONE",
    ];
    for (version, marker) in (2..).zip(markers) {
        let new = format!("- {marker} Pear tart");
        current = client.replace(&uri, version, &current, &old, &new);
        old = new;
        let answer = toggle(&mut client, &uri, &current, "Pear tart", 2).unwrap();
        assert_eq!(answer["from"], marker);
        if marker != "DONE" {
            assert_eq!(answer["to"], "DONE");
        }
    }
    let answer = toggle(&mut client, &uri, &current, "Pear tart", 2).unwrap();
    assert_eq!(
        answer,
        json!({"from": "DONE", "to": "LATER", "title": "Mark as LATER"})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_without_a_checkbox_is_refused_with_a_message() {
    let garden = garden_with(":feature/enable-timetracking? false");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let edited = client.replace(
        &uri,
        2,
        &text,
        "- Ideas",
        "- CANCELED Pie\n- CANCELLED Cake\n- Ideas",
    );
    for needle in ["Pie", "Cake", "Ideas"] {
        let error = toggle(&mut client, &uri, &edited, needle, 0).expect_err(needle);
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("no task with a checkbox"),
            "{error}"
        );
        let shown = client.wait_for_notification("window/showMessage");
        assert_eq!(shown["message"], error["message"]);
    }
    let error = toggle_range(&mut client, &uri, &edited, "- CANCELED", "- Ideas")
        .expect_err("a range without a checkbox");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("no block in the range"),
        "{error}"
    );
    assert!(edits(&client).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_checks_its_open_tasks_and_then_reopens_them() {
    let garden = garden_with(":preferred-workflow :todo\n :feature/enable-timetracking? false");
    let mut client = Client::start(
        &garden,
        Options {
            utf8: false,
            ..Options::default()
        },
    );
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let edited = client.replace(
        &uri,
        2,
        &text,
        "- Ideas",
        "- TODO Plan 🍎\n\t- DONE Sow\n\t- Rest\n\t- LATER Reap\n- Ideas",
    );
    // An open task is in the range, so the open tasks get DONE and the rest stay.
    let answer = toggle_range(&mut client, &uri, &edited, "- TODO Plan", "- Ideas").unwrap();
    assert_eq!(
        answer,
        json!({
            "steps": [
                {"from": "TODO", "to": "DONE", "title": "Mark as DONE"},
                {"from": "LATER", "to": "DONE", "title": "Mark as DONE"},
            ],
            "title": "Mark 2 blocks as DONE",
        })
    );
    let params = &edits(&client)[0];
    assert_eq!(params["label"], "Mark 2 blocks as DONE");
    let change = &params["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["version"], 2);
    assert_eq!(change["edits"].as_array().unwrap().len(), 2);

    // Every task of the range is DONE, so each one opens again.
    let done = client.replace(
        &uri,
        3,
        &edited,
        "- TODO Plan 🍎\n\t- DONE Sow\n\t- Rest\n\t- LATER Reap",
        "- DONE Plan 🍎\n\t- DONE Sow\n\t- Rest\n\t- DONE Reap",
    );
    let answer = toggle_range(&mut client, &uri, &done, "- DONE Plan", "- Ideas").unwrap();
    assert_eq!(answer["title"], "Mark 3 blocks as TODO");
    assert_eq!(answer["steps"].as_array().unwrap().len(), 3);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn checking_a_doing_task_closes_its_clock_line() {
    let garden = garden_with(":preferred-workflow :todo");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden
        .read(RECIPES)
        .replace("- Pear tart", "- TODO Pear tart");
    garden.write(RECIPES, &text);
    client.files_changed(&[(&uri, 2)]);
    // \t starts the task, which opens a clock line, and the checkbox ends it.
    let started = client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.cycleTask",
            "arguments": [{
                "textDocument": {"uri": uri},
                "position": client::position_of(&text, "Pear tart", 2, client.utf8),
            }],
        }),
    );
    assert_eq!(started.unwrap()["to"], "DOING");
    client.apply_edit(&edits(&client)[0]["edit"]);
    client.files_changed(&[(&uri, 2)]);
    let doing = garden.read(RECIPES);
    let answer = toggle(&mut client, &uri, &doing, "Pear tart", 2).unwrap();
    assert_eq!(answer["to"], "DONE");
    let params = &edits(&client)[1];
    assert_eq!(
        params["edit"]["documentChanges"][0]["edits"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "{params}"
    );
    client.apply_edit(&params["edit"]);
    let written = garden.read(RECIPES);
    assert!(written.contains("- DONE Pear tart\n"), "{written}");
    assert!(written.contains("] =>  "), "{written}");

    // A TODO that never started writes no clock line.
    let todo = written.replace("- DONE Pear tart", "- TODO Pear tart");
    garden.write(RECIPES, &todo);
    client.files_changed(&[(&uri, 2)]);
    toggle(&mut client, &uri, &todo, "Pear tart", 2).unwrap();
    let params = &edits(&client)[2];
    assert_eq!(
        params["edit"]["documentChanges"][0]["edits"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "{params}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_repeating_task_moves_its_date_forward_and_stays_open() {
    let garden = garden_with(":preferred-workflow :todo\n :feature/enable-timetracking? false");
    let text = garden.read(RECIPES).replace(
        "- Pear tart\n  type:: recipe\n",
        "- TODO Pear tart\n  type:: recipe\n  SCHEDULED: <2026-12-04 Fri +1d>\n",
    );
    garden.write(RECIPES, &text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let answer = toggle(&mut client, &uri, &text, "Pear tart", 2).unwrap();
    let title = "Mark as DONE and repeat on 2026-12-05 Sat";
    assert_eq!(
        answer,
        json!({"from": "TODO", "to": "TODO", "title": title})
    );
    let params = &edits(&client)[0];
    assert_eq!(params["label"], title);
    client.apply_edit(&params["edit"]);
    let written = garden.read(RECIPES);
    assert!(
        written.contains(
            "- TODO Pear tart\n  type:: recipe\n  SCHEDULED: <2026-12-05 Sat +1d>\n  :LOGBOOK:\n  * State \"DONE\" from \"TODO\" ["
        ),
        "{written}"
    );
    assert!(written.contains("]\n  :END:\n\t- {{embed"), "{written}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_counts_a_repeating_task_among_those_it_checks() {
    let garden = garden_with(":preferred-workflow :todo\n :feature/enable-timetracking? false");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let edited = client.replace(
        &uri,
        2,
        &text,
        "- Ideas",
        "- TODO Sow\n  DEADLINE: <2026-12-04 Fri +1w>\n- TODO Reap\n- Ideas",
    );
    let answer = toggle_range(&mut client, &uri, &edited, "- TODO Sow", "- Ideas").unwrap();
    assert_eq!(answer["title"], "Mark 2 blocks as DONE");
    assert_eq!(
        answer["steps"][0]["title"],
        "Mark as DONE and repeat on 2026-12-11 Fri"
    );
    assert_eq!(answer["steps"][1]["to"], "DONE");
    assert_eq!(client.shutdown().code(), Some(0));
}
