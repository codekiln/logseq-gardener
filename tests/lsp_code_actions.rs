//! End-to-end tests of the code actions in `lsg lsp`: one creates the file of a page, one
//! turns a block into a page, one adds a block's nested blocks to a page with a file, and
//! one writes the right weekday of a planning date, and two replace a block reference with
//! the block's text or with an embed.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options, position_of};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";
const QUINCE: &str = "pages/Fruit___Quince.md";
const TART: &str = "pages/Pear tart.md";
const FRUIT: &str = "pages/Fruit.md";
const PEAR: &str = "pages/Fruit___Pear.md";

/// The actions for a range of a document.
fn actions(client: &mut Client, uri: &str, range: Value, only: Option<&[&str]>) -> Vec<Value> {
    let mut context = json!({"diagnostics": []});
    if let Some(only) = only {
        context["only"] = json!(only);
    }
    let answer = client.request(
        "textDocument/codeAction",
        json!({"textDocument": {"uri": uri}, "range": range, "context": context}),
    );
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .clone()
}

/// The actions with the cursor `inside` characters into the first `needle` of `text`.
fn actions_at(
    client: &mut Client,
    uri: &str,
    text: &str,
    needle: &str,
    inside: usize,
) -> Vec<Value> {
    let at = position_of(text, needle, inside, client.utf8);
    actions(client, uri, json!({"start": at, "end": at}), None)
}

fn whole() -> Value {
    json!({"start": {"line": 0, "character": 0}, "end": {"line": 1000, "character": 0}})
}

fn titles(actions: &[Value]) -> Vec<&str> {
    actions
        .iter()
        .map(|action| action["title"].as_str().unwrap())
        .collect()
}

#[test]
fn the_server_advertises_code_actions() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    assert_eq!(
        client.initialize_result["capabilities"]["codeActionProvider"],
        json!({"codeActionKinds": [
            "quickfix",
            "refactor",
            "refactor.extract",
            "refactor.inline",
            "refactor.rewrite",
        ]})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_link_to_a_page_without_a_file_offers_to_create_it() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let found = actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4);
    assert_eq!(titles(&found), ["Create the page Fruit/Quince"]);
    let action = &found[0];
    assert_eq!(action["kind"], "refactor");
    assert_eq!(
        action["edit"]["documentChanges"],
        json!([
            {
                "kind": "create",
                "uri": garden.uri(QUINCE),
                "options": {"overwrite": false, "ignoreIfExists": true},
            },
            {
                "textDocument": {"uri": garden.uri(QUINCE), "version": null},
                "edits": [{
                    "range": {
                        "start": {"line": 0, "character": 0},
                        "end": {"line": 0, "character": 0},
                    },
                    "newText": "-",
                }],
            },
        ])
    );

    // A link to a page with a file, ordinary text and a link inside code offer nothing.
    assert!(actions_at(&mut client, &uri, &text, "[[Malus]]", 3).is_empty());
    assert!(actions_at(&mut client, &uri, &text, "Apple cake", 2).is_empty());
    assert!(actions_at(&mut client, &uri, &text, "[[Inside Code]]", 4).is_empty());

    // With the file created, the page has a file and the action is gone.
    client.apply_edit(&action["edit"]);
    assert_eq!(garden.read(QUINCE), "-");
    client.files_changed(&[(&garden.uri(QUINCE), 1)]);
    assert!(actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_page_open_with_its_empty_bullet_offers_no_create_action() {
    // The Neovim plugin opens a page with no file holding one unsaved `-`. An action that
    // wrote `-` into that buffer would leave `--`, so the open buffer counts as the page's
    // file until it closes.
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let quince = garden.uri(QUINCE);
    client.open(&quince, "-");
    assert!(actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4).is_empty());
    client.close(&quince);
    assert_eq!(
        titles(&actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4)),
        ["Create the page Fruit/Quince"]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_range_offers_each_page_without_a_file_once() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    // `type:: [[Category]]`, `#sweet` and `[[Fruit/Quince]]` name pages without a file.
    let found = actions(&mut client, &uri, whole(), None);
    assert_eq!(
        titles(&found),
        [
            "Create the page Category",
            "Create the page sweet",
            "Create the page Fruit/Quince",
        ]
    );
    // A selection that ends where a link starts takes that link.
    let text = garden.read(RECIPES);
    let range = json!({
        "start": position_of(&text, "- Ideas", 0, true),
        "end": position_of(&text, "[[Fruit/Quince]]", 0, true),
    });
    let found = actions(&mut client, &uri, range, None);
    assert_eq!(titles(&found), ["Create the page Fruit/Quince"]);
    assert!(
        actions(
            &mut client,
            &garden.uri("pages/No Such Page.md"),
            whole(),
            None
        )
        .is_empty()
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_date_in_an_unsaved_edit_offers_its_journal() {
    let garden = Garden::copy();
    let options = Options {
        utf8: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let text = client.replace(
        &uri,
        2,
        &text,
        "- Ideas",
        "- 🍎 on [[2026-01-04]] and #[[New Tag]]\n- Ideas",
    );
    let found = actions_at(&mut client, &uri, &text, "[[2026-01-04]]", 5);
    assert_eq!(titles(&found), ["Create the journal Jan 4th, 2026"]);
    assert_eq!(
        found[0]["edit"]["documentChanges"][0]["uri"],
        garden.uri("journals/2026_01_04.md")
    );
    let found = actions_at(&mut client, &uri, &text, "#[[New Tag]]", 1);
    assert_eq!(titles(&found), ["Create the page New Tag"]);
    assert_eq!(
        found[0]["edit"]["documentChanges"][0]["uri"],
        garden.uri("pages/New Tag.md")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

/// A copy of the fixture garden whose `logseq/config.edn` names the default journal template
/// `Daily`, and whose `pages/Plans.md` links a later day's journal and an earlier day's.
fn garden_with_journal_template() -> Garden {
    let garden = Garden::copy();
    let config = garden.read("logseq/config.edn");
    let config = config.replacen('{', "{:default-templates {:journals \"Daily\"}\n ", 1);
    garden.write("logseq/config.edn", &config);
    garden.write(
        "pages/Templates.md",
        "- Daily\n  template:: Daily\n  template-including-parent:: false\n\t- Notes for <% current page %>\n\t- Tasks\n",
    );
    garden.write(
        "pages/Plans.md",
        "- Plan [[2999-01-04]] after [[2026-01-04]]\n",
    );
    garden
}

#[test]
fn a_later_days_journal_gets_the_default_journal_template() {
    let garden = garden_with_journal_template();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Plans.md");
    let text = garden.read("pages/Plans.md");
    let found = actions_at(&mut client, &uri, &text, "[[2999-01-04]]", 4);
    assert_eq!(titles(&found), ["Create the journal Jan 4th, 2999"]);
    client.apply_edit(&found[0]["edit"]);
    assert_eq!(
        garden.read("journals/2999_01_04.md"),
        "- Notes for [[Jan 4th, 2999]]\n- Tasks"
    );

    // An earlier day's journal gets one empty bullet, as in a garden without the setting.
    let found = actions_at(&mut client, &uri, &text, "[[2026-01-04]]", 4);
    assert_eq!(titles(&found), ["Create the journal Jan 4th, 2026"]);
    client.apply_edit(&found[0]["edit"]);
    assert_eq!(garden.read("journals/2026_01_04.md"), "-");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn the_only_list_filters_by_kind() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    assert_eq!(
        actions(&mut client, &uri, whole(), Some(&["refactor"])).len(),
        3
    );
    assert!(actions(&mut client, &uri, whole(), Some(&["quickfix"])).is_empty());
    assert!(actions(&mut client, &uri, whole(), Some(&["refactor.extract"])).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_editor_that_creates_no_files_gets_no_action() {
    let garden = Garden::copy();
    let options = Options {
        creates_files: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    assert!(actions(&mut client, &garden.uri(RECIPES), whole(), None).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_file_the_server_has_not_read_keeps_its_text() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    // An empty file is no page's file, so the action stays and the edit fills the file.
    garden.write(QUINCE, "");
    let found = actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4);
    assert_eq!(titles(&found), ["Create the page Fruit/Quince"]);
    client.apply_edit(&found[0]["edit"]);
    assert_eq!(garden.read(QUINCE), "-");
    // Another program writes the file, and the editor has not reported the change.
    garden.write(QUINCE, "- Quince keeps its text.\n");
    assert!(actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]", 4).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_with_nested_blocks_offers_to_turn_into_a_page() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let found = actions_at(&mut client, &uri, &text, "Pear tart", 2);
    assert_eq!(titles(&found), ["Turn into the page Pear tart"]);
    let action = &found[0];
    assert_eq!(action["kind"], "refactor.extract");
    let nested =
        "- {{embed [[Fruit/Pear]]}}\n- First made on [[Jan 2nd, 2026]], again on [[2026-01-03]].";
    assert_eq!(
        action["edit"]["documentChanges"],
        json!([
            {
                "kind": "create",
                "uri": garden.uri(TART),
                "options": {"overwrite": false, "ignoreIfExists": true},
            },
            {
                "textDocument": {"uri": garden.uri(TART), "version": null},
                "edits": [{
                    "range": {
                        "start": {"line": 0, "character": 0},
                        "end": {"line": 0, "character": 0},
                    },
                    "newText": nested,
                }],
            },
            {
                "textDocument": {"uri": uri, "version": null},
                "edits": [
                    {
                        "range": {
                            "start": position_of(&text, "Pear tart", 0, true),
                            "end": position_of(&text, "Pear tart", 9, true),
                        },
                        "newText": "[[Pear tart]]",
                    },
                    {
                        "range": {
                            "start": position_of(&text, "\n\t- {{embed [[Fruit/Pear]]}}", 0, true),
                            "end": position_of(&text, "\n- Ideas", 0, true),
                        },
                        "newText": "",
                    },
                ],
            },
        ])
    );
    // The cursor on the block's property line finds the same block.
    let found = actions_at(&mut client, &uri, &text, "type:: recipe\n\t- {{embed", 3);
    assert_eq!(titles(&found), ["Turn into the page Pear tart"]);

    // A first line with tags, a block without nested blocks and a nested line offer nothing.
    assert!(actions_at(&mut client, &uri, &text, "Apple cake", 2).is_empty());
    assert!(actions_at(&mut client, &uri, &text, "A reference to a block", 2).is_empty());
    assert!(actions_at(&mut client, &uri, &text, "First made on", 2).is_empty());

    client.apply_edit(&action["edit"]);
    assert_eq!(garden.read(TART), nested);
    let after = garden.read(RECIPES);
    assert!(
        after.contains("- [[Pear tart]]\n  type:: recipe\n- Ideas\n"),
        "{after}"
    );
    client.files_changed(&[(&garden.uri(TART), 1), (&uri, 2)]);
    assert!(actions_at(&mut client, &uri, &after, "Pear tart", 2).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_collapsed_block_in_an_unsaved_edit_turns_into_a_page() {
    let garden = Garden::copy();
    let options = Options {
        utf8: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let text = client.replace(
        &uri,
        2,
        &text,
        "- Ideas",
        "- TODO 🍎 Café plans\n  collapsed:: true\n\t- [[Fruit/Quince]]\n\t\t- jam\n- Ideas",
    );
    let found = actions_at(&mut client, &uri, &text, "Café plans", 1);
    assert_eq!(titles(&found), ["Turn into the page 🍎 Café plans"]);
    let changes = &found[0]["edit"]["documentChanges"];
    assert_eq!(changes[0]["uri"], garden.uri("pages/🍎 Café plans.md"));
    assert_eq!(
        changes[1]["edits"][0]["newText"],
        "- [[Fruit/Quince]]\n\t- jam"
    );
    let edits = changes[2]["edits"].as_array().unwrap();
    assert_eq!(edits.len(), 3);
    assert_eq!(edits[0]["newText"], "[[🍎 Café plans]]");
    assert_eq!(
        edits[0]["range"],
        json!({
            "start": position_of(&text, "🍎 Café plans", 0, false),
            "end": position_of(&text, "\n  collapsed:: true", 0, false),
        })
    );
    assert_eq!(
        edits[1]["range"],
        json!({
            "start": position_of(&text, "\n  collapsed:: true", 0, false),
            "end": position_of(&text, "\n\t- [[Fruit/Quince]]\n\t\t- jam", 0, false),
        })
    );
    assert_eq!(
        edits[2]["range"],
        json!({
            "start": position_of(&text, "\n\t- [[Fruit/Quince]]\n\t\t- jam", 0, false),
            "end": position_of(&text, "\n- Ideas", 0, false),
        })
    );

    // A block that is one link to a page without a file keeps its line, and the menu also
    // offers to create that page's file.
    let found = actions_at(&mut client, &uri, &text, "[[Fruit/Quince]]\n\t\t- jam", 4);
    assert_eq!(
        titles(&found),
        [
            "Create the page Fruit/Quince",
            "Turn into the page Fruit/Quince"
        ]
    );
    assert_eq!(
        found[1]["edit"]["documentChanges"][2]["edits"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn turning_into_a_page_follows_the_only_list_and_the_files_on_disk() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    let at = position_of(&text, "Pear tart", 2, true);
    let range = json!({"start": at, "end": at});
    for only in ["refactor", "refactor.extract"] {
        let found = actions(&mut client, &uri, range.clone(), Some(&[only]));
        assert_eq!(titles(&found), ["Turn into the page Pear tart"], "{only}");
    }
    for only in ["quickfix", "refactor.inline", "refactor.extract.function"] {
        assert!(
            actions(&mut client, &uri, range.clone(), Some(&[only])).is_empty(),
            "{only}"
        );
    }
    // A selection that reaches into the nested blocks picks no block.
    let reaching = json!({"start": at, "end": position_of(&text, "First made on", 0, true)});
    assert!(actions(&mut client, &uri, reaching, None).is_empty());
    // Another program writes the page's file, and the editor has not reported the change.
    garden.write(TART, "- Pear tart keeps its text.\n");
    assert!(actions(&mut client, &uri, range, None).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn an_editor_that_creates_no_files_turns_no_block_into_a_page() {
    let garden = Garden::copy();
    let options = Options {
        creates_files: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    assert!(actions_at(&mut client, &uri, &text, "Pear tart", 2).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_named_after_a_page_with_a_file_offers_to_add_to_that_page() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = garden.read(FRUIT);
    let pear = garden.read(PEAR);
    let found = actions_at(&mut client, &uri, &text, "[[Fruit/Pear]]\n\t\t- also", 4);
    assert_eq!(titles(&found), ["Add to the page Fruit/Pear"]);
    let action = &found[0];
    assert_eq!(action["kind"], "refactor.extract");
    let end = position_of(&pear, "00000001)).\n", 12, true);
    assert_eq!(
        action["edit"]["documentChanges"],
        json!([
            {
                "textDocument": {"uri": garden.uri(PEAR), "version": null},
                "edits": [{
                    "range": {"start": end, "end": end},
                    "newText": "- also called [[Pyrus]]\n",
                }],
            },
            {
                "textDocument": {"uri": uri, "version": null},
                "edits": [{
                    "range": {
                        "start": position_of(&text, "\n\t\t- also called [[Pyrus]]", 0, true),
                        "end": position_of(&text, "\n- #recipes", 0, true),
                    },
                    "newText": "",
                }],
            },
        ])
    );
    for only in ["refactor", "refactor.extract"] {
        let at = position_of(&text, "[[Fruit/Pear]]\n\t\t- also", 4, true);
        let range = json!({"start": at, "end": at});
        let found = actions(&mut client, &uri, range, Some(&[only]));
        assert_eq!(titles(&found), ["Add to the page Fruit/Pear"], "{only}");
    }

    client.apply_edit(&action["edit"]);
    assert_eq!(
        garden.read(PEAR),
        format!("{pear}- also called [[Pyrus]]\n")
    );
    let after = garden.read(FRUIT);
    assert!(after.contains("\t- [[Fruit/Pear]]\n- #recipes"), "{after}");
    client.files_changed(&[(&garden.uri(PEAR), 2), (&uri, 2)]);
    assert!(actions_at(&mut client, &uri, &after, "[[Fruit/Pear]]\n- #recipes", 4).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn adding_to_a_page_follows_unsaved_edits_of_both_documents() {
    let garden = Garden::copy();
    let options = Options {
        utf8: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    client.open(&uri, &text);
    let text = client.replace(
        &uri,
        2,
        &text,
        "- Ideas",
        "- TODO fruit\n  collapsed:: true\n\t- 🍎 Café\n- Ideas",
    );
    let fruit_uri = garden.uri(FRUIT);
    let fruit = garden.read(FRUIT);
    client.open(&fruit_uri, &fruit);
    let fruit = client.replace(
        &fruit_uri,
        2,
        &fruit,
        "on [[Recipes]].\n",
        "on [[Recipes]].\n- 🍐 unsaved",
    );
    let found = actions_at(&mut client, &uri, &text, "fruit\n  collapsed", 1);
    assert_eq!(titles(&found), ["Add to the page Fruit"]);
    let changes = &found[0]["edit"]["documentChanges"];
    assert_eq!(changes.as_array().unwrap().len(), 2);
    assert_eq!(changes[0]["textDocument"]["uri"], fruit_uri);
    let end = position_of(&fruit, "- 🍐 unsaved", 11, false);
    assert_eq!(
        changes[0]["edits"],
        json!([{"range": {"start": end, "end": end}, "newText": "\n- 🍎 Café"}])
    );
    let edits = changes[1]["edits"].as_array().unwrap();
    assert_eq!(edits.len(), 3);
    assert_eq!(edits[0]["newText"], "[[fruit]]");

    // The block of a page that names its own page offers nothing.
    let fruit = client.replace(&fruit_uri, 3, &fruit, "- 🍐 unsaved", "- Fruit\n\t- nested");
    assert!(actions_at(&mut client, &fruit_uri, &fruit, "Fruit\n\t- nested", 1).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_planning_date_with_another_weekday_offers_the_right_one() {
    const CHORES: &str = "pages/Chores.md";
    let garden = Garden::copy();
    let text = "- TODO Sow\n  SCHEDULED: <2026-12-04 Mon 10:00 .+1w>\n";
    garden.write(CHORES, text);
    let options = Options {
        creates_files: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let uri = garden.uri(CHORES);
    let found = actions_at(&mut client, &uri, text, "Mon", 1);
    assert_eq!(titles(&found), ["Write the weekday Fri"]);
    assert_eq!(found[0]["kind"], "quickfix");
    assert_eq!(found[0]["isPreferred"], true);
    let at = position_of(text, "Mon", 0, client.utf8);
    for only in ["refactor", "refactor.extract"] {
        assert!(
            actions(
                &mut client,
                &uri,
                json!({"start": at, "end": at}),
                Some(&[only])
            )
            .is_empty(),
            "{only}"
        );
    }
    assert!(actions_at(&mut client, &uri, text, "Sow", 1).is_empty());
    client.apply_edit(&found[0]["edit"]);
    assert_eq!(
        garden.read(CHORES),
        "- TODO Sow\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>\n"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_block_reference_offers_to_replace_it_with_text_or_an_embed() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(PEAR);
    let text = garden.read(PEAR);
    let reference = "((66f1a2b0-0000-4000-8000-000000000001))";
    let found = actions_at(&mut client, &uri, &text, reference, 5);
    assert_eq!(titles(&found), ["Replace with text", "Replace with embed"]);
    assert_eq!(found[0]["kind"], "refactor.inline");
    assert_eq!(found[1]["kind"], "refactor.rewrite");
    let new_text = |action: &Value| {
        action["edit"]["documentChanges"][0]["edits"][0]["newText"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    // Logseq leaves out the block's properties, such as `id::` and `colour::`.
    assert_eq!(new_text(&found[0]), "An apple is red or green.");
    assert_eq!(
        new_text(&found[1]),
        "{{embed ((66f1a2b0-0000-4000-8000-000000000001))}}"
    );

    // The `only` list picks one of them, and plain text offers neither.
    let at = position_of(&text, reference, 5, client.utf8);
    let range = json!({"start": at, "end": at});
    let inline = actions(&mut client, &uri, range.clone(), Some(&["refactor.inline"]));
    assert_eq!(titles(&inline), ["Replace with text"]);
    let rewrite = actions(&mut client, &uri, range, Some(&["refactor.rewrite"]));
    assert_eq!(titles(&rewrite), ["Replace with embed"]);
    assert!(actions_at(&mut client, &uri, &text, "Compare with", 2).is_empty());

    client.apply_edit(&found[0]["edit"]);
    assert!(
        garden
            .read(PEAR)
            .contains("- Compare with An apple is red or green..\n")
    );
    assert_eq!(client.shutdown().code(), Some(0));
}
