//! End-to-end tests of `lsg.home`, which answers with the page and sidebar pages that
//! `:default-home` in `logseq/config.edn` names: the page Logseq's `g h` opens, and the pages
//! Logseq opens in its right sidebar when the graph loads.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn home(config: &str) -> (Garden, Value) {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", config);
    garden.write(
        "pages/Start Here.md",
        "alias:: Welcome\n\n- Read me first.\n",
    );
    garden.write("pages/tmux.md", "- Links [[Someday]] and #reading.\n");
    let mut client = Client::start(&garden, Options::default());
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.home", "arguments": []}),
    );
    assert_eq!(client.shutdown().code(), Some(0));
    (garden, answer)
}

#[test]
fn the_home_page_and_sidebar_come_from_default_home() {
    // The page is named by an alias in another letter case, and the sidebar names a page
    // with a file, a page that only a link names, Contents, which has no file, and a name
    // that no page answers to.
    let (garden, answer) = home(
        r#"{:default-home {:page "welcome" :sidebar ["tmux" "someday" "Contents" "Nowhere"]}}"#,
    );
    assert_eq!(
        answer,
        json!({
            "page": {"name": "Start Here", "uri": garden.uri("pages/Start Here.md"), "exists": true},
            "sidebar": [
                {"name": "tmux", "uri": garden.uri("pages/tmux.md"), "exists": true},
                {"name": "someday", "uri": garden.uri("pages/someday.md"), "exists": false},
                {"name": "Contents", "uri": garden.uri("pages/Contents.md"), "exists": false},
            ],
            "journals": true,
        })
    );
}

#[test]
fn a_tag_only_page_is_a_home_page() {
    let (garden, answer) = home(r#"{:default-home {:page "Reading"}}"#);
    assert_eq!(answer["page"]["uri"], garden.uri("pages/Reading.md"));
    assert_eq!(answer["page"]["exists"], false);
}

#[test]
fn an_unknown_or_missing_home_page_falls_back_to_the_journals() {
    for config in [
        r#"{:default-home {:page "Nowhere"}}"#,
        r#"{:default-home {:page ""}}"#,
        "{}",
    ] {
        let (_, answer) = home(config);
        assert_eq!(
            answer,
            json!({"page": null, "sidebar": [], "journals": true}),
            "{config}"
        );
    }
}

#[test]
fn the_answer_says_when_the_journals_are_off() {
    let (_, answer) = home("{:feature/enable-journals? false}");
    assert_eq!(answer["journals"], false);
}
