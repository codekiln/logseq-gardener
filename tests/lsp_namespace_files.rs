//! End-to-end tests of `lsg.namespaceFiles`, which answers with the files an editor searches
//! for one namespace: the namespace page's own file, then the file of each page under it.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn garden() -> Garden {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    garden.write("pages/Fruit.md", "alias:: Obst\n\n- Fruit is crisp.\n");
    garden.write("pages/Fruit___Apple.md", "- An apple is crisp.\n");
    garden.write("pages/Fruit___Apple___Fuji.md", "- A Fuji is crisp.\n");
    garden.write(
        "pages/Fruit___Citrus___Lemon.md",
        "- A lemon is sour. See [[Fruit/Citrus/Lime]].\n",
    );
    garden.write(
        "pages/lemon-notes.md",
        "title:: Fruit/Citrus/Lemon Notes\n\n- More on lemons.\n",
    );
    garden.write("pages/Vegetables.md", "- A carrot is crisp.\n");
    garden.write("journals/2026_12_22.md", "- Ate a crisp [[Fruit/Apple]].\n");
    garden
}

/// The answer's name and its files relative to the garden root, or `None` for null.
fn files(client: &mut Client, garden: &Garden, argument: Value) -> Option<(String, Vec<String>)> {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.namespaceFiles", "arguments": [argument]}),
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
fn a_page_answers_with_its_own_file_and_every_file_under_it() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let document = json!({"textDocument": {"uri": garden.uri("pages/Fruit.md")}});
    let (name, found) = files(&mut client, &garden, document).unwrap();
    assert_eq!(name, "Fruit");
    assert_eq!(
        found,
        strings(&[
            "pages/Fruit.md",
            "pages/Fruit___Apple.md",
            "pages/Fruit___Apple___Fuji.md",
            "pages/Fruit___Citrus___Lemon.md",
            "pages/lemon-notes.md",
        ])
    );
}

#[test]
fn a_namespace_parent_with_no_file_answers_with_the_files_under_it() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let (_, found) = files(&mut client, &garden, json!({"name": "fruit/citrus"})).unwrap();
    assert_eq!(
        found,
        strings(&["pages/Fruit___Citrus___Lemon.md", "pages/lemon-notes.md"])
    );
}

#[test]
fn an_alias_answers_for_its_page() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let (name, found) = files(&mut client, &garden, json!({"name": "Obst"})).unwrap();
    assert_eq!(name, "Fruit");
    assert_eq!(found.first().map(String::as_str), Some("pages/Fruit.md"));
    assert_eq!(found.len(), 5);
}

#[test]
fn up_answers_for_the_namespace_above() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let fuji = garden.uri("pages/Fruit___Apple___Fuji.md");
    let (name, found) = files(
        &mut client,
        &garden,
        json!({"textDocument": {"uri": fuji}, "up": 1}),
    )
    .unwrap();
    assert_eq!(name, "Fruit/Apple");
    assert_eq!(
        found,
        strings(&["pages/Fruit___Apple.md", "pages/Fruit___Apple___Fuji.md"])
    );
    let (name, _) = files(
        &mut client,
        &garden,
        json!({"textDocument": {"uri": fuji}, "up": 9}),
    )
    .unwrap();
    assert_eq!(name, "Fruit");
}

#[test]
fn a_journal_gets_null() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let journal = json!({"textDocument": {"uri": garden.uri("journals/2026_12_22.md")}});
    assert_eq!(files(&mut client, &garden, journal), None);
    assert_eq!(
        files(&mut client, &garden, json!({"name": "Dec 22nd, 2026"})),
        None
    );
}

#[test]
fn a_page_whose_alias_is_namespaced_is_found_under_the_alias() {
    let garden = garden();
    garden.write(
        "pages/Granny.md",
        "alias:: Fruit/Apple/Granny Smith\n\n- Tart.\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let (_, found) = files(&mut client, &garden, json!({"name": "Fruit/Apple"})).unwrap();
    assert!(found.contains(&"pages/Granny.md".to_owned()), "{found:?}");
}
