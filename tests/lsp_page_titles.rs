//! End-to-end tests of `lsg.pageTitles`, which answers with the title of each page and
//! journal file, so an editor can show a file by the name Logseq shows for it.

#[path = "lsp/client.rs"]
mod client;

use std::collections::BTreeMap;

use client::{Client, Garden, Options};
use serde_json::json;

fn garden() -> Garden {
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar\n :journal/page-title-format \"yyyy-MM-dd EEE\"}\n",
    );
    garden.write("pages/Fruit___Citrus___Lemon.md", "- A lemon is sour.\n");
    garden.write(
        "pages/lemon-notes.md",
        "title:: Fruit/Citrus/Lemon Notes\nalias:: Zitrone\n\n- More on lemons.\n",
    );
    garden.write("pages/apple.md", "- An [[Apple]] a day.\n");
    garden.write(
        "journals/2026_12_22.md",
        "- Ate a [[Fruit/Citrus/Lemon]].\n",
    );
    garden.write("journals/scratch.md", "- Not a date.\n");
    garden
}

/// The answer's titles by file, relative to the garden root.
fn titles(client: &mut Client, garden: &Garden) -> BTreeMap<String, String> {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.pageTitles", "arguments": []}),
    );
    answer["titles"]
        .as_object()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|(uri, title)| {
            let path = client::uri_to_path(uri)
                .strip_prefix(&garden.root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (path, title.as_str().unwrap().to_owned())
        })
        .collect()
}

#[test]
fn each_page_and_journal_file_answers_with_the_title_logseq_shows() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let found = titles(&mut client, &garden);
    let expected: BTreeMap<String, String> = [
        // A namespaced page: the file name's `___` is the name's `/`.
        ("pages/Fruit___Citrus___Lemon.md", "Fruit/Citrus/Lemon"),
        // `title::` names the page, not the file name, and an alias is no file's title.
        ("pages/lemon-notes.md", "Fruit/Citrus/Lemon Notes"),
        // The file's own letter case, not the case a link writes.
        ("pages/apple.md", "apple"),
        // A journal in the garden's `:journal/page-title-format`.
        ("journals/2026_12_22.md", "2026-12-22 Tue"),
    ]
    .into_iter()
    .map(|(path, title)| (path.to_owned(), title.to_owned()))
    .collect();
    assert_eq!(found, expected);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_edit_to_title_changes_the_answer_before_the_save() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/lemon-notes.md");
    client.notify(
        "textDocument/didOpen",
        json!({"textDocument": {
            "uri": uri, "languageId": "markdown", "version": 1,
            "text": "title:: Lemon Diary\n\n- More on lemons.\n"
        }}),
    );
    let found = titles(&mut client, &garden);
    assert_eq!(found["pages/lemon-notes.md"], "Lemon Diary");
    assert_eq!(client.shutdown().code(), Some(0));
}
