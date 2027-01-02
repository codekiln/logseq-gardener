//! End-to-end tests of `lsg.deletePage`, which deletes a page as Logseq's Delete page does:
//! it moves the page's file to `logseq/.recycle/` and takes the page out of `:favorites`,
//! and links to the page stay.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn delete(client: &mut Client, uri: &str) -> Result<Value, Value> {
    client.server_requests.clear();
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.deletePage", "arguments": [{"textDocument": {"uri": uri}}]}),
    )
}

fn page_names(client: &mut Client, typed: &str) -> Vec<String> {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.pageNames", "arguments": [{"typed": typed}]}),
    );
    answer["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn deleting_a_favorite_page_recycles_its_file_and_keeps_the_links() {
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar\n ;; kept\n :favorites [\"fruit/apple\" \"Pie\"]}\n",
    );
    let apple = "- Crisp\n";
    garden.write("pages/Fruit___Apple.md", apple);
    garden.write("pages/Pie.md", "- Pie\n");
    let journal = "- Ate a [[Fruit/Apple]]\n";
    garden.write("journals/2026_12_31.md", journal);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Fruit___Apple.md");
    client.open(&uri, apple);

    let answer = delete(&mut client, &uri).unwrap();
    assert_eq!(
        answer,
        json!({"name": "Fruit/Apple", "recycled": "logseq/.recycle/pages_Fruit___Apple.md", "unfavorited": true}),
    );
    let params = client.wait_for_server_request("workspace/applyEdit");
    client.apply_edit(&params["edit"]);
    assert_eq!(
        garden.read("logseq/config.edn"),
        "{:file/name-format :triple-lowbar\n ;; kept\n :favorites [\"Pie\"]}\n",
    );
    assert!(!garden.path("pages/Fruit___Apple.md").exists());
    assert_eq!(garden.read("logseq/.recycle/pages_Fruit___Apple.md"), apple);
    assert_eq!(garden.read("journals/2026_12_31.md"), journal);

    // Once the editor closes the buffer, the journal's link keeps the page, with no file.
    client.close(&uri);
    assert!(page_names(&mut client, "Fruit/Ap").contains(&"Fruit/Apple".to_owned()));
    client.shutdown();
}

#[test]
fn a_page_with_no_file_moves_nothing_and_contents_is_refused() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    garden.write("pages/contents.md", "- [[Pie]]\n");
    let mut client = Client::start(&garden, Options::default());

    let uri = garden.uri("pages/Pie.md");
    client.open(&uri, "- Pie\n");
    let answer = delete(&mut client, &uri).unwrap();
    assert_eq!(
        answer,
        json!({"name": "Pie", "recycled": null, "unfavorited": false})
    );
    client.request("lsg/status", Value::Null);
    assert!(
        !client
            .server_requests
            .iter()
            .any(|request| request["method"] == "workspace/applyEdit")
    );
    assert!(!garden.path("logseq/.recycle").exists());

    let contents = garden.uri("pages/contents.md");
    client.open(&contents, "- [[Pie]]\n");
    let error = delete(&mut client, &contents).unwrap_err();
    assert!(
        error["message"].as_str().unwrap().contains("Contents"),
        "{error}"
    );
    assert!(garden.path("pages/contents.md").exists());

    let outside = garden.uri("README.md");
    assert!(delete(&mut client, &outside).is_err());
    client.shutdown();
}
