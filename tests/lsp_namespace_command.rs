//! End-to-end tests of `lsg.namespace`, which answers with a page's namespace parent and the
//! pages one level under it, as Logseq's Hierarchy places the page.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn namespace(client: &mut Client, argument: Value) -> Value {
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.namespace", "arguments": [argument]}),
    )
}

/// Each child's name, `exists` and `under`.
fn children(answer: &Value) -> Vec<(String, bool, u64)> {
    answer["children"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|child| {
            (
                child["name"].as_str().unwrap().to_owned(),
                child["exists"].as_bool().unwrap(),
                child["under"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_namespace_with_no_file_lists_its_children_and_writes_nothing() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    garden.write(
        "pages/Notes.md",
        "- [[Fruit/Citrus/Lemon]] and [[Fruit/Citrus/Lime]]\n",
    );
    let before = garden.files();
    let mut client = Client::start(&garden, Options::default());
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands
            .as_array()
            .unwrap()
            .contains(&json!("lsg.namespace"))
    );

    let answer = namespace(&mut client, json!({"name": "fruit/citrus"}));
    assert_eq!(answer["name"], "Fruit/Citrus");
    assert_eq!(answer["exists"], false);
    assert_eq!(answer["parent"]["name"], "Fruit");
    assert_eq!(
        children(&answer),
        [
            ("Fruit/Citrus/Lemon".to_owned(), false, 0),
            ("Fruit/Citrus/Lime".to_owned(), false, 0),
        ]
    );
    assert!(
        answer["children"][0]["uri"]
            .as_str()
            .unwrap()
            .ends_with("pages/Fruit___Citrus___Lemon.md")
    );
    assert_eq!(garden.files(), before);
}

#[test]
fn a_page_from_its_document_names_its_parent() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    garden.write("pages/Fruit.md", "- food\n");
    garden.write("pages/Fruit___Apple.md", "- red\n");
    garden.write("pages/Fruit___Apple___Gala.md", "- sweet\n");
    let mut client = Client::start(&garden, Options::default());

    let apple = garden.uri("pages/Fruit___Apple.md");
    let answer = namespace(&mut client, json!({"textDocument": {"uri": apple}}));
    assert_eq!(answer["name"], "Fruit/Apple");
    assert_eq!(answer["parent"]["name"], "Fruit");
    assert_eq!(answer["parent"]["exists"], true);
    assert_eq!(answer["parent"]["uri"], garden.uri("pages/Fruit.md"));
    assert_eq!(
        children(&answer),
        [("Fruit/Apple/Gala".to_owned(), true, 0)]
    );

    let fruit = namespace(&mut client, json!({"name": "FRUIT"}));
    assert_eq!(fruit["parent"], Value::Null);
    assert_eq!(children(&fruit), [("Fruit/Apple".to_owned(), true, 1)]);
}

#[test]
fn a_journal_and_an_unknown_name_get_null() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("journals/2026_01_02.md", "- [[Fruit/Apple]]\n");
    let mut client = Client::start(&garden, Options::default());

    let journal = garden.uri("journals/2026_01_02.md");
    assert_eq!(
        namespace(&mut client, json!({"textDocument": {"uri": journal}})),
        Value::Null
    );
    assert_eq!(
        namespace(&mut client, json!({"name": "Nobody Wrote This"})),
        Value::Null
    );
}
