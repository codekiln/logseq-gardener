//! End-to-end tests of `lsg.switchTask`: the task at a position, or the tasks of a range,
//! swap between to do and started, as a click on Logseq's marker switch does.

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

/// Run `command` at `inside` characters into the first `needle` of `text`.
fn run_at(
    client: &mut Client,
    command: &str,
    uri: &str,
    text: &str,
    needle: &str,
    inside: usize,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": command,
            "arguments": [{
                "textDocument": {"uri": uri},
                "position": client::position_of(text, needle, inside, client.utf8),
            }],
        }),
    )
}

/// Run `lsg.switchTask` at `inside` characters into the first `needle` of `text`.
fn switch(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    inside: usize,
) -> Result<Value, Value> {
    run_at(client, "lsg.switchTask", uri, text, needle, inside)
}

/// Run `lsg.switchTask` on the range from the start of `first` to the start of `end`.
fn switch_range(
    client: &mut Client,
    uri: &str,
    text: &str,
    first: &str,
    end: &str,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.switchTask",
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

fn edit_count(params: &Value) -> usize {
    params["edit"]["documentChanges"][0]["edits"]
        .as_array()
        .unwrap()
        .len()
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
            .contains(&json!("lsg.switchTask")),
        "{commands}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_todo_starts_and_goes_back_in_a_closed_file() {
    let garden = garden_with(":feature/enable-timetracking? false");
    let text = garden
        .read(RECIPES)
        .replace("- Pear tart", "- TODO Pear tart");
    garden.write(RECIPES, &text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let steps = [
        ("TODO", "DOING", "- DOING Pear tart\n"),
        ("DOING", "TODO", "- TODO Pear tart\n"),
    ];
    for (step, (from, to, line)) in steps.into_iter().enumerate() {
        let text = garden.read(RECIPES);
        let answer = switch(&mut client, &uri, &text, "Pear tart", 2).unwrap();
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
fn later_and_now_swap_whatever_the_workflow() {
    let garden = garden_with(":preferred-workflow :todo\n :feature/enable-timetracking? false");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let edited = client.replace(&uri, 2, &text, "- Pear tart", "- NOW Pear tart");
    let answer = switch(&mut client, &uri, &edited, "Pear tart", 2).unwrap();
    assert_eq!(
        answer,
        json!({"from": "NOW", "to": "LATER", "title": "Mark as LATER"})
    );
    let later = client.replace(&uri, 3, &edited, "- NOW Pear tart", "- LATER Pear tart");
    let answer = switch(&mut client, &uri, &later, "Pear tart", 2).unwrap();
    assert_eq!(answer["to"], "NOW");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_without_a_switch_is_refused_with_a_message() {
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
        "- DONE Pie\n- WAITING Cake\n- CANCELED Tea\n- Ideas",
    );
    for needle in ["Pie", "Cake", "Tea", "Ideas"] {
        let error = switch(&mut client, &uri, &edited, needle, 0).expect_err(needle);
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("no TODO, DOING, LATER or NOW task"),
            "{error}"
        );
        let shown = client.wait_for_notification("window/showMessage");
        assert_eq!(shown["message"], error["message"]);
    }
    let error = switch_range(&mut client, &uri, &edited, "- DONE Pie", "- Ideas")
        .expect_err("a range without a switch");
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
fn a_range_puts_its_started_tasks_back_and_then_starts_them() {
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
        "- TODO Plan 🍎\n\t- DOING Sow\n\t- DONE Rest\n\t- NOW Reap\n- Ideas",
    );
    // A started task is in the range, so the started tasks go back and the rest stay.
    let answer = switch_range(&mut client, &uri, &edited, "- TODO Plan", "- Ideas").unwrap();
    assert_eq!(
        answer,
        json!({
            "steps": [
                {"from": "DOING", "to": "TODO", "title": "Mark as TODO"},
                {"from": "NOW", "to": "LATER", "title": "Mark as LATER"},
            ],
            "title": "Mark 2 blocks as TODO",
        })
    );
    let params = &edits(&client)[0];
    assert_eq!(params["label"], "Mark 2 blocks as TODO");
    let change = &params["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["version"], 2);
    assert_eq!(edit_count(params), 2);

    // No task of the range is started, so each TODO and LATER starts.
    let waiting = client.replace(
        &uri,
        3,
        &edited,
        "- TODO Plan 🍎\n\t- DOING Sow\n\t- DONE Rest\n\t- NOW Reap",
        "- TODO Plan 🍎\n\t- TODO Sow\n\t- DONE Rest\n\t- LATER Reap",
    );
    let answer = switch_range(&mut client, &uri, &waiting, "- TODO Plan", "- Ideas").unwrap();
    let to: Vec<&Value> = answer["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| &step["to"])
        .collect();
    assert_eq!(to, [&json!("DOING"), &json!("DOING"), &json!("NOW")]);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn starting_opens_a_clock_line_and_going_back_closes_it() {
    let garden = garden_with(":preferred-workflow :todo");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden
        .read(RECIPES)
        .replace("- Pear tart", "- TODO Pear tart");
    garden.write(RECIPES, &text);
    client.files_changed(&[(&uri, 2)]);
    let answer = switch(&mut client, &uri, &text, "Pear tart", 2).unwrap();
    assert_eq!(answer["to"], "DOING");
    let params = &edits(&client)[0];
    assert_eq!(edit_count(params), 2, "{params}");
    client.apply_edit(&params["edit"]);
    client.files_changed(&[(&uri, 2)]);
    let doing = garden.read(RECIPES);
    assert!(doing.contains("CLOCK: ["), "{doing}");

    let answer = switch(&mut client, &uri, &doing, "Pear tart", 2).unwrap();
    assert_eq!(answer["to"], "TODO");
    let params = &edits(&client)[1];
    assert_eq!(edit_count(params), 2, "{params}");
    client.apply_edit(&params["edit"]);
    let written = garden.read(RECIPES);
    assert!(written.contains("- TODO Pear tart\n"), "{written}");
    assert!(written.contains("] =>  "), "{written}");
    assert_eq!(client.shutdown().code(), Some(0));
}
