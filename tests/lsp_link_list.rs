//! End-to-end tests of `lsg.links` in `lsg lsp`: the range of each Logseq link in a
//! document, in order, which the `]r` and `[r` keys step between.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options, offset_of};
use serde_json::{Value, json};

/// The text of each link `lsg.links` lists for `text`, opened as a new page.
fn links_in(utf8: bool, text: &str) -> Vec<String> {
    let garden = Garden::copy();
    let mut client = Client::start(
        &garden,
        Options {
            utf8,
            ..Options::default()
        },
    );
    let uri = garden.uri("pages/Steps.md");
    client.open(&uri, text);
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.links", "arguments": [uri]}),
    );
    let found = answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|range: &Value| {
            let start = offset_of(text, &range["start"], client.utf8);
            let end = offset_of(text, &range["end"], client.utf8);
            text[start..end].to_owned()
        })
        .collect();
    assert_eq!(client.shutdown().code(), Some(0));
    found
}

#[test]
fn the_command_is_advertised() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands.as_array().unwrap().contains(&json!("lsg.links")),
        "{commands}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn each_kind_of_link_is_listed_in_order() {
    let text = "\
- Eat [[Apple]] with #sweet and #[[Ripe Fruit]] and ((66f1a2b0-0000-4000-8000-000000000002))
  id:: 66f1a2b0-0000-4000-8000-000000000001
  type:: [[Fruit]]
- See [the pear page]([[Fruit/Pear]]) and [that block](((66f1a2b0-0000-4000-8000-000000000002)))
- {{embed [[Fruit]]}}
- {{embed ((66f1a2b0-0000-4000-8000-000000000002))}}
- TODO Pick
  SCHEDULED: <2026-12-20 Sun>
";
    assert_eq!(
        links_in(false, text),
        [
            "[[Apple]]",
            "#sweet",
            "#[[Ripe Fruit]]",
            "((66f1a2b0-0000-4000-8000-000000000002))",
            "[[Fruit]]",
            "[[Fruit/Pear]]",
            "((66f1a2b0-0000-4000-8000-000000000002))",
            "[[Fruit]]",
            "((66f1a2b0-0000-4000-8000-000000000002))",
        ]
    );
}

#[test]
fn a_page_that_a_property_value_names_is_a_link() {
    let text = "tags:: fruit, Ripe Fruit\n\n- body\n";
    assert_eq!(links_in(false, text), ["fruit", "Ripe Fruit"]);
}

#[test]
fn a_nested_link_is_listed_once() {
    let text = "- [[Fruit [[Apple]]]] then [[Pear]]\n";
    assert_eq!(links_in(false, text), ["[[Fruit [[Apple]]]]", "[[Pear]]"]);
}

#[test]
fn unicode_links_keep_their_ranges_in_each_encoding() {
    let text = "- Café [[Crème brûlée]] [[Ünïcode]] 🍎 #añejo\n";
    for utf8 in [false, true] {
        assert_eq!(
            links_in(utf8, text),
            ["[[Crème brûlée]]", "[[Ünïcode]]", "#añejo"],
            "utf8: {utf8}"
        );
    }
}

#[test]
fn code_holds_no_link() {
    let text = "\
- before [[Apple]]
- ```
  [[Not a link]] #nope
  ```
- inline `#nope` and `[[Not either]]`
- after #sweet
";
    assert_eq!(links_in(false, text), ["[[Apple]]", "#sweet"]);
}

#[test]
fn a_page_with_no_link_lists_none() {
    assert!(links_in(false, "- just words\n").is_empty());
}

#[test]
fn a_uri_outside_the_garden_lists_none() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.links", "arguments": ["file:///nowhere/else.md"]}),
    );
    assert_eq!(answer, json!([]));
    assert_eq!(client.shutdown().code(), Some(0));
}
