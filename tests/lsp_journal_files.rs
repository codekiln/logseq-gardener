//! End-to-end tests of `lsg.journalFiles`, which answers with the journal files an editor
//! searches for a range of dates, newest first.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn garden() -> Garden {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("journals/2026_11_30.md", "- Crisp November.\n");
    garden.write("journals/2026_12_01.md", "- Crisp December.\n");
    garden.write("journals/2026_12_28.md", "- Crisp late December.\n");
    garden.write("journals/2027_01_01.md", "- Crisp new year.\n");
    garden.write("pages/2026-12-05.md", "- A page titled like a date.\n");
    garden.write("pages/Fruit.md", "- Crisp [[Dec 2nd, 2026]].\n");
    garden
}

/// The answer's name and its files relative to the garden root, or `None` for null.
fn files(client: &mut Client, garden: &Garden, argument: Value) -> Option<(String, Vec<String>)> {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.journalFiles", "arguments": [argument]}),
    );
    if answer.is_null() {
        return None;
    }
    let files = answer["files"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|uri| {
            client::uri_to_path(uri.as_str().unwrap())
                .strip_prefix(&garden.root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    Some((answer["name"].as_str().unwrap().to_owned(), files))
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn a_month_answers_with_its_journals_newest_first() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let (name, found) = files(&mut client, &garden, json!({"range": "2026-12"})).unwrap();
    assert_eq!(name, "journals 2026-12");
    assert_eq!(
        found,
        strings(&["journals/2026_12_28.md", "journals/2026_12_01.md"])
    );
}

#[test]
fn a_year_a_day_and_a_span() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let (_, year) = files(&mut client, &garden, json!({"range": "2026"})).unwrap();
    assert_eq!(
        year,
        strings(&[
            "journals/2026_12_28.md",
            "journals/2026_12_01.md",
            "journals/2026_11_30.md",
        ])
    );
    let (_, day) = files(&mut client, &garden, json!({"range": "2026-12-01"})).unwrap();
    assert_eq!(day, strings(&["journals/2026_12_01.md"]));
    let (name, span) = files(
        &mut client,
        &garden,
        json!({"range": " 2026-11-30 .. 2026-12-01 "}),
    )
    .unwrap();
    assert_eq!(name, "journals 2026-11-30 .. 2026-12-01");
    assert_eq!(
        span,
        strings(&["journals/2026_12_01.md", "journals/2026_11_30.md"])
    );
}

#[test]
fn a_journal_answers_for_its_month_its_year_and_every_journal() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("journals/2026_12_01.md");
    let mut answer = |up: usize| {
        files(
            &mut client,
            &garden,
            json!({"textDocument": {"uri": uri}, "up": up}),
        )
        .unwrap()
    };
    let (name, month) = answer(0);
    assert_eq!(name, "journals 2026-12");
    assert_eq!(month.len(), 2);
    let (name, year) = answer(1);
    assert_eq!(name, "journals 2026");
    assert_eq!(year.len(), 3);
    let (name, every) = answer(2);
    assert_eq!(name, "journals");
    assert_eq!(
        every.first().map(String::as_str),
        Some("journals/2027_01_01.md")
    );
    assert_eq!(every.len(), 4);
}

#[test]
fn a_garden_with_its_own_journal_file_names() {
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        "{:journal/file-name-format \"yyyy-MM-dd\"}\n",
    );
    garden.write("journals/2026-12-28.md", "- Crisp.\n");
    let mut client = Client::start(&garden, Options::default());
    let (_, found) = files(&mut client, &garden, json!({"range": "2026-12"})).unwrap();
    assert_eq!(found, strings(&["journals/2026-12-28.md"]));
}

#[test]
fn what_is_not_a_range_or_a_journal_gets_null() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    for range in ["Fruit", "2026-02-30", "2026-12..2026-11", "Dec 1st, 2026"] {
        assert_eq!(
            files(&mut client, &garden, json!({"range": range})),
            None,
            "{range}"
        );
    }
    let page = json!({"textDocument": {"uri": garden.uri("pages/Fruit.md")}});
    assert_eq!(files(&mut client, &garden, page), None);
    assert_eq!(files(&mut client, &garden, json!({})), None);
}
