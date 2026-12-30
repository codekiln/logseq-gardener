//! End-to-end tests of `lsg.favorites`, which lists the pages in `:favorites` in
//! `logseq/config.edn` as Logseq's left sidebar does, and `lsg.toggleFavorite`, which adds
//! the page to that setting or removes it, as Logseq's `mod+shift+f` does.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn favorites(client: &mut Client, uri: Option<&str>) -> Value {
    let arguments = match uri {
        Some(uri) => json!([{"textDocument": {"uri": uri}}]),
        None => json!([]),
    };
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.favorites", "arguments": arguments}),
    )
}

/// Each favorite's name, with ` (no file)` for a page without a file.
fn names(answer: &Value) -> Vec<String> {
    answer["pages"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|page| {
            let name = page["name"].as_str().unwrap();
            if page["exists"] == true {
                name.to_owned()
            } else {
                format!("{name} (no file)")
            }
        })
        .collect()
}

/// Toggle the page at `uri`, apply the edit the server sends to the files, and return the
/// answer.
fn toggle(client: &mut Client, uri: &str) -> Value {
    client.server_requests.clear();
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.toggleFavorite", "arguments": [{"textDocument": {"uri": uri}}]}),
    );
    let params = client.wait_for_server_request("workspace/applyEdit");
    client.apply_edit(&params["edit"]);
    answer
}

#[test]
fn favorites_list_each_kind_of_page_logseq_keeps_and_leave_out_unknown_names() {
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        concat!(
            "{:file/name-format :triple-lowbar\n",
            " :favorites [\"fruit/apple\" \"Linked\" \"Tagged\" \"Valued\" \"Malus\" \"Fruit\"\n",
            "             \"Dec 1st, 2026\" \"Dec 2nd, 2026\" \"Contents\" \"color\"\n",
            "             \"Nowhere\" \"FRUIT/APPLE\" :kw]}\n",
        ),
    );
    garden.write(
        "pages/Fruit___Apple.md",
        "alias:: Malus\ncolor:: [[Valued]]\n\n- [[Linked]] #Tagged\n",
    );
    garden.write("journals/2026_12_01.md", "- see [[Dec 2nd, 2026]]\n");
    let mut client = Client::start(&garden, Options::default());

    let answer = favorites(&mut client, None);
    assert_eq!(
        names(&answer),
        [
            "Fruit/Apple",
            "Linked (no file)",
            "Tagged (no file)",
            "Valued (no file)",
            "Malus",
            "Fruit (no file)",
            "Dec 1st, 2026",
            "Dec 2nd, 2026 (no file)",
            "Contents (no file)",
            "color (no file)",
        ]
    );
    assert!(
        answer["pages"][4]["uri"]
            .as_str()
            .unwrap()
            .ends_with("pages/Fruit___Apple.md")
    );
    assert_eq!(answer["page"], Value::Null);
}

#[test]
fn toggling_a_page_adds_it_first_and_then_takes_it_out() {
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        ";; my settings\n{:file/name-format :triple-lowbar\n :favorites [\"Pie\"] ; kept\n}\n",
    );
    garden.write("pages/Pie.md", "- crust\n");
    garden.write("pages/Fruit___Apple.md", "- red\n");
    let mut client = Client::start(&garden, Options::default());
    let apple = garden.uri("pages/Fruit___Apple.md");

    let answer = favorites(&mut client, Some(&apple));
    assert_eq!(
        answer["page"],
        json!({"name": "Fruit/Apple", "favorite": false})
    );

    let answer = toggle(&mut client, &apple);
    assert_eq!(answer, json!({"name": "Fruit/Apple", "favorite": true}));
    assert_eq!(
        garden.read("logseq/config.edn"),
        ";; my settings\n{:file/name-format :triple-lowbar\n :favorites [\"Fruit/Apple\" \"Pie\"] ; kept\n}\n"
    );
    let answer = favorites(&mut client, Some(&apple));
    assert_eq!(names(&answer), ["Fruit/Apple", "Pie"]);
    assert_eq!(answer["page"]["favorite"], true);

    let answer = toggle(&mut client, &apple);
    assert_eq!(answer["favorite"], false);
    assert_eq!(
        garden.read("logseq/config.edn"),
        ";; my settings\n{:file/name-format :triple-lowbar\n :favorites [\"Pie\"] ; kept\n}\n"
    );

    let outside = client::path_to_uri(&std::env::temp_dir().join("elsewhere.md"));
    let refused = client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.toggleFavorite", "arguments": [{"textDocument": {"uri": outside}}]}),
    );
    assert!(refused.is_err());
}
