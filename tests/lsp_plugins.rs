//! End-to-end tests of first-party plugins in `lsg lsp`: the `:lsg/plugins` key turns on a
//! plugin's server part, the `lsg/plugins` notification lists the plugins that are on, an
//! entry the server cannot use leaves the server running, and `page-maturity`'s server part
//! adds completion, hover, hints and the `lsg.pageMaturity` command.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options, position_at};
use serde_json::{Value, json};

const NOTES: &str = "pages/Notes.md";

/// A copy of the fixture garden whose `logseq/config.edn` ends with `extra`, such as
/// `:lsg/plugins [:page-maturity]`, or is unchanged when `extra` is empty.
fn garden_with(extra: &str) -> Garden {
    let garden = Garden::copy();
    set_config(&garden, extra);
    garden
}

/// Write the fixture's `logseq/config.edn` with `extra` before its closing brace.
fn set_config(garden: &Garden, extra: &str) {
    let fixture = std::fs::read_to_string(client::fixture().join("logseq/config.edn")).unwrap();
    let config = fixture.trim_end().trim_end_matches('}').to_owned() + "\n " + extra + "}\n";
    garden.write("logseq/config.edn", &config);
}

/// Change `logseq/config.edn` on disk and tell the server.
fn change_config(client: &mut Client, garden: &Garden, extra: &str) {
    set_config(garden, extra);
    client.files_changed(&[(&garden.uri("logseq/config.edn"), 2)]);
}

/// Start the server and take its first `lsg/plugins` notification.
fn start(garden: &Garden) -> (Client, Value) {
    let mut client = Client::start(garden, Options::default());
    let plugins = client.wait_for_notification("lsg/plugins");
    (client, plugins)
}

/// Every notification with `method` that arrived before the server answered a request sent
/// now, taken from the queue.
fn taken(client: &mut Client, method: &str) -> Vec<Value> {
    client.request("lsg/status", Value::Null);
    let mut found = Vec::new();
    client.notifications.retain(|notification| {
        let ours = notification["method"] == method;
        if ours {
            found.push(notification["params"].clone());
        }
        !ours
    });
    found
}

/// Open `path` with `text`, written to disk first so the index holds it.
fn open(client: &mut Client, garden: &Garden, path: &str, text: &str) -> String {
    garden.write(path, text);
    client.files_changed(&[(&garden.uri(path), 1)]);
    let uri = garden.uri(path);
    client.open(&uri, text);
    uri
}

/// The completion answer at the `|` in `typed`, for a page opened at `path`.
fn complete(client: &mut Client, garden: &Garden, path: &str, typed: &str) -> Value {
    let offset = typed.find('|').expect("the text marks the cursor with |");
    let text = typed.replacen('|', "", 1);
    let uri = open(client, garden, path, &text);
    client.request(
        "textDocument/completion",
        json!({
            "textDocument": {"uri": uri},
            "position": position_at(&text, offset, client.utf8),
        }),
    )
}

/// The hover at `inside` characters into the first `needle` of the page opened at `path`.
fn hover(client: &mut Client, garden: &Garden, path: &str, text: &str, needle: &str) -> Value {
    let uri = open(client, garden, path, text);
    let at = client.at(&uri, text, needle, 1);
    client.request("textDocument/hover", at)
}

fn hover_text(answer: &Value) -> String {
    answer["contents"]["value"]
        .as_str()
        .unwrap_or("")
        .to_owned()
}

fn labels(answer: &Value) -> Vec<String> {
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["label"].as_str().unwrap().to_owned())
        .collect()
}

/// The diagnostics published for `uri` since the last call, the latest list.
fn diagnostics(client: &mut Client, uri: &str) -> Vec<Value> {
    taken(client, "textDocument/publishDiagnostics")
        .into_iter()
        .rfind(|params| params["uri"] == uri)
        .map(|params| params["diagnostics"].as_array().unwrap().clone())
        .unwrap_or_default()
}

fn page_maturity(client: &mut Client, uri: &str) -> Result<Value, Value> {
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.pageMaturity", "arguments": [uri]}),
    )
}

#[test]
fn the_server_lists_the_turned_on_plugins_and_their_parts_at_start() {
    let garden = garden_with(":lsg/plugins [:sequence-header :page-maturity]");
    let (client, plugins) = start(&garden);
    assert_eq!(
        plugins,
        json!({"plugins": [
            {"id": "page-maturity", "parts": ["site", "server", "neovim"]},
            {"id": "sequence-header", "parts": ["site"]},
        ]})
    );
    let commands = &client.initialize_result["capabilities"]["executeCommandProvider"]["commands"];
    assert!(
        commands
            .as_array()
            .unwrap()
            .contains(&json!("lsg.pageMaturity")),
        "{commands}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

/// What a garden's server answers about stages: completion after `maturity::` and after
/// `[[`, hover on a stage, the diagnostics of a page with an unknown stage, and the
/// `lsg/plugins` notification.
fn answers(extra: &str) -> Vec<Value> {
    let garden = garden_with(extra);
    let (mut client, plugins) = start(&garden);
    let mut found = vec![plugins];
    found.push(complete(
        &mut client,
        &garden,
        NOTES,
        "maturity:: |\n\n- text\n",
    ));
    found.push(complete(&mut client, &garden, NOTES, "- see [[Fr|\n"));
    found.push(hover(
        &mut client,
        &garden,
        NOTES,
        "maturity:: [[Fruit]]\n\n- text\n",
        "Fruit",
    ));
    let uri = open(&mut client, &garden, NOTES, "maturity:: ripe\n\n- text\n");
    found.push(Value::Array(diagnostics(&mut client, &uri)));
    assert_eq!(client.shutdown().code(), Some(0));
    found
}

#[test]
fn a_garden_without_server_parts_gets_the_same_answers() {
    let none = answers("");
    assert_eq!(none[0], json!({"plugins": []}));
    assert_eq!(answers(":lsg/plugins []"), none);
    let site_only = answers(":lsg/plugins [:sequence-header]");
    assert_eq!(
        site_only[0],
        json!({"plugins": [{"id": "sequence-header", "parts": ["site"]}]})
    );
    assert_eq!(site_only[1..], none[1..]);
}

#[test]
fn page_maturity_adds_after_the_servers_own_answers() {
    let without = answers("");
    let with = answers(":lsg/plugins [:page-maturity]");
    // Completion after `[[` is unchanged.
    assert_eq!(with[2], without[2]);
    // Completion after `maturity::` keeps the server's items in their order, then the stages.
    let own = without[1]["items"].as_array().unwrap();
    let items = with[1]["items"].as_array().unwrap();
    assert_eq!(&items[..own.len()], &own[..]);
    let added: Vec<&str> = items[own.len()..]
        .iter()
        .map(|item| item["label"].as_str().unwrap())
        .collect();
    assert_eq!(added, ["seedling", "budding", "evergreen"]);
    // The server's hover for a value that names no stage is unchanged.
    assert_eq!(with[3], without[3]);
    // The hint follows the server's own diagnostics.
    let own = without[4].as_array().unwrap();
    let found = with[4].as_array().unwrap();
    assert_eq!(&found[..own.len()], &own[..]);
    assert_eq!(found.len(), own.len() + 1);
}

#[test]
fn completion_offers_each_stage_once_and_only_on_the_page_properties() {
    let garden = garden_with(":lsg/plugins [:page-maturity]");
    garden.write("pages/Old.md", "maturity:: budding\n\n- text\n");
    let (mut client, _) = start(&garden);
    let answer = complete(&mut client, &garden, NOTES, "maturity:: |\n\n- text\n");
    let found = labels(&answer);
    for stage in ["seedling", "budding", "evergreen"] {
        assert_eq!(
            found.iter().filter(|label| label.as_str() == stage).count(),
            1,
            "{stage} in {found:?}"
        );
    }
    // Typed text narrows the stages.
    let found = labels(&complete(
        &mut client,
        &garden,
        NOTES,
        "maturity:: ev|\n\n- text\n",
    ));
    assert!(found.contains(&"evergreen".to_owned()), "{found:?}");
    assert!(!found.contains(&"seedling".to_owned()), "{found:?}");
    // A property on a later block is not the page's.
    let found = labels(&complete(
        &mut client,
        &garden,
        NOTES,
        "- text\n  maturity:: |\n",
    ));
    assert!(!found.contains(&"evergreen".to_owned()), "{found:?}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn completion_offers_no_unused_stage_when_the_plugin_is_off() {
    let garden = garden_with("");
    let (mut client, _) = start(&garden);
    let found = labels(&complete(
        &mut client,
        &garden,
        NOTES,
        "maturity:: |\n\n- text\n",
    ));
    for stage in ["seedling", "budding", "evergreen"] {
        assert!(!found.contains(&stage.to_owned()), "{found:?}");
    }
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn hover_describes_a_stage_in_any_letter_case_link_or_privacy() {
    let garden = garden_with(":lsg/plugins [:page-maturity :sequence-header]");
    let (mut client, _) = start(&garden);
    let text = hover_text(&hover(
        &mut client,
        &garden,
        NOTES,
        "maturity:: Budding\n\n- text\n",
        "Budding",
    ));
    assert!(
        text.contains("**Budding**")
            && text.contains("A note that has been revised and clarified."),
        "{text}"
    );
    let text = hover_text(&hover(
        &mut client,
        &garden,
        NOTES,
        "maturity:: [[Evergreen]]\n\n- text\n",
        "Evergreen",
    ));
    assert!(
        text.contains("**Evergreen**")
            && text.contains("A reasonably complete note that may still change."),
        "{text}"
    );
    let text = hover_text(&hover(
        &mut client,
        &garden,
        NOTES,
        "public:: false\nmaturity:: seedling\n\n- text\n",
        "seedling",
    ));
    assert!(text.contains("**Seedling**"), "{text}");
    let answer = hover(
        &mut client,
        &garden,
        NOTES,
        "- text\n  maturity:: budding\n",
        "budding",
    );
    assert!(!hover_text(&answer).contains("**Budding**"), "{answer}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_plugin_section_follows_the_servers_hover_text() {
    let text = "maturity:: [[Evergreen]]\n\n- text\n";
    let hover_of = |extra: &str| {
        let garden = garden_with(extra);
        garden.write("pages/Evergreen.md", "- A stage of a note.\n");
        let (mut client, _) = start(&garden);
        let answer = hover(&mut client, &garden, NOTES, text, "Evergreen");
        assert_eq!(client.shutdown().code(), Some(0));
        hover_text(&answer)
    };
    let own = hover_of("");
    assert!(!own.is_empty());
    let with = hover_of(":lsg/plugins [:page-maturity]");
    assert!(with.starts_with(&own), "{with}");
    assert!(with[own.len()..].contains("**Evergreen**"), "{with}");
}

#[test]
fn a_hint_marks_a_value_the_site_would_not_label() {
    let garden = garden_with(":lsg/plugins [:page-maturity]");
    let (mut client, _) = start(&garden);
    let text = "maturity:: ripe\n\n- text\n";
    let uri = open(&mut client, &garden, NOTES, text);
    let start = text.find("ripe").unwrap();
    let found = diagnostics(&mut client, &uri);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["severity"], 4);
    assert_eq!(found[0]["code"], "page-maturity");
    assert_eq!(
        found[0]["range"],
        json!({
            "start": position_at(text, start, true),
            "end": position_at(text, start + 4, true),
        })
    );
    let message = found[0]["message"].as_str().unwrap();
    for stage in ["seedling", "budding", "evergreen"] {
        assert!(message.contains(stage), "{message}");
    }

    let uri = open(
        &mut client,
        &garden,
        "pages/Two.md",
        "maturity:: seedling, budding\n\n- text\n",
    );
    assert_eq!(diagnostics(&mut client, &uri).len(), 1);
    // The site reads the last value of a repeated key, so only that line can get a hint.
    let uri = open(
        &mut client,
        &garden,
        "pages/Repeated.md",
        "maturity:: ripe\nmaturity:: budding\n\n- text\n",
    );
    assert_eq!(diagnostics(&mut client, &uri), [] as [Value; 0]);
    let uri = open(
        &mut client,
        &garden,
        "pages/Good.md",
        "maturity:: Evergreen\n\n- text\n",
    );
    assert_eq!(diagnostics(&mut client, &uri), [] as [Value; 0]);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn no_hint_when_the_garden_hides_the_property() {
    let garden =
        garden_with(":lsg/plugins [:page-maturity]\n :block-hidden-properties #{:maturity}");
    let (mut client, _) = start(&garden);
    let uri = open(&mut client, &garden, NOTES, "maturity:: ripe\n\n- text\n");
    assert_eq!(diagnostics(&mut client, &uri), [] as [Value; 0]);
    // Completion still offers the stages, because the person editing sees the property.
    let found = labels(&complete(
        &mut client,
        &garden,
        NOTES,
        "maturity:: |\n\n- text\n",
    ));
    assert!(found.contains(&"budding".to_owned()), "{found:?}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_command_answers_a_pages_stage_or_null() {
    let garden = garden_with(":lsg/plugins [:page-maturity]");
    let (mut client, _) = start(&garden);
    let uri = open(
        &mut client,
        &garden,
        NOTES,
        "maturity:: budding\n\n- text\n",
    );
    assert_eq!(
        page_maturity(&mut client, &uri),
        Ok(json!({
            "stage": "budding",
            "name": "Budding",
            "description": "A note that has been revised and clarified.",
        }))
    );
    let uri = open(
        &mut client,
        &garden,
        "pages/Ripe.md",
        "maturity:: ripe\n\n- text\n",
    );
    assert_eq!(page_maturity(&mut client, &uri), Ok(Value::Null));
    let uri = open(
        &mut client,
        &garden,
        "pages/Private.md",
        "public:: false\nmaturity:: seedling\n\n- text\n",
    );
    assert_eq!(
        page_maturity(&mut client, &uri).unwrap()["stage"],
        "seedling"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_command_of_a_plugin_that_is_off_names_the_plugin_and_the_file() {
    let garden = garden_with("");
    let (mut client, _) = start(&garden);
    let uri = open(
        &mut client,
        &garden,
        NOTES,
        "maturity:: budding\n\n- text\n",
    );
    let error = page_maturity(&mut client, &uri).unwrap_err();
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("page-maturity") && message.contains("logseq/config.edn"),
        "{message}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn editing_the_key_tells_the_editor_and_publishes_again() {
    let garden = garden_with(":lsg/plugins [:page-maturity]\n :favorites []");
    let (mut client, _) = start(&garden);
    let uri = open(&mut client, &garden, NOTES, "maturity:: ripe\n\n- text\n");
    assert_eq!(diagnostics(&mut client, &uri).len(), 1);

    // An unrelated edit sends no notification.
    change_config(
        &mut client,
        &garden,
        ":lsg/plugins [:page-maturity]\n :favorites [\"Fruit\"]",
    );
    assert_eq!(taken(&mut client, "lsg/plugins"), [] as [Value; 0]);

    // Removing the plugin lists none, clears the hint and stops the stages in completion.
    change_config(
        &mut client,
        &garden,
        ":lsg/plugins []\n :favorites [\"Fruit\"]",
    );
    assert_eq!(taken(&mut client, "lsg/plugins"), [json!({"plugins": []})]);
    let published: Vec<Value> = taken(&mut client, "textDocument/publishDiagnostics")
        .into_iter()
        .filter(|params| params["uri"] == uri)
        .collect();
    assert_eq!(published.last().unwrap()["diagnostics"], json!([]));
    let found = labels(&complete(
        &mut client,
        &garden,
        NOTES,
        "maturity:: |\n\n- text\n",
    ));
    assert!(!found.contains(&"evergreen".to_owned()), "{found:?}");

    // Adding it again publishes every open document again, with the hint.
    let text = "maturity:: ripe\n\n- text\n";
    client.notify(
        "textDocument/didChange",
        json!({"textDocument": {"uri": uri, "version": 9}, "contentChanges": [{"text": text}]}),
    );
    taken(&mut client, "textDocument/publishDiagnostics");
    change_config(&mut client, &garden, ":lsg/plugins [:page-maturity]");
    assert_eq!(taken(&mut client, "lsg/plugins").len(), 1);
    assert_eq!(diagnostics(&mut client, &uri).len(), 1);
    assert_eq!(client.shutdown().code(), Some(0));
}

/// The text of each `window/showMessage` warning since the last call.
fn warnings(client: &mut Client) -> Vec<String> {
    taken(client, "window/showMessage")
        .into_iter()
        .filter(|params| params["type"] == 2)
        .map(|params| params["message"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_bad_entry_warns_and_keeps_the_others_on() {
    let garden = garden_with(":lsg/plugins [:page-maturity :podcast-epsiode]");
    let (mut client, plugins) = start(&garden);
    assert_eq!(plugins["plugins"][0]["id"], "page-maturity");
    assert_eq!(plugins["plugins"].as_array().unwrap().len(), 1);
    let shown = warnings(&mut client);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(
        shown[0].contains(":podcast-epsiode")
            && shown[0].contains(env!("CARGO_PKG_VERSION"))
            && shown[0]
                .contains(":ableton-set, :page-maturity, :podcast-episode and :sequence-header"),
        "{}",
        shown[0]
    );
    let found = labels(&complete(
        &mut client,
        &garden,
        NOTES,
        "maturity:: |\n\n- text\n",
    ));
    assert!(found.contains(&"seedling".to_owned()), "{found:?}");

    // Two bad entries make one warning that names both.
    change_config(
        &mut client,
        &garden,
        ":lsg/plugins [:podcast-epsiode \"page-maturity\"]",
    );
    let shown = warnings(&mut client);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(
        shown[0].contains(":podcast-epsiode does not ship")
            || shown[0].contains("names :podcast-epsiode"),
        "{}",
        shown[0]
    );
    assert!(
        shown[0].contains("entry \"page-maturity\" must be a keyword"),
        "{}",
        shown[0]
    );

    // A value that is not a vector turns on nothing.
    change_config(&mut client, &garden, ":lsg/plugins :page-maturity");
    let shown = warnings(&mut client);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].contains("must be a vector"), "{}", shown[0]);
    let uri = open(
        &mut client,
        &garden,
        NOTES,
        "maturity:: budding\n\n- text\n",
    );
    assert!(page_maturity(&mut client, &uri).is_err());

    // A file with no problem warns nothing.
    change_config(&mut client, &garden, ":lsg/plugins [:page-maturity]");
    assert_eq!(warnings(&mut client), [] as [String; 0]);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_manifest_plugins_id_loads_no_code() {
    let garden = garden_with(":lsg/plugins [:recorder]");
    garden.write(
        "plugins/recorder/lsg-plugin.json",
        r#"{"id": "recorder", "apiVersion": 1, "module": "recorder.mjs"}"#,
    );
    let (mut client, plugins) = start(&garden);
    assert_eq!(plugins, json!({"plugins": []}));
    let shown = warnings(&mut client);
    assert!(
        shown.len() == 1 && shown[0].contains("names :recorder, which lsg"),
        "{shown:?}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

const EPISODE: &str = "pages/Episode.md";

/// An episode page whose recording sits in the garden's mount, with a chapter heading, a
/// bullet under `## Chapters`, a note under a chapter and a dialogue line.
const EPISODE_PAGE: &str = "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]\n\n- # Infini Pad bass and 8bitfi\n\t- ![Episode recording](../assets/.remote/garden/Full.mp3)\n\t- ## Chapters\n\t\t- #### 05:12 Infini Pad as bass\n\t\t\t- 05:15 - the bass comes in\n\t\t\t- a note under the chapter\n\t\t- ### 18:17 Enter Microfreak/Preset/260 8bitfi\n- Spoken\n\t- codekiln · 01:28 — the second voice joins\n";

const MOUNTS: &str = "[mounts.garden]\npath = \"assets/.remote/garden\"\ndvc = \"garden\"\npublic = \"https://example.com/garden\"\n";

fn podcast_episode(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
) -> Result<Value, Value> {
    let position = client.at(uri, text, needle, 1)["position"].clone();
    client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.podcastEpisode", "arguments": [uri, position]}),
    )
}

#[test]
fn the_podcast_command_answers_the_recording_and_time_at_the_cursor() {
    let garden = garden_with(":lsg/plugins [:podcast-episode]");
    garden.write("asset-mounts.toml", MOUNTS);
    let (mut client, plugins) = start(&garden);
    assert_eq!(
        plugins,
        json!({"plugins": [{"id": "podcast-episode", "parts": ["site", "server", "neovim"]}]})
    );
    let uri = open(&mut client, &garden, EPISODE, EPISODE_PAGE);
    let at = |client: &mut Client, needle: &str| {
        podcast_episode(client, &uri, EPISODE_PAGE, needle).unwrap()
    };
    assert_eq!(
        at(&mut client, "### 18:17"),
        json!({
            "recording": "https://example.com/garden/Full.mp3",
            "seconds": 1097,
            "title": "Enter Microfreak/Preset/260 8bitfi",
            "episode": "Infini Pad bass and 8bitfi",
        })
    );
    assert_eq!(at(&mut client, "05:15 - the bass")["seconds"], 315);
    let note = at(&mut client, "a note under");
    assert_eq!(
        (note["seconds"].clone(), note["title"].clone()),
        (json!(312), json!("Infini Pad as bass"))
    );
    let line = at(&mut client, "codekiln ·");
    assert_eq!(
        (line["seconds"].clone(), line["title"].clone()),
        (json!(88), json!("the second voice joins"))
    );
    let start = at(&mut client, "Spoken");
    assert_eq!(
        (start["seconds"].clone(), start["title"].clone()),
        (json!(0), Value::Null)
    );
    garden.write("assets/.remote/garden/Full.mp3", "");
    assert_eq!(
        at(&mut client, "### 18:17")["recording"],
        json!(
            garden
                .path("assets/.remote/garden/Full.mp3")
                .display()
                .to_string()
        )
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_podcast_command_matches_the_type_in_any_case_through_an_alias_and_in_private() {
    let garden = garden_with(":lsg/plugins [:podcast-episode]");
    garden.write("asset-mounts.toml", MOUNTS);
    garden.write(
        "pages/Episode Type.md",
        "alias:: Logseq/Entity/Podcast/Episode\n\n- The type of an episode page\n",
    );
    let (mut client, _) = start(&garden);
    for (path, first) in [
        (
            "pages/Lower.md",
            "logseq-entity:: [[logseq/entity/podcast/episode]]",
        ),
        ("pages/Aliased.md", "logseq-entity:: [[Episode Type]]"),
        (
            "pages/Private.md",
            "public:: false\nlogseq-entity:: [[Logseq/Entity/Podcast/Episode]]",
        ),
    ] {
        let text = EPISODE_PAGE.replacen(
            "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]",
            first,
            1,
        );
        let uri = open(&mut client, &garden, path, &text);
        let answer = podcast_episode(&mut client, &uri, &text, "### 18:17");
        assert_eq!(
            answer.map(|answer| answer["seconds"].clone()),
            Ok(json!(1097)),
            "{path}"
        );
    }
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_podcast_command_says_why_a_page_cannot_be_played() {
    let garden = garden_with(":lsg/plugins [:podcast-episode]");
    let (mut client, _) = start(&garden);
    let message =
        |answer: Result<Value, Value>| answer.unwrap_err()["message"].as_str().unwrap().to_owned();
    let text = "- # Not an episode\n\t- ![A](../assets/a.mp3)\n";
    let uri = open(&mut client, &garden, NOTES, text);
    let error = message(podcast_episode(&mut client, &uri, text, "Not an"));
    assert!(error.contains("Logseq/Entity/Podcast/Episode"), "{error}");
    let uri = open(&mut client, &garden, EPISODE, EPISODE_PAGE);
    garden.write("assets/.remote/garden/Full.mp3.dvc", "outs:\n");
    let error = message(podcast_episode(
        &mut client,
        &uri,
        EPISODE_PAGE,
        "### 18:17",
    ));
    assert!(
        error.contains("assets/.remote/garden/Full.mp3") && error.contains("dvc pull"),
        "{error}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_podcast_command_of_a_garden_without_the_plugin_names_the_plugin() {
    let garden = garden_with("");
    let (mut client, _) = start(&garden);
    let uri = open(&mut client, &garden, EPISODE, EPISODE_PAGE);
    let error = podcast_episode(&mut client, &uri, EPISODE_PAGE, "### 18:17").unwrap_err();
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains(":podcast-episode")
            && message.contains(":lsg/plugins")
            && message.contains("logseq/config.edn"),
        "{message}"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
