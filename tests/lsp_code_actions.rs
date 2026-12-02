//! End-to-end tests of the code action in `lsg lsp` that creates the file of a page.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options, position_of};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";
const QUINCE: &str = "pages/Fruit___Quince.md";

/// The actions for a range of a document.
fn actions(client: &mut Client, uri: &str, range: Value, only: Option<&[&str]>) -> Vec<Value> {
    let mut context = json!({"diagnostics": []});
    if let Some(only) = only {
        context["only"] = json!(only);
    }
    let answer = client.request(
        "textDocument/codeAction",
        json!({"textDocument": {"uri": uri}, "range": range, "context": context}),
    );
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .clone()
}

/// The actions with the cursor `inside` characters into the first `needle` of `text`.
fn actions_at(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    inside: usize,
) -> Vec<Value> {
    let at = position_of(text, needle, inside, client.utf8);
    actions(client, uri, json!({"start": at, "end": at}), None)
}

fn whole() -> Value {
    json!({"start": {"line": 0, "character": 0}, "end": {"line": 1000, "character": 0}})
}

fn titles(actions: &[Value]) -> Vec<&str> {
    actions
        .iter()
        .map(|action| action["title"].as_str().unwrap())
        .collect()
}

#[test]
fn the_server_advertises_code_actions() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    assert_eq!(
        client.initialize_result["capabilities"]["codeActionProvider"],
        json!({"codeActionKinds": ["refactor"]})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_link_to_a_page_without_a_file_offers_to_create_it() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let found = actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4);
    assert_eq!(titles(&found), ["Create the page Fruit/Quince"]);
    let action = &found[0];
    assert_eq!(action["kind"], "refactor");
    assert_eq!(
        action["edit"]["documentChanges"],
        json!([
            {
                "kind": "create",
                "uri": garden.uri(QUINCE),
                "options": {"overwrite": false, "ignoreIfExists": true},
            },
            {
                "textDocument": {"uri": garden.uri(QUINCE), "version": null},
                "edits": [{
                    "range": {
                        "start": {"line": 0, "character": 0},
                        "end": {"line": 0, "character": 0},
                    },
                    "newText": "-",
                }],
            },
        ])
    );

    // A link to a page with a file, ordinary text and a link inside code offer nothing.
    assert!(actions_at(&mut client, &uri, &text, "[[Malus]]", 3).is_empty());
    assert!(actions_at(&mut client, &uri, &text, "Apple cake", 2).is_empty());
    assert!(actions_at(&mut client, &uri, &text, "[[Inside Code]]", 4).is_empty());

    // With the file created, the page has a file and the action is gone.
    client.apply_edit(&action["edit"]);
    assert_eq!(garden.read(QUINCE), "-");
    client.files_changed(&[(&garden.uri(QUINCE), 1)]);
    assert!(actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_offers_each_page_without_a_file_once() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    // `type:: [[Category]]`, `#sweet` and `[[Fruit/Quince]]` name pages without a file.
    let found = actions(&mut client, &uri, whole(), None);
    assert_eq!(
        titles(&found),
        [
            "Create the page Category",
            "Create the page sweet",
            "Create the page Fruit/Quince",
        ]
    );
    // A selection that ends where a link starts takes that link.
    let text = garden.read(RECIPES);
    let range = json!({
        "start": position_of(&text, "- Ideas", 0, true),
        "end": position_of(&text, "[[Fruit/Quince]]", 0, true),
    });
    let found = actions(&mut client, &uri, range, None);
    assert_eq!(titles(&found), ["Create the page Fruit/Quince"]);
    assert!(
        actions(
            &mut client,
            &garden.uri("pages/No Such Page.md"),
            whole(),
            None
        )
        .is_empty()
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_date_in_an_unsaved_edit_offers_its_journal() {
    let garden = Garden::copy();
    let options = Options {
        utf8: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let text = client.replace(
        &uri,
        2,
        &text,
        "- Ideas",
        "- 🍎 on [[2026-01-04]] and #[[New Tag]]\n- Ideas",
    );
    let found = actions_at(&mut client, &uri, &text, "[[2026-01-04]]", 5);
    assert_eq!(titles(&found), ["Create the journal Jan 4th, 2026"]);
    assert_eq!(
        found[0]["edit"]["documentChanges"][0]["uri"],
        garden.uri("journals/2026_01_04.md")
    );
    let found = actions_at(&mut client, &uri, &text, "#[[New Tag]]", 1);
    assert_eq!(titles(&found), ["Create the page New Tag"]);
    assert_eq!(
        found[0]["edit"]["documentChanges"][0]["uri"],
        garden.uri("pages/New Tag.md")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_only_list_filters_by_kind() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    assert_eq!(
        actions(&mut client, &uri, whole(), Some(&["refactor"])).len(),
        3
    );
    assert!(actions(&mut client, &uri, whole(), Some(&["quickfix"])).is_empty());
    assert!(actions(&mut client, &uri, whole(), Some(&["refactor.extract"])).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_editor_that_creates_no_files_gets_no_action() {
    let garden = Garden::copy();
    let options = Options {
        creates_files: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    assert!(actions(&mut client, &garden.uri(RECIPES), whole(), None).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_file_the_server_has_not_read_keeps_its_text() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    // An empty file is no page's file, so the action stays and the edit fills the file.
    garden.write(QUINCE, "");
    let found = actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4);
    assert_eq!(titles(&found), ["Create the page Fruit/Quince"]);
    client.apply_edit(&found[0]["edit"]);
    assert_eq!(garden.read(QUINCE), "-");
    // Another program writes the file, and the editor has not reported the change.
    garden.write(QUINCE, "- Quince keeps its text.\n");
    assert!(actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}
