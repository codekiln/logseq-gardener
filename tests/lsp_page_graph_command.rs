//! End-to-end tests of `lsg.pageGraph`, which answers with the pages linked to and from a
//! page, as Logseq's Page graph draws them.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn page_graph(client: &mut Client, uri: &str, journals: bool) -> Value {
    client.request(
        "workspace/executeCommand",
        json!({
            "command": "lsg.pageGraph",
            "arguments": [{"textDocument": {"uri": uri}, "journals": journals}],
        }),
    )
}

/// Each page's name and which of `to`, `from`, `tag` and `journal` are set.
fn rows(answer: &Value) -> Vec<(String, String)> {
    answer["pages"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|page| {
            let flags: Vec<&str> = ["exists", "to", "from", "tag", "journal"]
                .into_iter()
                .filter(|flag| page[*flag].as_bool().unwrap())
                .collect();
            (page["name"].as_str().unwrap().to_owned(), flags.join(" "))
        })
        .collect()
}

#[test]
fn a_page_graph_lists_linked_pages_and_writes_nothing() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    garden.write(
        "pages/Apple.md",
        "tags:: Plant\n\n- [[Fruit]] from the [[Orchard]]\n",
    );
    garden.write("pages/Fruit.md", "- food\n");
    garden.write("pages/Pie.md", "- made of [[apple]]\n");
    garden.write("journals/2026_12_01.md", "- ate an [[Apple]]\n");
    let before = garden.files();
    let mut client = Client::start(&garden, Options::default());

    let apple = garden.uri("pages/Apple.md");
    let answer = page_graph(&mut client, &apple, false);
    assert_eq!(answer["name"], "Apple");
    assert_eq!(
        rows(&answer),
        [
            ("Fruit".to_owned(), "exists to".to_owned()),
            ("Orchard".to_owned(), "to".to_owned()),
            ("Pie".to_owned(), "exists from".to_owned()),
            ("Plant".to_owned(), "to tag".to_owned()),
        ]
    );
    let orchard = &answer["pages"][1]["uri"];
    assert!(orchard.as_str().unwrap().ends_with("pages/Orchard.md"));

    let answer = page_graph(&mut client, &apple, true);
    assert!(
        rows(&answer).contains(&("Dec 1st, 2026".to_owned(), "exists from journal".to_owned()))
    );

    let outside = client::path_to_uri(&std::env::temp_dir().join("elsewhere.md"));
    assert_eq!(page_graph(&mut client, &outside, false), Value::Null);
    assert_eq!(garden.files(), before);
}
