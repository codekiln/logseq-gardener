//! End-to-end tests of `lsg lsp` in a garden whose `logseq/config.edn` names other folders
//! for its pages and journals with `:pages-directory` and `:journals-directory`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options, position_of};
use serde_json::{Value, json};

const RECIPES: &str = "notes/Recipes.md";

/// A copy of the fixture garden with `pages/` moved to `notes/` and `journals/` to `daily/`,
/// and a config that names them.
fn garden_with_other_folders() -> Garden {
    let garden = Garden::copy();
    std::fs::rename(garden.path("pages"), garden.path("notes")).unwrap();
    std::fs::rename(garden.path("journals"), garden.path("daily")).unwrap();
    let config = garden
        .read("logseq/config.edn")
        .replacen(
            '{',
            "{:pages-directory \"notes\" :journals-directory \"daily/\"\n ",
            1,
        )
        .replace("/pages/archive", "/notes/archive");
    garden.write("logseq/config.edn", &config);
    garden
}

fn status(client: &mut Client) -> Value {
    client.request("lsg/status", Value::Null)
}

/// The patterns of the newest `client/registerCapability` request the server sent.
fn watched_patterns(client: &Client) -> Vec<String> {
    let registration = client
        .server_requests
        .iter()
        .rev()
        .find(|request| request["method"] == "client/registerCapability")
        .expect("a registration");
    registration["params"]["registrations"][0]["registerOptions"]["watchers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|watcher| {
            watcher["globPattern"]["pattern"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[test]
fn the_server_reads_and_watches_the_folders_the_config_names() {
    let garden = garden_with_other_folders();
    let mut client = Client::start(&garden, Options::default());
    let status = status(&mut client);
    assert_eq!(status["pages"], 5);
    assert_eq!(status["journals"], 2);
    client.wait_for_server_request("client/registerCapability");
    assert_eq!(
        watched_patterns(&client),
        [
            "notes/**/*.md",
            "daily/**/*.md",
            "logseq/config.edn",
            "assets/**"
        ]
    );

    // A link to a journal leads to its file in `daily/`.
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let found = client.request(
        "lsg/occurrence",
        client.at(&uri, &text, "[[2026-01-03]]", 3),
    );
    assert_eq!(found["resolved"]["uri"], garden.uri("daily/2026_01_03.md"));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn new_journals_and_pages_go_in_the_folders_the_config_names() {
    let garden = garden_with_other_folders();
    let mut client = Client::start(&garden, Options::default());
    let journal = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.openJournal", "arguments": ["2026-01-04"]}),
    );
    assert_eq!(journal["uri"], garden.uri("daily/2026_01_04.md"));
    assert_eq!(journal["exists"], false);

    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let text = client.replace(
        &uri,
        2,
        &text,
        "Apple cake",
        "Apple cake on [[2026-01-04]] with [[Quince]]",
    );
    let at = position_of(&text, "[[2026-01-04]]", 5, client.utf8);
    let actions = client.request(
        "textDocument/codeAction",
        json!({"textDocument": {"uri": uri}, "range": {"start": at, "end": at}, "context": {"diagnostics": []}}),
    );
    assert_eq!(actions[0]["title"], "Create the journal Jan 4th, 2026");
    assert_eq!(
        actions[0]["edit"]["documentChanges"][0]["uri"],
        garden.uri("daily/2026_01_04.md")
    );
    let definition = client.request(
        "textDocument/definition",
        json!({"textDocument": {"uri": uri}, "position": position_of(&text, "[[Quince]]", 3, client.utf8)}),
    );
    let definition = if definition.is_array() {
        definition[0].clone()
    } else {
        definition
    };
    assert_eq!(definition["uri"], garden.uri("notes/Quince.md"));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_config_change_moves_the_folders_the_server_reads_and_watches() {
    for client_watches in [true, false] {
        let garden = garden_with_other_folders();
        let options = Options {
            client_watches,
            ..Options::default()
        };
        let mut client = Client::start(&garden, options);
        assert_eq!(status(&mut client)["journals"], 2);

        // The journals are copied to `journals/`, and the config names that folder. Copying,
        // rather than moving the watched folder, keeps the test to what every watcher reports:
        // inotify reports a moved watched folder as one event on the folder itself.
        for name in ["2026_01_02.md", "2026_01_03.md"] {
            let text = garden.read(&format!("daily/{name}"));
            garden.write(&format!("journals/{name}"), &text);
        }
        // macOS's poll watcher compares modification times in whole seconds.
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let config = garden
            .read("logseq/config.edn")
            .replace(":journals-directory \"daily/\"", "");
        garden.write("logseq/config.edn", &config);
        if client_watches {
            client.files_changed(&[(&garden.uri("logseq/config.edn"), 2)]);
        }
        let uri = garden.uri(RECIPES);
        let text = garden.read(RECIPES);
        let journal = garden.uri("journals/2026_01_03.md");
        client.wait_until("the journals are read from journals/", |client| {
            let at = client.at(&uri, &text, "[[2026-01-03]]", 3);
            let found = client.request("lsg/occurrence", at);
            (found["resolved"]["uri"] == journal.as_str()).then_some(())
        });
        if client_watches {
            client.wait_for_server_request("client/unregisterCapability");
            assert_eq!(watched_patterns(&client)[1], "journals/**/*.md");
        } else {
            garden.write("journals/2026_01_04.md", "- A new day.\n");
            client.wait_until("the new journal is indexed", |client| {
                (status(client)["journals"] == 3).then_some(())
            });
        }
        assert_eq!(client.shutdown().code(), Some(0));
    }
}
