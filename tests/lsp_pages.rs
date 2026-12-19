//! End-to-end tests of opening a page by its name in `lsg lsp`: `lsg.openPage` shows a
//! page, the page of an alias or the file Logseq would create, and `lsg.pageNames` answers
//! with the names that complete a typed name.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

/// Run `lsg.openPage` with `arguments` and return its result.
fn open_page(client: &mut Client, arguments: Value) -> Value {
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.openPage", "arguments": arguments}),
    )
}

/// Run `lsg.pageNames` with `argument` and return its result.
fn page_names(client: &mut Client, argument: Value) -> Value {
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.pageNames", "arguments": [argument]}),
    )
}

/// The `window/showDocument` requests the server has sent.
fn shown(client: &mut Client) -> Vec<Value> {
    // A later request's answer arrives after any request the command would have sent.
    client.request("lsg/status", Value::Null);
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "window/showDocument")
        .map(|request| request["params"].clone())
        .collect()
}

fn names(answer: &Value) -> Vec<String> {
    answer["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_commands_are_advertised() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    for command in ["lsg.openPage", "lsg.pageNames"] {
        assert!(
            commands.as_array().unwrap().contains(&json!(command)),
            "{commands}"
        );
    }
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_page_with_a_file_opens_in_any_letter_case() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let page = open_page(&mut client, json!(["fruit/pear"]));
    assert_eq!(
        page,
        json!({
            "uri": garden.uri("pages/Fruit___Pear.md"),
            "title": "Fruit/Pear",
            "exists": true,
        })
    );
    let params = client.wait_for_server_request("window/showDocument");
    assert_eq!(
        params,
        json!({"uri": garden.uri("pages/Fruit___Pear.md"), "takeFocus": true})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_alias_opens_its_page() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let page = open_page(&mut client, json!(["Malus"]));
    assert_eq!(page["uri"], garden.uri("pages/Fruit___Apple.md"));
    assert_eq!(page["title"], "Fruit/Apple");
    assert_eq!(page["exists"], true);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_new_page_opens_the_file_logseq_would_create_without_writing_it() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let page = open_page(&mut client, json!(["  Fruit/Plum "]));
    assert_eq!(
        page,
        json!({
            "uri": garden.uri("pages/Fruit___Plum.md"),
            "title": "Fruit/Plum",
            "exists": false,
        })
    );
    let params = client.wait_for_server_request("window/showDocument");
    assert_eq!(params["uri"], garden.uri("pages/Fruit___Plum.md"));
    assert!(!garden.path("pages/Fruit___Plum.md").exists());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_namespace_child_of_a_page_without_a_file_gets_its_own_file() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    assert!(!garden.path("pages/Fruit___Quince.md").exists());
    let page = open_page(&mut client, json!(["Fruit/Quince/Seed"]));
    assert_eq!(page["uri"], garden.uri("pages/Fruit___Quince___Seed.md"));
    assert_eq!(page["exists"], false);
    assert!(!garden.path("pages/Fruit___Quince___Seed.md").exists());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_date_opens_its_journal() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let page = open_page(&mut client, json!(["Jan 2nd, 2026"]));
    assert_eq!(page["uri"], garden.uri("journals/2026_01_02.md"));
    assert_eq!(page["exists"], true);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_client_that_shows_no_documents_gets_the_file_in_the_answer() {
    let garden = Garden::copy();
    let options = Options {
        show_document: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let page = open_page(&mut client, json!(["Fruit/Plum"]));
    assert_eq!(page["uri"], garden.uri("pages/Fruit___Plum.md"));
    assert!(shown(&mut client).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_command_refuses_an_empty_name() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    for arguments in [json!(["  "]), json!([]), json!([{"name": "Fruit"}])] {
        let refused = client.request_raw(
            "workspace/executeCommand",
            json!({"command": "lsg.openPage", "arguments": arguments}),
        );
        let error = refused.expect_err("the argument names no page");
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("lsg.openPage takes a page name"),
            "{error}"
        );
    }
    assert!(shown(&mut client).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn names_complete_as_after_a_link() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let beneath = names(&page_names(&mut client, json!({"typed": "Fruit/"})));
    assert_eq!(
        beneath[..3],
        ["Fruit", "Fruit/Pear", "Fruit/Apple"],
        "{beneath:?}"
    );
    let aliases = names(&page_names(&mut client, json!({"typed": "mal"})));
    assert!(aliases.contains(&"Malus".to_owned()), "{aliases:?}");
    let parents = names(&page_names(&mut client, json!({"typed": "Fru"})));
    assert!(parents.contains(&"Fruit".to_owned()), "{parents:?}");
    // The answer leaves out the namespace when no document is named.
    assert!(
        page_names(&mut client, json!({"typed": ""}))
            .get("namespace")
            .is_none()
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_namespace_of_the_current_page() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let apple = json!({"typed": "", "textDocument": {"uri": garden.uri("pages/Fruit___Apple.md")}});
    let answer = page_names(&mut client, apple);
    assert_eq!(answer["namespace"], "Fruit/");
    // Logseq's `[[` menu offers no page names before a character is typed.
    assert_eq!(answer["names"], json!([]));
    let recipes = json!({"typed": "", "textDocument": {"uri": garden.uri("pages/Recipes.md")}});
    assert_eq!(page_names(&mut client, recipes)["namespace"], "");
    assert_eq!(client.shutdown().code(), Some(0));
}

/// A copy of the fixture garden whose `logseq/config.edn` sets `:lsg/url-safe-page-names true`.
fn url_safe_garden() -> Garden {
    let garden = Garden::copy();
    let config = garden.read("logseq/config.edn");
    let at = config.find('{').expect("config.edn opens a map") + 1;
    garden.write(
        "logseq/config.edn",
        &format!(
            "{}:lsg/url-safe-page-names true\n{}",
            &config[..at],
            &config[at..]
        ),
    );
    garden
}

#[test]
fn a_new_page_with_an_unsafe_name_answers_with_the_suggested_name_and_shows_nothing() {
    let garden = url_safe_garden();
    let mut client = Client::start(&garden, Options::default());
    let page = open_page(&mut client, json!(["Pear tart"]));
    assert_eq!(
        page,
        json!({
            "uri": garden.uri("pages/Pear tart.md"),
            "title": "Pear tart",
            "exists": false,
            "unsafe": true,
            "suggestion": "Pear-tart",
        })
    );
    assert!(shown(&mut client).is_empty());
    assert!(!garden.path("pages/Pear tart.md").exists());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn keep_name_opens_the_typed_name_anyway() {
    let garden = url_safe_garden();
    let mut client = Client::start(&garden, Options::default());
    let page = open_page(&mut client, json!(["Pear tart", {"keepName": true}]));
    assert_eq!(page["exists"], false);
    assert!(page.get("unsafe").is_none(), "{page}");
    let params = client.wait_for_server_request("window/showDocument");
    assert_eq!(params["uri"], garden.uri("pages/Pear tart.md"));
    assert!(!garden.path("pages/Pear tart.md").exists());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_safe_new_name_and_an_existing_page_with_an_unsafe_name_open_as_before() {
    let garden = url_safe_garden();
    let mut client = Client::start(&garden, Options::default());
    let plum = open_page(&mut client, json!(["Fruit/Plum"]));
    assert!(plum.get("unsafe").is_none(), "{plum}");
    let existing = open_page(&mut client, json!(["multi word"]));
    assert_eq!(existing["uri"], garden.uri("pages/multi word.md"));
    assert_eq!(existing["exists"], true);
    assert!(existing.get("unsafe").is_none(), "{existing}");
    assert_eq!(shown(&mut client).len(), 2);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn without_the_setting_an_unsafe_new_name_opens() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let page = open_page(&mut client, json!(["Pear tart"]));
    assert_eq!(page["exists"], false);
    assert!(page.get("unsafe").is_none(), "{page}");
    assert_eq!(shown(&mut client).len(), 1);
    assert_eq!(client.shutdown().code(), Some(0));
}
