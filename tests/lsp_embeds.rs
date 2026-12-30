//! End-to-end tests of `lsg/embeds`, the lines a client draws under each embed.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::json;

const RECIPES: &str = "pages/Recipes.md";
const APPLE: &str = "pages/Fruit___Apple.md";

/// The line and character of each embed of a document, and its lines as prefix then text.
fn embeds(client: &mut Client, uri: &str) -> Vec<(u64, u64, Vec<String>)> {
    let answer = client.request("lsg/embeds", json!({"textDocument": {"uri": uri}}));
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|embed| {
            let lines = embed["lines"].as_array().unwrap().iter();
            (
                embed["position"]["line"].as_u64().unwrap(),
                embed["position"]["character"].as_u64().unwrap(),
                lines
                    .map(|line| {
                        assert!(
                            ["text", "title"].contains(&line["kind"].as_str().unwrap()),
                            "{line}"
                        );
                        format!(
                            "{}{}",
                            line["prefix"].as_str().unwrap(),
                            line["text"].as_str().unwrap()
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

fn hint_labels(client: &mut Client, uri: &str) -> Vec<String> {
    let answer = client.request(
        "textDocument/inlayHint",
        json!({
            "textDocument": {"uri": uri},
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": 1000, "character": 0}},
        }),
    );
    let hints = answer.as_array().unwrap().iter();
    hints
        .map(|hint| hint["label"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn each_embed_gets_its_lines_at_the_embed() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    // `\t\t- {{embed ((…0002))}}` on line 6 shows the block; `\t- {{embed [[Fruit/Pear]]}}` on
    // line 10 shows the page's title, its page properties as its first block, and its blocks.
    let pear = [
        "┃ Fruit/Pear",
        "┃ • alias:: Pyrus",
        "┃   tags:: [[Fruit]]",
        "┃ • A pear ripens after picking.",
        "┃ • Compare with ((66f1a2b0-0000-4000-8000-000000000001)).",
    ];
    assert_eq!(
        embeds(&mut client, &garden.uri(RECIPES)),
        [
            (
                6,
                "\t\t- ".len() as u64,
                vec!["┃ • Store apart from [[Fruit/Pear]].".to_owned()]
            ),
            (10, "\t- ".len() as u64, pear.map(str::to_owned).to_vec()),
        ]
    );
    let answer = client.request(
        "lsg/embeds",
        json!({"textDocument": {"uri": garden.uri(RECIPES)}}),
    );
    assert_eq!(answer[0]["id"], "66f1a2b0-0000-4000-8000-000000000002");
    assert_eq!(answer[1]["page"], "Fruit/Pear");
    assert_eq!(answer[1]["lines"][0]["kind"], "title");
    assert!(embeds(&mut client, &garden.uri("pages/No Such Page.md")).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_client_that_draws_embeds_gets_no_hint_after_an_embed() {
    let garden = Garden::copy();
    let options = Options {
        draws_embeds: true,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    assert!(hint_labels(&mut client, &garden.uri(RECIPES)).is_empty());
    // A block reference keeps its hint.
    assert_eq!(
        hint_labels(&mut client, &garden.uri("pages/Fruit___Pear.md")),
        ["An apple is red or green."]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_new_child_of_an_embedded_block_asks_for_the_hints_again() {
    let garden = Garden::copy();
    let options = Options {
        draws_embeds: true,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let recipes = garden.uri(RECIPES);
    let apple = garden.uri(APPLE);
    client.open(&recipes, &garden.read(RECIPES));
    let text = garden.read(APPLE);
    client.open(&apple, &text);
    let child = "id:: 66f1a2b0-0000-4000-8000-000000000002\n\t\t- Not beside bananas either.";
    client.replace(
        &apple,
        2,
        &text,
        "id:: 66f1a2b0-0000-4000-8000-000000000002",
        child,
    );
    assert_eq!(
        client.wait_for_server_request("workspace/inlayHint/refresh"),
        serde_json::Value::Null
    );
    assert_eq!(
        embeds(&mut client, &recipes)[0].2,
        [
            "┃ • Store apart from [[Fruit/Pear]].",
            "┃   • Not beside bananas either."
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
