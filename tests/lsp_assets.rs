//! End-to-end tests of `lsg.assetLink` in `lsg lsp`: the file in `assets/` and the link
//! Logseq 0.10.15 writes for a file pasted into a page.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

/// Run `lsg.assetLink` from the document at `relative` with `file_name`.
fn asset_link(
    client: &mut Client,
    garden: &Garden,
    relative: &str,
    file_name: Value,
) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.assetLink",
            "arguments": [{"textDocument": {"uri": garden.uri(relative)}, "fileName": file_name}],
        }),
    )
}

/// The milliseconds in a name of the shape `<stem>_<ms>_0.<ext>`, after `prefix`.
fn millis(path: &str, prefix: &str, ending: &str) -> String {
    let middle = path
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(ending))
        .unwrap_or_else(|| panic!("{path} is not {prefix}<ms>{ending}"));
    assert!(
        middle.len() >= 13 && middle.chars().all(|c| c.is_ascii_digit()),
        "{path}"
    );
    middle.to_owned()
}

#[test]
fn a_screenshot_pasted_into_a_journal() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let before = garden.files();
    let answer = asset_link(
        &mut client,
        &garden,
        "journals/2026_01_02.md",
        json!("image.png"),
    )
    .unwrap();
    let path = answer["path"].as_str().unwrap();
    let ms = millis(path, "assets/image_", "_0.png");
    assert_eq!(answer["uri"], json!(garden.uri(path)));
    assert_eq!(
        answer["link"],
        json!(format!("![image.png](../assets/image_{ms}_0.png)"))
    );
    assert_eq!(garden.files(), before, "the command writes no file");
    assert!(
        !garden.path("assets").exists(),
        "the command creates no folder"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_name_with_spaces_and_a_file_that_is_not_an_image() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = asset_link(
        &mut client,
        &garden,
        "pages/Recipes.md",
        json!("My  notes%2.txt"),
    )
    .unwrap();
    let path = answer["path"].as_str().unwrap();
    let ms = millis(path, "assets/My_notes_2_", "_0.txt");
    assert_eq!(
        answer["link"],
        json!(format!(
            "[My  notes%2.txt](../assets/My_notes_2_{ms}_0.txt)"
        ))
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_page_in_a_subfolder_of_pages() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let answer = asset_link(
        &mut client,
        &garden,
        "pages/archive/Old.md",
        json!("image.png"),
    )
    .unwrap();
    let ms = millis(answer["path"].as_str().unwrap(), "assets/image_", "_0.png");
    assert_eq!(
        answer["link"],
        json!(format!("![image.png](../../assets/image_{ms}_0.png)"))
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_missing_or_empty_file_name_is_an_error() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    for name in [json!(""), json!("  "), json!(3), Value::Null] {
        assert!(
            asset_link(&mut client, &garden, "pages/Recipes.md", name.clone()).is_err(),
            "{name}"
        );
    }
    let outside = client.request_raw(
        "workspace/executeCommand",
        json!({
            "command": "lsg.assetLink",
            "arguments": [{"textDocument": {"uri": "file:///elsewhere/page.md"}, "fileName": "image.png"}],
        }),
    );
    assert!(outside.is_err());
    assert_eq!(client.shutdown().code(), Some(0));
}
