//! End-to-end tests of the warning `lsg lsp` gives a page name that is not URL-safe, in a
//! garden that sets `:lsg/url-safe-page-names true`, and of its quick fix, which renames
//! the page to a suggested name.

#[path = "lsp/client.rs"]
mod client;

use std::path::Path;
use std::process::Command;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const TART: &str = "pages/Pear tart.md";
const SAFE_TART: &str = "pages/Pear-tart.md";
const RECIPES: &str = "pages/Recipes.md";
const SHARP: &str = "pages/Music___Note___4___G%23.md";
const QUESTION: &str = "pages/Q___Can I record here%3F.md";
const DRAFT: &str = "pages/Plan %2Adraft%2A.md";
const JOURNAL: &str = "journals/2026_12_05.md";
const COMMA: &str = "pages/Link a Page, Follow It.md";
const PERSON: &str = "pages/Person___Grégory-Pakosz.md";

const ON: &str = "{:file/name-format :triple-lowbar :lsg/url-safe-page-names true}\n";
const OFF: &str = "{:file/name-format :triple-lowbar}\n";

/// Write a garden with pages whose names are and are not URL-safe beneath `root`.
fn write_garden(root: &Path, config: &str) {
    let files = [
        ("logseq/config.edn", config),
        (TART, "- Bake at 180\n"),
        (RECIPES, "- [[Pear tart]] for Sunday\n"),
        (SHARP, "title:: Music/Note/4/G#\n\n- A black key\n"),
        (QUESTION, "- Ask the studio\n"),
        (DRAFT, "- Outline\n"),
        ("pages/Fruit___Pear-Tart.md", "- Safe\n"),
        (COMMA, "- Steps\n"),
        (PERSON, "- A person\n"),
        (JOURNAL, "- Today\n"),
    ];
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

fn garden(config: &str) -> Garden {
    let garden = Garden::empty();
    write_garden(&garden.root, config);
    garden
}

/// Open a document of the garden with its file's text, and return the page name warnings
/// the server publishes for it.
fn open(client: &mut Client, garden: &Garden, path: &str) -> Vec<Value> {
    let uri = garden.uri(path);
    client.open(&uri, &garden.read(path));
    client.request("lsg/status", Value::Null);
    let mut lists = Vec::new();
    client.notifications.retain(|notification| {
        let ours = notification["method"] == "textDocument/publishDiagnostics"
            && notification["params"]["uri"] == uri.as_str();
        if ours {
            lists.push(notification["params"]["diagnostics"].clone());
        }
        !ours
    });
    let last = lists
        .pop()
        .unwrap_or_else(|| panic!("no diagnostics for {path}"));
    last.as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["code"] == "url-unsafe-page-name")
        .cloned()
        .collect()
}

/// The code actions with the cursor on a document's first line, before any `title::` value.
fn actions(client: &mut Client, garden: &Garden, path: &str) -> Vec<Value> {
    let at = json!({"line": 0, "character": 2});
    let answer = client.request(
        "textDocument/codeAction",
        json!({
            "textDocument": {"uri": garden.uri(path)},
            "range": {"start": at, "end": at},
            "context": {"diagnostics": []},
        }),
    );
    answer.as_array().unwrap().clone()
}

fn titles(actions: &[Value]) -> Vec<&str> {
    actions
        .iter()
        .map(|action| action["title"].as_str().unwrap())
        .collect()
}

#[test]
fn a_garden_without_the_key_shows_nothing() {
    for config in [
        OFF,
        "{:file/name-format :triple-lowbar :lsg/url-safe-page-names false}\n",
    ] {
        let garden = garden(config);
        let mut client = Client::start(&garden, Options::default());
        assert_eq!(open(&mut client, &garden, TART), Vec::<Value>::new());
        assert_eq!(
            titles(&actions(&mut client, &garden, TART)),
            Vec::<&str>::new()
        );
        assert_eq!(client.shutdown().code(), Some(0));
    }
}

#[test]
fn a_page_with_a_space_or_a_percent_escape_gets_a_warning() {
    let garden = garden(ON);
    let mut client = Client::start(&garden, Options::default());

    let warnings = open(&mut client, &garden, TART);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0]["severity"], 2);
    assert_eq!(warnings[0]["source"], "lsg");
    assert_eq!(
        warnings[0]["message"],
        "The page name Pear tart is not URL-safe: it has a space"
    );
    assert_eq!(
        warnings[0]["range"],
        json!({"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 13}})
    );

    // The warning sits on the `title::` value.
    let warnings = open(&mut client, &garden, SHARP);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(
        warnings[0]["message"],
        "The page name Music/Note/4/G# is not URL-safe: it has #"
    );
    assert_eq!(
        warnings[0]["range"],
        json!({"start": {"line": 0, "character": 8}, "end": {"line": 0, "character": 23}})
    );

    // Safe names and journals get none.
    assert_eq!(
        open(&mut client, &garden, "pages/Fruit___Pear-Tart.md"),
        Vec::<Value>::new()
    );
    assert_eq!(open(&mut client, &garden, JOURNAL), Vec::<Value>::new());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_comma_gets_a_warning_and_a_letter_outside_ascii_does_not() {
    let garden = garden(ON);
    let mut client = Client::start(&garden, Options::default());
    let warnings = open(&mut client, &garden, COMMA);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(
        warnings[0]["message"],
        "The page name Link a Page, Follow It is not URL-safe: it has a space and ,"
    );
    assert_eq!(
        titles(&actions(&mut client, &garden, COMMA)),
        ["Rename page to Link-a-Page-Follow-It"]
    );
    assert_eq!(open(&mut client, &garden, PERSON), Vec::<Value>::new());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_warning_follows_the_setting() {
    let garden = garden(OFF);
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(open(&mut client, &garden, TART), Vec::<Value>::new());
    garden.write("logseq/config.edn", ON);
    client.files_changed(&[(&garden.uri("logseq/config.edn"), 2)]);
    let uri = garden.uri(TART);
    let warnings = client.wait_until("the warning appears", |client| {
        client.request("lsg/status", Value::Null);
        client
            .notifications
            .iter()
            .rev()
            .find(|n| {
                n["method"] == "textDocument/publishDiagnostics"
                    && n["params"]["uri"] == uri.as_str()
            })
            .map(|n| n["params"]["diagnostics"].clone())
            .filter(|list| list.as_array().is_some_and(|list| !list.is_empty()))
    });
    assert_eq!(warnings[0]["code"], "url-unsafe-page-name");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_quick_fix_renames_the_page_and_its_links() {
    let garden = garden(ON);
    let mut client = Client::start(&garden, Options::default());
    open(&mut client, &garden, TART);
    let found = actions(&mut client, &garden, TART);
    assert_eq!(titles(&found), ["Rename page to Pear-tart"]);
    assert_eq!(found[0]["kind"], "quickfix");
    assert_eq!(found[0]["isPreferred"], true);
    client.apply_edit(&found[0]["edit"]);
    assert!(!garden.path(TART).exists());
    assert_eq!(garden.read(SAFE_TART), "- Bake at 180\n");
    assert_eq!(garden.read(RECIPES), "- [[Pear-tart]] for Sunday\n");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_quick_fix_spells_out_a_sharp_and_drops_a_question_mark() {
    let garden = garden(ON);
    let mut client = Client::start(&garden, Options::default());
    open(&mut client, &garden, SHARP);
    let found = actions(&mut client, &garden, SHARP);
    assert_eq!(titles(&found), ["Rename page to Music/Note/4/G-sharp"]);
    client.apply_edit(&found[0]["edit"]);
    assert!(!garden.path(SHARP).exists());
    assert_eq!(
        garden.read("pages/Music___Note___4___G-sharp.md"),
        "title:: Music/Note/4/G-sharp\n\n- A black key\n"
    );

    open(&mut client, &garden, QUESTION);
    assert_eq!(
        titles(&actions(&mut client, &garden, QUESTION)),
        ["Rename page to Q/Can-I-record-here"]
    );

    // A name with no obvious spelling keeps its warning and gets no action.
    assert_eq!(open(&mut client, &garden, DRAFT).len(), 1);
    assert_eq!(
        titles(&actions(&mut client, &garden, DRAFT)),
        Vec::<&str>::new()
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_suggested_name_that_is_another_page_s_title_merges_the_pages() {
    let garden = garden(ON);
    garden.write(SAFE_TART, "- Serve warm\n");
    let mut client = Client::start(&garden, Options::default());
    open(&mut client, &garden, TART);
    let found = actions(&mut client, &garden, TART);
    assert_eq!(titles(&found), ["Merge page into Pear-tart"]);
    client.apply_edit(&found[0]["edit"]);
    assert!(!garden.path(TART).exists());
    let merged = garden.read(SAFE_TART);
    assert!(
        merged.contains("- Serve warm\n") && merged.contains("- Bake at 180"),
        "{merged}"
    );
    assert_eq!(garden.read(RECIPES), "- [[Pear-tart]] for Sunday\n");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_suggested_name_that_is_another_page_s_alias_is_refused() {
    let garden = garden(ON);
    garden.write("pages/Tarts.md", "alias:: Pear-tart\n\n- Every tart\n");

    let options = Options {
        disabled_actions: true,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    open(&mut client, &garden, TART);
    let found = actions(&mut client, &garden, TART);
    assert_eq!(titles(&found), ["Rename page to Pear-tart"]);
    assert!(found[0]["edit"].is_null());
    let reason = found[0]["disabled"]["reason"].as_str().unwrap();
    assert!(reason.starts_with("cannot rename:"), "{reason}");
    assert_eq!(client.shutdown().code(), Some(0));

    // A client that cannot show a disabled action gets none.
    let mut client = Client::start(&garden, Options::default());
    open(&mut client, &garden, TART);
    assert_eq!(
        titles(&actions(&mut client, &garden, TART)),
        Vec::<&str>::new()
    );
    assert!(garden.path(TART).exists());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_garden_in_a_folder_of_a_repository_works_the_same() {
    let repository = Garden::empty();
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&repository.root)
        .status()
        .unwrap();
    assert!(status.success());
    let root = repository.root.join("docs");
    write_garden(&root, ON);
    let garden = Garden { root };

    let mut client = Client::spawn(true);
    client.initialize_result = client.initialize(&garden.root, Options::default()).unwrap();
    client.notify("initialized", json!({}));
    assert_eq!(open(&mut client, &garden, TART).len(), 1);
    let found = actions(&mut client, &garden, TART);
    assert_eq!(titles(&found), ["Rename page to Pear-tart"]);
    client.apply_edit(&found[0]["edit"]);
    assert_eq!(garden.read(SAFE_TART), "- Bake at 180\n");
    assert_eq!(garden.read(RECIPES), "- [[Pear-tart]] for Sunday\n");
    assert_eq!(client.shutdown().code(), Some(0));
    // `garden` points into the repository's folder, which removes it.
    std::mem::forget(garden);
}
