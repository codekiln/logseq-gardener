//! End-to-end tests of hover and find references on a `{{namespace …}}` macro in `lsg lsp`:
//! both list the pages under the namespace, as Logseq draws them in place of the macro.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const PAGE: &str = "pages/Index.md";
const TEXT: &str = "\
- {{namespace Fruit}}
- {{namespace [[fruit/apple]]}}
- {{namespace Nuts}}
- {{namespace}}
";

fn garden() -> Garden {
    let garden = Garden::copy();
    garden.write("pages/Fruit___Apple___Red Delicious.md", "- A red apple.\n");
    garden.write("pages/Tools___Editor___Neovim.md", "- An editor.\n");
    garden
}

fn hover(client: &mut Client, garden: &Garden, needle: &str) -> Value {
    let params = client.at(&garden.uri(PAGE), TEXT, needle, 3);
    client.request("textDocument/hover", params)
}

/// The garden-relative file of each location, and whether each starts at the file's start.
fn references(client: &mut Client, garden: &Garden, needle: &str) -> Vec<String> {
    let mut params = client.at(&garden.uri(PAGE), TEXT, needle, 3);
    params["context"] = json!({"includeDeclaration": false});
    let answer = client.request("textDocument/references", params);
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|location| {
            assert_eq!(
                location["range"]["start"],
                json!({"line": 0, "character": 0})
            );
            let path = client::uri_to_path(location["uri"].as_str().unwrap());
            path.strip_prefix(&garden.root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect()
}

#[test]
fn hover_on_a_namespace_macro_shows_the_tree_of_pages() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    client.open(&garden.uri(PAGE), TEXT);
    let answer = hover(&mut client, &garden, "{{namespace Fruit}}");
    assert_eq!(answer["contents"]["kind"], "markdown");
    assert_eq!(
        answer["contents"]["value"],
        "Namespace **Fruit**\n\n- Apple\n  - Red Delicious\n- Pear\n- Quince"
    );
    let start = client.at(&garden.uri(PAGE), TEXT, "{{namespace Fruit}}", 0)["position"].clone();
    let end = client.at(&garden.uri(PAGE), TEXT, "{{namespace Fruit}}", 19)["position"].clone();
    assert_eq!(answer["range"], json!({"start": start, "end": end}));

    let link = hover(&mut client, &garden, "{{namespace [[fruit/apple]]}}");
    assert_eq!(
        link["contents"]["value"],
        "Namespace **Fruit/Apple**\n\n- Red Delicious"
    );
    let empty = hover(&mut client, &garden, "{{namespace Nuts}}");
    assert_eq!(
        empty["contents"]["value"],
        "Namespace **Nuts**\n\nNo pages are under this namespace."
    );
    assert_eq!(hover(&mut client, &garden, "{{namespace}}"), Value::Null);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_namespace_parent_without_a_file_is_listed() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let text = "- {{namespace Tools}}\n";
    client.open(&garden.uri(PAGE), text);
    let params = client.at(&garden.uri(PAGE), text, "{{namespace Tools}}", 3);
    let answer = client.request("textDocument/references", {
        let mut params = params.clone();
        params["context"] = json!({"includeDeclaration": false});
        params
    });
    assert_eq!(answer.as_array().map(Vec::len), Some(1));
    let hovered = client.request("textDocument/hover", params);
    assert_eq!(
        hovered["contents"]["value"],
        "Namespace **Tools**\n\n- Editor\n  - Neovim"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn references_on_a_namespace_macro_list_the_files_of_its_pages() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    client.open(&garden.uri(PAGE), TEXT);
    assert_eq!(
        references(&mut client, &garden, "{{namespace Fruit}}"),
        [
            "pages/Fruit___Apple.md",
            "pages/Fruit___Apple___Red Delicious.md",
            "pages/Fruit___Pear.md",
        ]
    );
    assert!(references(&mut client, &garden, "{{namespace Nuts}}").is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_page_only_links_name_is_listed_with_its_parents() {
    let garden = garden();
    garden.write(
        "pages/Orchard.md",
        "- Planted #[[fruit/stone/Plum]] and [[Nuts/Walnut/]].\n- tags:: [[Fruit/Fig]]\n- [[Fruit/Perry]]\n",
    );
    garden.write(
        "pages/Fruit___Pear.md",
        "alias:: Pyrus, Fruit/Perry\n\n- A pear.\n",
    );
    let mut client = Client::start(&garden, Options::default());
    client.open(&garden.uri(PAGE), TEXT);
    assert_eq!(
        hover(&mut client, &garden, "{{namespace Fruit}}")["contents"]["value"],
        "Namespace **Fruit**\n\n- Apple\n  - Red Delicious\n- Fig\n- Pear\n- Perry\n- Quince\n- stone\n  - Plum"
    );
    assert_eq!(
        hover(&mut client, &garden, "{{namespace Nuts}}")["contents"]["value"],
        "Namespace **Nuts**\n\n- Walnut"
    );
    // Pages without a file have no place to open.
    assert_eq!(
        references(&mut client, &garden, "{{namespace Fruit}}"),
        [
            "pages/Fruit___Apple.md",
            "pages/Fruit___Apple___Red Delicious.md",
            "pages/Fruit___Pear.md",
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
