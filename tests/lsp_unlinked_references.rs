//! End-to-end tests of `lsg.unlinkedReferences`, which lists the blocks of other pages that
//! name a page without linking it, as Logseq's unlinked references do.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const KITCHEN: &str = "pages/Kitchen.md";

/// Run `lsg.unlinkedReferences` with `arguments` and return its answer.
fn unlinked(client: &mut Client, arguments: Value) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.unlinkedReferences", "arguments": arguments}),
    )
}

#[test]
fn the_answer_lists_each_mention_of_the_title_or_an_alias_without_a_link() {
    let garden = Garden::copy();
    garden.write(
        KITCHEN,
        "- A pear tart needs fruit/pear and [[Recipes]].\n- Malus and FRUIT/APPLE\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let answer = unlinked(&mut client, json!([garden.uri("pages/Fruit___Pear.md")])).unwrap();
    assert_eq!(
        answer,
        json!([{
            "uri": garden.uri(KITCHEN),
            "range": {
                "start": {"line": 0, "character": 20},
                "end": {"line": 0, "character": 30},
            },
        }])
    );
    // `Malus` is an alias of Fruit/Apple; the first mention of each block counts once.
    let answer = unlinked(&mut client, json!([garden.uri("pages/Fruit___Apple.md")])).unwrap();
    assert_eq!(
        answer,
        json!([{
            "uri": garden.uri(KITCHEN),
            "range": {
                "start": {"line": 1, "character": 2},
                "end": {"line": 1, "character": 7},
            },
        }])
    );
    // `[[Recipes]]` and `#recipes` are links, so Recipes has no unlinked references.
    let answer = unlinked(&mut client, json!([garden.uri("pages/Recipes.md")])).unwrap();
    assert_eq!(answer, json!([]));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_edited_buffer_counts_before_it_is_saved() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    client.open(&garden.uri(KITCHEN), "- Bake with fruit/pear\n");
    let answer = unlinked(&mut client, json!([garden.uri("pages/Fruit___Pear.md")])).unwrap();
    assert_eq!(answer[0]["uri"], json!(garden.uri(KITCHEN)));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_missing_argument_is_an_error() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let error = unlinked(&mut client, json!([])).unwrap_err();
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("lsg.unlinkedReferences takes the URI of a page")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
