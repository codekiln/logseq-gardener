//! End-to-end tests of `lsg.resizeImage`: the size after an image link, written as Logseq's
//! drag on the image's edge writes it, and taken away again.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const PAGE: &str = "pages/Cake.md";

fn resize(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    size: Option<(u32, u32)>,
) -> Result<Value, Value> {
    let mut argument = json!({
        "textDocument": {"uri": uri},
        "position": client::position_of(text, needle, 0, client.utf8),
    });
    if let Some((width, height)) = size {
        argument["width"] = json!(width);
        argument["height"] = json!(height);
    }
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.resizeImage", "arguments": [argument]}),
    )
}

/// The params of the last `workspace/applyEdit` request the server sent.
fn last_edit(client: &Client) -> Value {
    client
        .server_requests
        .iter()
        .rev()
        .find(|request| request["method"] == "workspace/applyEdit")
        .expect("the server asked for an edit")["params"]
        .clone()
}

#[test]
fn the_server_advertises_the_command() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands
            .as_array()
            .unwrap()
            .contains(&json!("lsg.resizeImage")),
        "{commands}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_image_gets_a_size_a_new_size_and_loses_it() {
    let garden = Garden::copy();
    garden.write(PAGE, "- A cake ![cake](../assets/cake.png) to bake\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(PAGE);
    let steps = [
        (
            "![cake]",
            Some((400, 300)),
            json!({"width": 400, "height": 300}),
            "- A cake ![cake](../assets/cake.png){:height 300, :width 400} to bake\n",
        ),
        (
            "{:height",
            Some((500, 375)),
            json!({"width": 500, "height": 375}),
            "- A cake ![cake](../assets/cake.png){:height 375, :width 500} to bake\n",
        ),
        (
            "cake.png",
            None,
            Value::Null,
            "- A cake ![cake](../assets/cake.png) to bake\n",
        ),
    ];
    for (needle, size, answer, written) in steps {
        let text = garden.read(PAGE);
        assert_eq!(
            resize(&mut client, &uri, &text, needle, size).unwrap(),
            answer
        );
        let params = last_edit(&client);
        client.apply_edit(&params["edit"]);
        client.files_changed(&[(&uri, 2)]);
        assert_eq!(garden.read(PAGE), written);
    }
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_position_with_no_image_is_refused() {
    let garden = Garden::copy();
    let text = "- [[Cake]] and [paper](../assets/paper.pdf) ![cake](a.png)\n";
    garden.write(PAGE, text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(PAGE);
    for needle in ["Cake]]", "paper]"] {
        let error = resize(&mut client, &uri, text, needle, Some((10, 10))).unwrap_err();
        assert!(
            error["message"].as_str().unwrap().contains("no image link"),
            "{error}"
        );
    }
    let error = resize(&mut client, &uri, text, "![cake]", None).unwrap_err();
    assert!(
        error["message"].as_str().unwrap().contains("no saved size"),
        "{error}"
    );
    assert_eq!(garden.read(PAGE), text);
    assert_eq!(client.shutdown().code(), Some(0));
}
