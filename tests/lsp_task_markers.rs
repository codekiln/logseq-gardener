//! End-to-end tests of `lsg.cycleTask`: the block at a position, or every block of a range,
//! moves to its next task state, as Logseq's "Toggle TODO" writes it.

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

/// A garden that starts tasks with `TODO` and writes no clock lines.
fn todo_garden() -> Garden {
    garden_with(":preferred-workflow :todo\n :feature/enable-timetracking? false")
}

/// Run `lsg.cycleTask` at `inside` characters into the first `needle` of `text`.
fn cycle(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    inside: usize,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.cycleTask",
            "arguments": [{
                "textDocument": {"uri": uri},
                "position": client::position_of(text, needle, inside, client.utf8),
            }],
        }),
    )
}

/// Run `lsg.cycleTask` on the range from the start of `first` to the start of `end` in
/// `text`.
fn cycle_range(
    client: &mut Client,
    uri: &str,
    text: &str,
    first: &str,
    end: &str,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.cycleTask",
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

fn edits_asked(client: &Client) -> usize {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .count()
}

/// The params of the `workspace/applyEdit` request the server sent after `earlier` others.
fn edit_asked(client: &Client, earlier: usize) -> Value {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .nth(earlier)
        .unwrap_or_else(|| panic!("the server asked for no edit after {earlier} others"))["params"]
        .clone()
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
            .contains(&json!("lsg.cycleTask")),
        "{commands}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_in_a_closed_file_goes_through_the_cycle() {
    let garden = todo_garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let steps = [
        (
            Value::Null,
            json!("TODO"),
            "Mark as TODO",
            "- TODO Pear tart\n",
        ),
        (
            json!("TODO"),
            json!("DOING"),
            "Mark as DOING",
            "- DOING Pear tart\n",
        ),
        (
            json!("DOING"),
            json!("DONE"),
            "Mark as DONE",
            "- DONE Pear tart\n",
        ),
        (
            json!("DONE"),
            Value::Null,
            "Remove the DONE marker",
            "- Pear tart\n",
        ),
    ];
    for (step, (from, to, title, line)) in steps.into_iter().enumerate() {
        let text = garden.read(RECIPES);
        // From the block's property line, which is one of its own lines.
        let answer = cycle(&mut client, &uri, &text, "type:: recipe\n\t- {{embed", 3).unwrap();
        assert_eq!(answer, json!({"from": from, "to": to, "title": title}));
        let params = edit_asked(&client, step);
        assert_eq!(params["label"], title);
        assert!(params["edit"]["documentChanges"][0]["textDocument"]["version"].is_null());
        client.apply_edit(&params["edit"]);
        client.files_changed(&[(&uri, 2)]);
        let written = garden.read(RECIPES);
        assert!(written.contains(line), "{written}");
        assert!(written.contains("Pear tart\n  type:: recipe\n\t- {{embed"));
    }
    assert_eq!(garden.read(RECIPES), Garden::copy().read(RECIPES));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_heading_block_in_an_open_buffer_gets_its_marker_after_the_marks() {
    let garden = todo_garden();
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
    let edited = client.replace(&uri, 4, &text, "- Ideas", "\t- ## 🍎 Café plans\n- Ideas");
    let answer = cycle(&mut client, &uri, &edited, "Café plans", 2).unwrap();
    assert_eq!(answer["to"], "TODO");
    let params = client.wait_for_server_request("workspace/applyEdit");
    let change = &params["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["uri"], uri);
    assert_eq!(change["textDocument"]["version"], 4);
    let line = edited
        .lines()
        .position(|line| line.contains("Café plans"))
        .unwrap();
    assert_eq!(
        change["edits"],
        json!([{
            "range": {
                "start": {"line": line, "character": 6},
                "end": {"line": line, "character": 6},
            },
            "newText": "TODO ",
        }])
    );

    // A marker outside the cycle starts the workflow again, and a marker that ends the line
    // is replaced without a space after it.
    let waiting = client.replace(&uri, 5, &edited, "## 🍎 Café plans", "WAITING");
    let answer = cycle(&mut client, &uri, &waiting, "WAITING", 0).unwrap();
    assert_eq!(
        answer,
        json!({"from": "WAITING", "to": "TODO", "title": "Mark as TODO"})
    );
    let params = edit_asked(&client, 1);
    assert_eq!(
        params["edit"]["documentChanges"][0]["edits"],
        json!([{
            "range": {
                "start": {"line": line, "character": 3},
                "end": {"line": line, "character": 10},
            },
            "newText": "TODO",
        }])
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn every_block_of_a_range_moves_from_its_own_marker_in_one_edit() {
    let garden = todo_garden();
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
        "- TODO Plan 🍎\n\t- DOING Sow\n\t-\n\t- DONE Reap\n\t- Rest\n- Ideas",
    );
    // The range ends at the start of the line of `- Ideas`, which is the line after it.
    let answer = cycle_range(&mut client, &uri, &edited, "- TODO Plan", "- Ideas").unwrap();
    assert_eq!(
        answer,
        json!({
            "steps": [
                {"from": "TODO", "to": "DOING", "title": "Mark as DOING"},
                {"from": "DOING", "to": "DONE", "title": "Mark as DONE"},
                {"from": "DONE", "to": null, "title": "Remove the DONE marker"},
                {"from": null, "to": "TODO", "title": "Mark as TODO"},
            ],
            "title": "Move 4 blocks to their next task state",
        })
    );
    assert_eq!(edits_asked(&client), 1);
    let params = edit_asked(&client, 0);
    assert_eq!(params["label"], "Move 4 blocks to their next task state");
    let change = &params["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["version"], 2);
    let line = edited
        .lines()
        .position(|line| line.contains("TODO Plan"))
        .unwrap();
    let edit = |line: usize, start: u32, end: u32, text: &str| {
        json!({
            "range": {
                "start": {"line": line, "character": start},
                "end": {"line": line, "character": end},
            },
            "newText": text,
        })
    };
    assert_eq!(
        change["edits"],
        json!([
            edit(line, 2, 7, "DOING "),
            edit(line + 1, 3, 9, "DONE "),
            edit(line + 3, 3, 8, ""),
            edit(line + 4, 3, 3, "TODO "),
        ])
    );

    // A range inside one line takes the block that line belongs to.
    let answer = cycle_range(&mut client, &uri, &edited, "\t- DOING Sow", "\t- DOING Sow").unwrap();
    assert_eq!(
        answer["steps"],
        json!([{"from": "DOING", "to": "DONE", "title": "Mark as DONE"}])
    );
    assert_eq!(answer["title"], "Mark as DONE");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_in_a_closed_file_takes_the_block_of_a_property_line() {
    let garden = todo_garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let answer = cycle_range(
        &mut client,
        &uri,
        &text,
        "  type:: recipe\n\t- {{embed",
        "\t- {{embed [[Fruit/Pear]]",
    )
    .unwrap();
    assert_eq!(answer["title"], "Mark as TODO");
    let params = edit_asked(&client, 0);
    assert!(params["edit"]["documentChanges"][0]["textDocument"]["version"].is_null());
    client.apply_edit(&params["edit"]);
    let written = garden.read(RECIPES);
    assert!(
        written.contains("- TODO Pear tart\n  type:: recipe\n\t- {{embed [[Fruit/Pear]]}}\n"),
        "{written}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

/// Whether `stamp` reads as a time in a `CLOCK:` line, such as `2026-12-03 Thu 15:20:11`,
/// or `2026-12-03 Thu 15:20` without `seconds`. The server writes its own clock's time.
fn is_stamp(stamp: &str, seconds: bool) -> bool {
    let shape = if seconds {
        "dddd-dd-dd www dd:dd:dd"
    } else {
        "dddd-dd-dd www dd:dd"
    };
    stamp.len() == shape.len()
        && stamp.chars().zip(shape.chars()).all(|(c, s)| match s {
            'd' => c.is_ascii_digit(),
            'w' => c.is_ascii_alphabetic(),
            _ => c == s,
        })
}

/// The time an open `CLOCK: [<time>]` line starts at.
fn open_clock(line: &str) -> &str {
    line.trim_start()
        .strip_prefix("CLOCK: [")
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or_else(|| panic!("{line} is no open clock line"))
}

#[test]
fn a_range_in_a_garden_that_tracks_time_writes_the_clock_lines() {
    let garden = garden_with(":preferred-workflow :todo");
    let text = garden.read(RECIPES).replace(
        "- Ideas\n",
        "- TODO Sow\n- DOING Reap\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 09:00:00]\n  :END:\n- Ideas\n",
    );
    garden.write(RECIPES, &text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let answer = cycle_range(
        &mut client,
        &uri,
        &text,
        "- TODO Sow",
        "\t- [[Fruit/Quince]]",
    )
    .unwrap();
    assert_eq!(
        answer,
        json!({
            "steps": [
                {"from": "TODO", "to": "DOING", "title": "Mark as DOING"},
                {"from": "DOING", "to": "DONE", "title": "Mark as DONE"},
                {"from": null, "to": "TODO", "title": "Mark as TODO"},
            ],
            "title": "Move 3 blocks to their next task state",
        })
    );
    let params = edit_asked(&client, 0);
    assert_eq!(
        params["edit"]["documentChanges"][0]["edits"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    client.apply_edit(&params["edit"]);
    let written = garden.read(RECIPES);
    let lines: Vec<&str> = written
        .lines()
        .skip_while(|line| *line != "- DOING Sow")
        .collect();
    assert_eq!(lines[1..2], ["  :LOGBOOK:"], "{written}");
    assert!(is_stamp(open_clock(lines[2]), true), "{written}");
    assert_eq!(
        lines[3..6],
        ["  :END:", "- DONE Reap", "  :LOGBOOK:"],
        "{written}"
    );
    let closed = lines[6]
        .strip_prefix("  CLOCK: [2026-12-03 Thu 09:00:00]--[")
        .unwrap();
    let (end, span) = closed.split_once("] =>  ").unwrap();
    assert!(is_stamp(end, true), "{written}");
    // The span counts hours past 99 once the fixed start is more than 100
    // hours ago, so check its shape, H+:MM:SS, rather than its length.
    let parts: Vec<&str> = span.split(':').collect();
    assert!(
        parts.len() == 3
            && parts[0].len() >= 2
            && parts[1..].iter().all(|part| part.len() == 2)
            && parts
                .iter()
                .all(|part| part.bytes().all(|b| b.is_ascii_digit())),
        "{written}"
    );
    assert_eq!(lines[7..9], ["  :END:", "- TODO Ideas"], "{written}");

    // The page properties and the blank line after them hold no block.
    let refused = cycle_range(
        &mut client,
        &uri,
        &text,
        "type:: [[Category]]",
        "- Apple cake",
    );
    let error = refused.expect_err("the page properties hold no block");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("no block in the range holds text to mark"),
        "{error}"
    );
    assert_eq!(edits_asked(&client), 1);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_garden_without_a_workflow_starts_with_later() {
    let garden = garden_with(":feature/enable-timetracking? false");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let answer = cycle(&mut client, &uri, &text, "Pear tart", 2).unwrap();
    assert_eq!(
        answer,
        json!({"from": null, "to": "LATER", "title": "Mark as LATER"})
    );
    let later = client.replace(&uri, 2, &text, "- Pear tart", "- LATER Pear tart");
    let answer = cycle(&mut client, &uri, &later, "Pear tart", 2).unwrap();
    assert_eq!(
        answer,
        json!({"from": "LATER", "to": "NOW", "title": "Mark as NOW"})
    );
    let now = client.replace(&uri, 3, &later, "- LATER Pear tart", "- NOW Pear tart");
    let answer = cycle(&mut client, &uri, &now, "Pear tart", 2).unwrap();
    assert_eq!(
        answer,
        json!({"from": "NOW", "to": "DONE", "title": "Mark as DONE"})
    );
    assert_eq!(edits_asked(&client), 3);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_garden_that_tracks_time_clocks_a_task_in_and_out() {
    // The fixture's settings leave time tracking on, as Logseq does without the key.
    let garden = garden_with(":preferred-workflow :todo");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let titles = [
        "Mark as TODO",
        "Mark as DOING",
        "Mark as DONE",
        "Remove the DONE marker",
    ];
    for (step, title) in titles.into_iter().enumerate() {
        let text = garden.read(RECIPES);
        let answer = cycle(&mut client, &uri, &text, "Pear tart", 2).unwrap();
        assert_eq!(answer["title"], title);
        client.apply_edit(&edit_asked(&client, step)["edit"]);
        client.files_changed(&[(&uri, 2)]);
    }
    // The logbook goes after the block's properties, and the task that ended closes its
    // line.
    let written = garden.read(RECIPES);
    let lines: Vec<&str> = written
        .lines()
        .skip_while(|line| *line != "- Pear tart")
        .collect();
    assert_eq!(lines[1..3], ["  type:: recipe", "  :LOGBOOK:"], "{written}");
    let (start, rest) = lines[3]
        .strip_prefix("  CLOCK: [")
        .and_then(|line| line.split_once("]--["))
        .unwrap();
    let (end, span) = rest.split_once("] =>  ").unwrap();
    assert!(is_stamp(start, true) && is_stamp(end, true), "{written}");
    // The steps ran within a minute.
    assert!(span.starts_with("00:00:"), "{written}");
    assert_eq!(
        lines[4..6],
        ["  :END:", "\t- {{embed [[Fruit/Pear]]}}"],
        "{written}"
    );
    assert_eq!(edits_asked(&client), 4);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_garden_without_seconds_writes_minutes() {
    let garden =
        garden_with(":preferred-workflow :todo\n :logbook/settings {:with-second-support? false}");
    let text = garden
        .read(RECIPES)
        .replace("- Pear tart", "- TODO Pear tart");
    garden.write(RECIPES, &text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    cycle(&mut client, &uri, &text, "Pear tart", 2).unwrap();
    client.apply_edit(&edit_asked(&client, 0)["edit"]);
    let written = garden.read(RECIPES);
    let clock = written
        .lines()
        .find(|line| line.contains("CLOCK: ["))
        .unwrap();
    assert!(is_stamp(open_clock(clock), false), "{written}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_position_without_text_to_mark_is_refused_with_a_message() {
    let garden = todo_garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    // The page properties come before the first block.
    let refused = cycle(&mut client, &uri, &text, "type:: [[Category]]", 2);
    let error = refused.expect_err("the page properties are in no block");
    assert!(
        error["message"].as_str().unwrap().contains("in no block"),
        "{error}"
    );
    let shown = client.wait_for_notification("window/showMessage");
    assert_eq!(shown["message"], error["message"]);

    client.open(&uri, &text);
    let edited = client.replace(
        &uri,
        2,
        &text,
        "- Ideas",
        "-\n- ```rust\n  fn main() {}\n  ```\n- > A quote\n- Ideas",
    );
    for needle in ["-\n- ```", "```rust", "fn main", "> A quote"] {
        let refused = cycle(&mut client, &uri, &edited, needle, 0);
        let error = refused.expect_err(needle);
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("no text to mark"),
            "{error}"
        );
    }
    assert_eq!(edits_asked(&client), 0);

    let outside = client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.cycleTask",
            "arguments": [{
                "textDocument": {"uri": "file:///nowhere/pages/None.md"},
                "position": {"line": 0, "character": 0},
            }],
        }),
    );
    assert!(outside.is_err());
    let none = client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.cycleTask", "arguments": []}),
    );
    assert!(none.is_err());
    let neither = client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.cycleTask", "arguments": [{"textDocument": {"uri": uri}}]}),
    );
    assert!(neither.is_err());
    assert_eq!(client.shutdown().code(), Some(0));
}
