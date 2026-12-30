//! End-to-end tests of go to definition, find references, document highlights and hover in
//! `lsg lsp`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const APPLE: &str = "pages/Fruit___Apple.md";
const PEAR: &str = "pages/Fruit___Pear.md";
const FRUIT: &str = "pages/Fruit.md";
const RECIPES: &str = "pages/Recipes.md";
const JANUARY_2: &str = "journals/2026_01_02.md";
const JANUARY_3: &str = "journals/2026_01_03.md";

const START: &str = r#"{"start":{"line":0,"character":0},"end":{"line":0,"character":0}}"#;

/// The answer to a request at the first `needle` of a file, three characters in.
fn ask(client: &mut Client, garden: &Garden, method: &str, file: &str, needle: &str) -> Value {
    let params = client.at(&garden.uri(file), &garden.read(file), needle, 3);
    client.request(method, params)
}

/// Set `:property-pages/enabled? false` in the garden's settings and tell the server.
fn turn_property_pages_off(client: &mut Client, garden: &Garden) {
    let config = garden
        .read("logseq/config.edn")
        .replace('}', " :property-pages/enabled? false}");
    garden.write("logseq/config.edn", &config);
    client.files_changed(&[(&garden.uri("logseq/config.edn"), 2)]);
}

/// Where go to definition leads from the first `needle` of a file.
fn definition(client: &mut Client, garden: &Garden, file: &str, needle: &str) -> Value {
    ask(client, garden, "textDocument/definition", file, needle)
}

/// The one location in a definition answer: its file relative to the garden and its range.
fn one(garden: &Garden, answer: &Value) -> (String, Value) {
    let locations = answer.as_array().unwrap_or_else(|| panic!("{answer}"));
    assert_eq!(locations.len(), 1, "{answer}");
    (
        relative(garden, &locations[0]),
        locations[0]["range"].clone(),
    )
}

fn relative(garden: &Garden, location: &Value) -> String {
    let path = client::uri_to_path(location["uri"].as_str().unwrap());
    path.strip_prefix(&garden.root)
        .unwrap_or_else(|_| panic!("{} is outside the garden", path.display()))
        .to_string_lossy()
        .replace('\\', "/")
}

/// Each location of a references answer as its file and the text of its range.
fn places(client: &Client, garden: &Garden, answer: &Value) -> Vec<(String, String)> {
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|location| {
            let file = relative(garden, location);
            let text = garden.read(&file);
            let start = client::offset_of(&text, &location["range"]["start"], client.utf8);
            let end = client::offset_of(&text, &location["range"]["end"], client.utf8);
            (file, text[start..end].to_owned())
        })
        .collect()
}

fn references(
    client: &mut Client,
    garden: &Garden,
    file: &str,
    needle: &str,
    declaration: bool,
) -> Vec<(String, String)> {
    let mut params = client.at(&garden.uri(file), &garden.read(file), needle, 3);
    params["context"] = json!({"includeDeclaration": declaration});
    let answer = client.request("textDocument/references", params);
    places(client, garden, &answer)
}

fn place(file: &str, text: &str) -> (String, String) {
    (file.to_owned(), text.to_owned())
}

fn hover(client: &mut Client, garden: &Garden, file: &str, needle: &str) -> Value {
    ask(client, garden, "textDocument/hover", file, needle)
}

#[test]
fn the_server_advertises_definition_references_and_hover() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let capabilities = &client.initialize_result["capabilities"];
    assert_eq!(capabilities["definitionProvider"], true);
    assert_eq!(capabilities["referencesProvider"], true);
    assert_eq!(capabilities["hoverProvider"], true);
    // The custom request from the server's start stays.
    let params = client.at(&garden.uri(RECIPES), &garden.read(RECIPES), "[[Malus]]", 3);
    assert_eq!(client.request("lsg/occurrence", params)["kind"], "pageLink");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn definition_opens_the_page_each_kind_of_link_names() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let start: Value = serde_json::from_str(START).unwrap();
    for (file, needle, target) in [
        // A page link to a namespace page, in any letter case.
        (RECIPES, "[[Fruit/Apple]] and", APPLE),
        (JANUARY_2, "[[fruit/apple]]", APPLE),
        // The parent of a namespace.
        (PEAR, "[[Fruit]]", FRUIT),
        // An alias leads to the page that declares it.
        (RECIPES, "[[Malus]]", APPLE),
        (JANUARY_2, "[[Pyrus]]", PEAR),
        // Tags.
        (FRUIT, "#recipes", RECIPES),
        (RECIPES, "#[[multi word]]", "pages/multi word.md"),
        // A page link as the target of a labelled link, and a page embed.
        (RECIPES, "[the pear page]([[Fruit/Pear]])", PEAR),
        (RECIPES, "{{embed [[Fruit/Pear]]}}", PEAR),
        // A journal date in the title format and in another format Logseq accepts.
        (RECIPES, "[[Jan 2nd, 2026]]", JANUARY_2),
        (RECIPES, "[[2026-01-03]]", JANUARY_3),
        // Page names in property values: a link, and a bare name in `alias::`.
        (APPLE, "[[Fruit]], sweet", FRUIT),
        (APPLE, "Malus, [[Pomme]]", APPLE),
        // A page, a tag, a property value and a journal that have no file yet.
        (RECIPES, "[[Fruit/Quince]]", "pages/Fruit___Quince.md"),
        (RECIPES, "#sweet", "pages/sweet.md"),
        (APPLE, "sweet", "pages/sweet.md"),
        (RECIPES, "[[Category]]", "pages/Category.md"),
    ] {
        let answer = definition(&mut client, &garden, file, needle);
        assert_eq!(
            one(&garden, &answer),
            (target.to_owned(), start.clone()),
            "{needle} in {file}"
        );
    }
    assert!(!garden.path("pages/Fruit___Quince.md").exists());

    // Plain text leads nowhere.
    assert_eq!(
        definition(&mut client, &garden, RECIPES, "Peel four"),
        Value::Null
    );
    // A property key leads to the page named after it, unless property pages are off.
    let answer = definition(&mut client, &garden, RECIPES, "serves::");
    assert_eq!(one(&garden, &answer), ("pages/serves.md".to_owned(), start));
    assert!(!garden.path("pages/serves.md").exists());
    turn_property_pages_off(&mut client, &garden);
    assert_eq!(
        definition(&mut client, &garden, RECIPES, "serves::"),
        json!([])
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn definition_opens_the_block_a_reference_or_embed_names() {
    let garden = Garden::copy();
    let apple = garden.read(APPLE);
    let journal = garden.read(JANUARY_2);
    for utf8 in [true, false] {
        let options = Options {
            utf8,
            ..Options::default()
        };
        let mut client = Client::start(&garden, options);
        // The block's first line, from its dash to the end of the line.
        let line = |text: &str, needle: &str| {
            json!({
                "start": client::position_of(text, needle, 0, utf8),
                "end": client::position_of(text, needle, needle.len(), utf8),
            })
        };
        let embed = "{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}";
        assert_eq!(
            one(&garden, &definition(&mut client, &garden, RECIPES, embed)),
            (
                APPLE.to_owned(),
                line(&apple, "- Store apart from [[Fruit/Pear]].")
            )
        );
        let reference = "((66f1a2b0-0000-4000-8000-000000000004))";
        assert_eq!(
            one(
                &garden,
                &definition(&mut client, &garden, JANUARY_3, reference)
            ),
            (
                JANUARY_2.to_owned(),
                line(&journal, "- Baked the pear tart from [[Recipes]].")
            )
        );
        // A reference from another page.
        let shared = "((66f1a2b0-0000-4000-8000-000000000001))";
        assert_eq!(
            one(&garden, &definition(&mut client, &garden, PEAR, shared)).0,
            APPLE
        );
        // A reference to a block that is gone leads nowhere.
        let gone = "((66f1a2b0-0000-4000-8000-00000000dead))";
        assert_eq!(definition(&mut client, &garden, RECIPES, gone), json!([]));
        // A link after an emoji on its line, in both encodings.
        assert_eq!(
            one(
                &garden,
                &definition(&mut client, &garden, RECIPES, "[[Fruit/Apple]] and")
            )
            .0,
            APPLE
        );
        assert_eq!(client.shutdown().code(), Some(0));
    }
}

#[test]
fn definition_names_the_file_logseq_would_create() {
    // The legacy file name format and a journal file name format of the garden's own.
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        "{:journal/file-name-format \"yyyy-MM-dd\"}\n",
    );
    garden.write(
        "pages/Notes.md",
        "- [[Fruit/Quince]] and [[What is 50%?]] on [[Jan 4th, 2026]] or [[2026_01_05]]\n",
    );
    let mut client = Client::start(&garden, Options::default());
    for (needle, target) in [
        ("[[Fruit/Quince]]", "pages/Fruit%2FQuince.md"),
        ("[[What is 50%?]]", "pages/What is 50%25%3F.md"),
        ("[[Jan 4th, 2026]]", "journals/2026-01-04.md"),
        ("[[2026_01_05]]", "journals/2026-01-05.md"),
    ] {
        let answer = definition(&mut client, &garden, "pages/Notes.md", needle);
        assert_eq!(one(&garden, &answer).0, target, "{needle}");
    }

    // Once the file exists, the same link leads to it.
    garden.write("journals/2026-01-04.md", "- A new day.\n");
    client.files_changed(&[(&garden.uri("journals/2026-01-04.md"), 1)]);
    let answer = definition(&mut client, &garden, "pages/Notes.md", "[[Jan 4th, 2026]]");
    assert_eq!(one(&garden, &answer).0, "journals/2026-01-04.md");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn definition_on_a_planning_date_opens_that_days_journal() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("journals/2026_12_04.md", "- A Friday.\n");
    garden.write(
        "pages/Garden.md",
        "- TODO Sow the beans\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>\n- TODO Reap\n  DEADLINE: <2026-12-09 Wed>\n- Note SCHEDULED: <2026-12-04 Fri>\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let file = "pages/Garden.md";

    // A journal with a file, and one Logseq would create.
    let answer = definition(&mut client, &garden, file, "<2026-12-04 Fri 10:00");
    assert_eq!(
        one(&garden, &answer),
        (
            "journals/2026_12_04.md".into(),
            serde_json::from_str(START).unwrap()
        )
    );
    let answer = definition(&mut client, &garden, file, "<2026-12-09");
    assert_eq!(one(&garden, &answer).0, "journals/2026_12_09.md");
    assert!(!garden.root.join("journals/2026_12_09.md").exists());

    // The keyword and a date that is not a planning line lead nowhere.
    assert_eq!(
        definition(&mut client, &garden, file, "SCHEDULED: <2026-12-04 Fri 10"),
        Value::Null
    );
    assert_eq!(
        definition(&mut client, &garden, file, "<2026-12-04 Fri>"),
        Value::Null
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn references_on_a_journal_list_the_tasks_planned_for_that_day() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("journals/2026_12_04.md", "- A Friday.\n");
    let tasks = "- TODO Sow the beans\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>\n- TODO Reap\n  DEADLINE: <2026-12-09 Wed>\n- Due [[Dec 9th, 2026]]\n";
    garden.write("pages/Garden.md", tasks);
    let mut client = Client::start(&garden, Options::default());
    let journal = "journals/2026_12_04.md";

    // From the plain text of a journal.
    assert_eq!(
        references(&mut client, &garden, journal, "A Friday", false),
        [place("pages/Garden.md", "<2026-12-04 Fri 10:00 .+1w>")]
    );
    assert_eq!(
        references(&mut client, &garden, journal, "A Friday", true),
        [
            place(journal, ""),
            place("pages/Garden.md", "<2026-12-04 Fri 10:00 .+1w>")
        ]
    );
    // From a link to a journal that has no file.
    assert_eq!(
        references(&mut client, &garden, "pages/Garden.md", "[[Dec 9th", false),
        [
            place("pages/Garden.md", "<2026-12-09 Wed>"),
            place("pages/Garden.md", "[[Dec 9th, 2026]]"),
        ]
    );

    // A task scheduled in an open buffer counts before it is saved.
    let uri = garden.uri("pages/Garden.md");
    client.open(&uri, tasks);
    client.replace(&uri, 2, tasks, "<2026-12-09 Wed>", "<2026-12-04 Fri>");
    let mut params = client.at(&garden.uri(journal), &garden.read(journal), "A Friday", 3);
    params["context"] = json!({"includeDeclaration": false});
    let found = client.request("textDocument/references", params);
    assert_eq!(found.as_array().unwrap().len(), 2, "{found}");
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn references_on_a_planning_date_list_the_references_of_its_day() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("journals/2026_12_04.md", "- A Friday.\n");
    garden.write("pages/Notes.md", "- See [[Dec 4th, 2026]]\n");
    let tasks = "- TODO Sow the beans\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>\n- TODO Reap\n  DEADLINE: <2026-12-09 Wed>\n- Due [[Dec 9th, 2026]]\n";
    garden.write("pages/Garden.md", tasks);
    let mut client = Client::start(&garden, Options::default());
    let file = "pages/Garden.md";

    // A day with a journal: its links and its planning dates, the one under the cursor too.
    assert_eq!(
        references(&mut client, &garden, file, "<2026-12-04", true),
        [
            place("journals/2026_12_04.md", ""),
            place(file, "<2026-12-04 Fri 10:00 .+1w>"),
            place("pages/Notes.md", "[[Dec 4th, 2026]]"),
        ]
    );
    // A day without a journal.
    assert_eq!(
        references(&mut client, &garden, file, "<2026-12-09", false),
        [
            place(file, "<2026-12-09 Wed>"),
            place(file, "[[Dec 9th, 2026]]"),
        ]
    );
    // The keyword names the page the task is on, which nothing links to.
    assert!(references(&mut client, &garden, file, "DEADLINE", false).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn references_list_every_place_that_names_a_page_or_one_of_its_aliases() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let linked = [
        place(JANUARY_2, "[[fruit/apple]]"),
        place(FRUIT, "[[Fruit/Apple]]"),
        place(RECIPES, "[[Malus]]"),
        place(RECIPES, "[[Fruit/Apple]]"),
    ];
    // From a link that writes an alias of the page.
    assert_eq!(
        references(&mut client, &garden, RECIPES, "[[Malus]]", false),
        linked
    );
    // With the declaration: the page's file and the names its `alias::` gives it.
    let mut declared = vec![
        place(APPLE, ""),
        place(APPLE, "Malus"),
        place(APPLE, "[[Pomme]]"),
    ];
    declared.extend(linked.clone());
    assert_eq!(
        references(&mut client, &garden, RECIPES, "[[Malus]]", true),
        declared
    );

    // From plain text: the places that link to the current page.
    assert_eq!(
        references(&mut client, &garden, APPLE, "An apple is red", false),
        linked
    );
    assert_eq!(
        references(&mut client, &garden, PEAR, "A pear ripens", false),
        [
            place(JANUARY_2, "[[Pyrus]]"),
            place(FRUIT, "[[Fruit/Pear]]"),
            place(FRUIT, "[[Pyrus]]"),
            place(APPLE, "[[Fruit/Pear]]"),
            place(RECIPES, "[the pear page]([[Fruit/Pear]])"),
            place(RECIPES, "{{embed [[Fruit/Pear]]}}"),
        ]
    );

    // A page without a file has references and no declaration.
    assert_eq!(
        references(&mut client, &garden, RECIPES, "#sweet", true),
        [
            place(JANUARY_2, "#sweet"),
            place(APPLE, "sweet"),
            place(RECIPES, "#sweet"),
        ]
    );

    // An unsaved edit adds a reference.
    let uri = garden.uri(FRUIT);
    let text = garden.read(FRUIT);
    client.open(&uri, &text);
    client.replace(&uri, 2, &text, "trees and bushes", "trees like [[Pomme]]");
    let found = client.request(
        "textDocument/references",
        json!({
            "textDocument": {"uri": garden.uri(APPLE)},
            "position": {"line": 3, "character": 4},
            "context": {"includeDeclaration": false},
        }),
    );
    assert_eq!(found.as_array().unwrap().len(), linked.len() + 1);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn references_list_every_reference_and_embed_of_a_block() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let id = "66f1a2b0-0000-4000-8000-000000000002";
    let embed = format!("{{{{embed (({id}))}}}}");
    assert_eq!(
        references(&mut client, &garden, RECIPES, &embed, false),
        [place(RECIPES, &embed)]
    );
    // The declaration is the `id::` value of the block, and the cursor can be on it.
    assert_eq!(
        references(&mut client, &garden, APPLE, id, true),
        [place(APPLE, id), place(RECIPES, &embed)]
    );
    // A property key lists the lines that write it.
    assert_eq!(
        references(&mut client, &garden, RECIPES, "type:: recipe", false),
        [
            place(FRUIT, "type"),
            place(RECIPES, "type"),
            place(RECIPES, "type"),
            place(RECIPES, "type"),
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn hover_shows_a_block_and_a_page_as_markdown() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let recipes = garden.read(RECIPES);

    let embed = "{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}";
    let shown = hover(&mut client, &garden, RECIPES, embed);
    assert_eq!(shown["contents"]["kind"], "markdown");
    assert_eq!(
        shown["contents"]["value"],
        "**Fruit/Apple** › Keeps for months in a cool cellar.\n\nStore apart from [[Fruit/Pear]].\n\n1 reference"
    );
    assert_eq!(
        shown["range"],
        json!({
            "start": client::position_of(&recipes, embed, 0, true),
            "end": client::position_of(&recipes, embed, embed.len(), true),
        })
    );

    // A block with a property Logseq shows; its `id::` line is left out.
    let shown = hover(
        &mut client,
        &garden,
        PEAR,
        "((66f1a2b0-0000-4000-8000-000000000001))",
    );
    assert_eq!(
        shown["contents"]["value"],
        "**Fruit/Apple**\n\nAn apple is red or green.\ncolour:: red\n\n1 reference"
    );

    let shown = hover(&mut client, &garden, RECIPES, "[[Malus]]");
    assert_eq!(
        shown["contents"]["value"],
        "**Fruit/Apple**\n\nAliases: Malus, Pomme\n\n4 references\n\n---\n\n- An apple is red or green.\n  colour:: red\n- Keeps for months in a cool cellar.\n\t- Store apart from [[Fruit/Pear]]."
    );

    let shown = hover(&mut client, &garden, RECIPES, "[[Fruit/Quince]]");
    assert_eq!(
        shown["contents"]["value"],
        "**Fruit/Quince**\n\nThis page has no file. Go to definition opens `pages/Fruit___Quince.md`.\n\n1 reference"
    );
    let shown = hover(&mut client, &garden, RECIPES, "[[2026-01-03]]");
    let value = shown["contents"]["value"].as_str().unwrap();
    assert!(
        value.starts_with("**Jan 3rd, 2026**\n\n1 reference"),
        "{value}"
    );

    let gone = "((66f1a2b0-0000-4000-8000-00000000dead))";
    assert_eq!(
        hover(&mut client, &garden, RECIPES, gone)["contents"]["value"],
        "No block has this id."
    );
    assert_eq!(
        hover(&mut client, &garden, RECIPES, "Peel four"),
        Value::Null
    );
    let key = hover(&mut client, &garden, RECIPES, "serves::");
    let value = key["contents"]["value"].as_str().unwrap();
    assert!(
        value.starts_with(
            "**serves**\n\nThis page has no file. Go to definition opens `pages/serves.md`."
        ),
        "{value}"
    );
    assert_eq!(
        key["range"],
        json!({"start": {"line": 4, "character": 2}, "end": {"line": 4, "character": 8}})
    );
    turn_property_pages_off(&mut client, &garden);
    assert_eq!(
        hover(&mut client, &garden, RECIPES, "serves::"),
        Value::Null
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn hover_on_a_planning_date_shows_that_days_journal() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("journals/2026_12_04.md", "- A Friday.\n");
    garden.write("pages/Notes.md", "- See [[Dec 4th, 2026]]\n");
    let tasks = "- TODO Sow the beans\n  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>\n- TODO Reap\n  DEADLINE: <2026-12-09 Wed>\n";
    garden.write("pages/Garden.md", tasks);
    let mut client = Client::start(&garden, Options::default());
    let file = "pages/Garden.md";

    // A day with a journal: the summary a link to it shows, over the whole date.
    let date = "<2026-12-04 Fri 10:00 .+1w>";
    let shown = hover(&mut client, &garden, file, date);
    assert_eq!(
        shown["contents"]["value"],
        "**Dec 4th, 2026**\n\n2 references\n\n---\n\n- A Friday."
    );
    assert_eq!(
        shown["range"],
        json!({
            "start": client::position_of(tasks, date, 0, true),
            "end": client::position_of(tasks, date, date.len(), true),
        })
    );
    // A day without a journal.
    assert_eq!(
        hover(&mut client, &garden, file, "<2026-12-09")["contents"]["value"],
        "**Dec 9th, 2026**\n\nThis page has no file. Go to definition opens `journals/2026_12_09.md`.\n\n1 reference"
    );
    // The keyword is ordinary text.
    assert_eq!(hover(&mut client, &garden, file, "DEADLINE"), Value::Null);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn document_highlights_mark_the_places_in_the_page_that_name_the_same_thing() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("journals/2026_12_04.md", "- A Friday.\n");
    garden.write("pages/Pear.md", "alias:: Pyrus\n\n- A fruit\n");
    let notes = "alias:: Jottings\n\n- [[Pear]] and #pyrus and [[Jottings]]\n- TODO Pick\n  SCHEDULED: <2026-12-04 Fri>\n- See [[Dec 4th, 2026]] and plain text\n";
    garden.write("pages/Notes.md", notes);
    let mut client = Client::start(&garden, Options::default());
    assert_eq!(
        client.initialize_result["capabilities"]["documentHighlightProvider"],
        true
    );
    let file = "pages/Notes.md";
    let marked = |client: &mut Client, needle: &str| -> Vec<(String, u64)> {
        let found = ask(
            client,
            &garden,
            "textDocument/documentHighlight",
            file,
            needle,
        );
        let Value::Array(found) = found else {
            return Vec::new();
        };
        found
            .iter()
            .map(|highlight| {
                let range = &highlight["range"];
                let line = notes
                    .lines()
                    .nth(range["start"]["line"].as_u64().unwrap() as usize);
                let start = range["start"]["character"].as_u64().unwrap() as usize;
                let end = range["end"]["character"].as_u64().unwrap() as usize;
                (
                    line.unwrap()[start..end].to_owned(),
                    highlight["kind"].as_u64().unwrap(),
                )
            })
            .collect()
    };
    let read = |text: &str| (text.to_owned(), 2);
    // A page by its title and its alias.
    assert_eq!(
        marked(&mut client, "[[Pear]]"),
        [read("[[Pear]]"), read("#pyrus")]
    );
    // The page's own alias gives it the name, so it is a write.
    assert_eq!(
        marked(&mut client, "[[Jottings]]"),
        [("Jottings".to_owned(), 3), read("[[Jottings]]")]
    );
    // A journal and the planning dates of its day, from either one.
    let day = [read("<2026-12-04 Fri>"), read("[[Dec 4th, 2026]]")];
    assert_eq!(marked(&mut client, "[[Dec 4th"), day);
    assert_eq!(marked(&mut client, "<2026-12-04"), day);
    // Plain text has none.
    assert_eq!(
        ask(
            &mut client,
            &garden,
            "textDocument/documentHighlight",
            file,
            "plain text"
        ),
        Value::Null
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn help_describes_definition_references_and_hover() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["lsp", "help", "section", "behavior"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    for phrase in [
        "Go to definition",
        "<pages folder>/<file name>.md",
        "Find references",
        "Hover shows",
    ] {
        assert!(help.contains(phrase), "{phrase} is missing from {help}");
    }
}

#[test]
fn a_buffer_with_no_file_answers_hover_definition_and_references_as_a_page_does() {
    // The Journals view is one buffer that shows several journals, with no file of its own.
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = format!("lsg://journals{}", garden.root.display());
    let view = "Jan 2nd, 2026\n- Ate [[Fruit/Pear]] today\n- Then [[Fruit/Pear]] again and ((66f1a2b0-0000-4000-8000-000000000001))\n- Plain words\n";
    client.open(&uri, view);
    let in_view = |client: &mut Client, method: &str, needle: &str| {
        client.request(method, client.at(&uri, view, needle, 3))
    };

    // Hover and go to definition answer as they do for the same link in a page.
    let shown = in_view(&mut client, "textDocument/hover", "[[Fruit/Pear]] today");
    let in_page = hover(&mut client, &garden, RECIPES, "[[Fruit/Pear]]");
    assert_eq!(shown["contents"], in_page["contents"]);
    let pear = "[[Fruit/Pear]] today";
    assert_eq!(
        shown["range"],
        json!({
            "start": client::position_of(view, pear, 0, true),
            "end": client::position_of(view, pear, "[[Fruit/Pear]]".len(), true),
        })
    );
    let shown = in_view(
        &mut client,
        "textDocument/hover",
        "((66f1a2b0-0000-4000-8000-000000000001))",
    );
    assert_eq!(
        shown["contents"]["value"],
        "**Fruit/Apple**\n\nAn apple is red or green.\ncolour:: red\n\n1 reference"
    );
    let answer = in_view(
        &mut client,
        "textDocument/definition",
        "[[Fruit/Pear]] today",
    );
    let start: Value = serde_json::from_str(START).unwrap();
    assert_eq!(one(&garden, &answer), (PEAR.to_owned(), start));

    // Find references lists the places in the graph's files, and the view's text adds none.
    let mut params = client.at(&uri, view, "[[Fruit/Pear]] today", 3);
    params["context"] = json!({"includeDeclaration": false});
    let answer = client.request("textDocument/references", params);
    let in_page = references(&mut client, &garden, RECIPES, "[[Fruit/Pear]]", false);
    assert_eq!(places(&client, &garden, &answer), in_page);
    assert!(!in_page.is_empty());

    // Document highlights mark both links in the view.
    let marks = in_view(
        &mut client,
        "textDocument/documentHighlight",
        "[[Fruit/Pear]] today",
    );
    assert_eq!(marks.as_array().map(Vec::len), Some(2), "{marks}");

    // Plain text in the view belongs to no page.
    for method in [
        "textDocument/hover",
        "textDocument/definition",
        "textDocument/references",
    ] {
        let mut params = client.at(&uri, view, "Plain words", 3);
        params["context"] = json!({"includeDeclaration": true});
        assert_eq!(client.request(method, params), Value::Null, "{method}");
    }
    assert_eq!(client.shutdown().code(), Some(0));
}
