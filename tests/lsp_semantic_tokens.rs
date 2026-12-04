//! End-to-end tests of semantic tokens in `lsg lsp`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

/// Each token of a `textDocument/semanticTokens/full` answer as its text and type name.
fn tokens(client: &mut Client, garden: &Garden, file: &str) -> Vec<(String, String)> {
    tokens_with_modifiers(client, garden, file)
        .into_iter()
        .map(|(text, kind, _)| (text, kind))
        .collect()
}

/// Each token of a `textDocument/semanticTokens/full` answer as its text, type name and
/// modifier bits.
fn tokens_with_modifiers(
    client: &mut Client,
    garden: &Garden,
    file: &str,
) -> Vec<(String, String, u64)> {
    let legend: Vec<String> =
        client.initialize_result["capabilities"]["semanticTokensProvider"]["legend"]["tokenTypes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|name| name.as_str().unwrap().to_owned())
            .collect();
    let answer = client.request(
        "textDocument/semanticTokens/full",
        json!({ "textDocument": { "uri": garden.uri(file) } }),
    );
    let data: Vec<u64> = answer["data"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|n| n.as_u64().unwrap())
        .collect();
    let text = garden.read(file);
    let lines: Vec<&str> = text.lines().collect();
    let (mut line, mut start) = (0, 0);
    data.chunks(5)
        .map(|token| {
            if token[0] > 0 {
                start = 0;
            }
            line += token[0] as usize;
            start += token[1] as usize;
            let length = token[2] as usize;
            // The test text is ASCII, so UTF-16 and UTF-8 columns agree.
            (
                lines[line][start..start + length].to_owned(),
                legend[token[3] as usize].clone(),
                token[4],
            )
        })
        .collect()
}

#[test]
fn semantic_tokens_mark_links_tags_block_references_properties_dates_and_tasks() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Pear.md",
        "- A fruit\n  id:: 66f1a2b0-0000-4000-8000-000000000001\n",
    );
    let notes = "type:: note\n\n- [[Pear]] and #fruit and ((66f1a2b0-0000-4000-8000-000000000001))\n- TODO Pick\n  SCHEDULED: <2026-12-04 Fri>\n- Plain text\n- DOING [#B] Pick\n";
    garden.write("pages/Notes.md", notes);
    let mut client = Client::start(&garden, Options::default());
    let provider = &client.initialize_result["capabilities"]["semanticTokensProvider"];
    assert_eq!(provider["full"], true, "{provider}");
    let owned = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(text, kind)| ((*text).to_owned(), (*kind).to_owned()))
            .collect()
    };
    assert_eq!(
        tokens(&mut client, &garden, "pages/Notes.md"),
        owned(&[
            ("type", "property"),
            ("[[Pear]]", "class"),
            ("#fruit", "decorator"),
            ("((66f1a2b0-0000-4000-8000-000000000001))", "macro"),
            ("TODO", "keyword"),
            ("<2026-12-04 Fri>", "number"),
            ("DOING", "keyword"),
            ("[#B]", "enumMember"),
        ])
    );
    assert_eq!(
        tokens(&mut client, &garden, "pages/Pear.md"),
        owned(&[("id:: 66f1a2b0-0000-4000-8000-000000000001", "comment")])
    );
    // A document the index does not hold has no tokens.
    let answer = client.request(
        "textDocument/semanticTokens/full",
        json!({ "textDocument": { "uri": garden.uri("pages/Missing.md") } }),
    );
    assert_eq!(answer, Value::Null);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn semantic_tokens_mark_the_first_line_of_a_finished_task_deprecated() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Notes.md",
        "- DONE Pick [[Pear]]\n  SCHEDULED: <2026-12-04 Fri>\n- CANCELED Wash\n- TODO Eat\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let legend = &client.initialize_result["capabilities"]["semanticTokensProvider"]["legend"];
    assert_eq!(legend["tokenModifiers"], json!(["deprecated"]), "{legend}");
    let found = tokens_with_modifiers(&mut client, &garden, "pages/Notes.md");
    let expected: Vec<(String, String, u64)> = [
        ("DONE", "keyword", 1),
        (" Pick ", "comment", 1),
        ("[[Pear]]", "class", 1),
        ("<2026-12-04 Fri>", "number", 0),
        ("CANCELED", "keyword", 1),
        (" Wash", "comment", 1),
        ("TODO", "keyword", 0),
    ]
    .iter()
    .map(|(text, kind, bits)| ((*text).to_owned(), (*kind).to_owned(), *bits))
    .collect();
    assert_eq!(found, expected);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn semantic_tokens_mark_highlights_around_the_links_inside_them() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Notes.md",
        "- Eat ^^ripe [[Pear]] now^^ and ==soon==\n- DONE ^^Pick^^\n- `^^code^^` and ^^ spaced^^\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let found = tokens_with_modifiers(&mut client, &garden, "pages/Notes.md");
    let expected: Vec<(String, String, u64)> = [
        ("^^ripe ", "string", 0),
        ("[[Pear]]", "class", 0),
        (" now^^", "string", 0),
        ("==soon==", "string", 0),
        ("DONE", "keyword", 1),
        (" ", "comment", 1),
        ("^^Pick^^", "string", 1),
    ]
    .iter()
    .map(|(text, kind, bits)| ((*text).to_owned(), (*kind).to_owned(), *bits))
    .collect();
    assert_eq!(found, expected);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn semantic_tokens_mark_the_name_and_braces_of_each_macro() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Notes.md",
        "- {{query (task TODO)}}\n- {{embed [[Pear]]}}\n- `{{video x}}`\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let found = tokens(&mut client, &garden, "pages/Notes.md");
    let expected: Vec<(String, String)> = [
        ("{{query", "function"),
        ("}}", "function"),
        ("{{embed", "function"),
        ("[[Pear]]", "class"),
        ("}}", "function"),
    ]
    .iter()
    .map(|(text, kind)| ((*text).to_owned(), (*kind).to_owned()))
    .collect();
    assert_eq!(found, expected);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn semantic_tokens_mark_the_opening_and_closing_lines_of_each_block() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Notes.md",
        "- #+BEGIN_QUERY\n  {:query [[Pear]]}\n  #+END_QUERY\n- #+BEGIN_SRC python\n  x = 1\n  #+END_SRC\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let found = tokens(&mut client, &garden, "pages/Notes.md");
    let expected: Vec<(String, String)> = [
        ("#+BEGIN_QUERY", "keyword"),
        ("[[Pear]]", "class"),
        ("#+END_QUERY", "keyword"),
        ("#+BEGIN_SRC", "keyword"),
        ("#+END_SRC", "keyword"),
    ]
    .iter()
    .map(|(text, kind)| ((*text).to_owned(), (*kind).to_owned()))
    .collect();
    assert_eq!(found, expected);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn semantic_tokens_dim_each_property_line_logseq_hides() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Notes.md",
        "- Pick [[Pear]]\n  collapsed:: true\n  colour:: [[red]]\n  heading:: 2\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let found = tokens_with_modifiers(&mut client, &garden, "pages/Notes.md");
    let expected: Vec<(String, String, u64)> = [
        ("[[Pear]]", "class", 0),
        ("collapsed:: true", "comment", 0),
        ("colour", "property", 0),
        ("[[red]]", "class", 0),
        ("heading:: 2", "comment", 0),
    ]
    .iter()
    .map(|(text, kind, bits)| ((*text).to_owned(), (*kind).to_owned(), *bits))
    .collect();
    assert_eq!(found, expected);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn semantic_tokens_dim_each_line_of_a_drawer() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write(
        "pages/Notes.md",
        "- TODO Pick [[Pear]]\n  :LOGBOOK:\n  CLOCK: [2026-12-03 Thu 15:20:11]\n  :END:\n- Wash [[Pear]]\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let found = tokens(&mut client, &garden, "pages/Notes.md");
    let expected: Vec<(String, String)> = [
        ("TODO", "keyword"),
        ("[[Pear]]", "class"),
        (":LOGBOOK:", "comment"),
        ("CLOCK: [2026-12-03 Thu 15:20:11]", "comment"),
        (":END:", "comment"),
        ("[[Pear]]", "class"),
    ]
    .iter()
    .map(|(text, kind)| ((*text).to_owned(), (*kind).to_owned()))
    .collect();
    assert_eq!(found, expected);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn semantic_tokens_dim_each_property_line_the_garden_hides() {
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        "{:block-hidden-properties #{:secret}}\n",
    );
    garden.write(
        "pages/Notes.md",
        "- Pick [[Pear]]\n  secret:: 42\n  colour:: [[red]]\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let found = tokens(&mut client, &garden, "pages/Notes.md");
    let expected: Vec<(String, String)> = [
        ("[[Pear]]", "class"),
        ("secret:: 42", "comment"),
        ("colour", "property"),
        ("[[red]]", "class"),
    ]
    .iter()
    .map(|(text, kind)| ((*text).to_owned(), (*kind).to_owned()))
    .collect();
    assert_eq!(found, expected);
    assert_eq!(client.shutdown().code(), Some(0));
}

const TOKENS_REFRESH: &str = "workspace/semanticTokens/refresh";

/// How many times the server has asked the client to fetch semantic tokens again. The
/// server answers in order, so the answer to a token request arrives after everything the
/// server sent for the messages before it.
fn token_refreshes(client: &mut Client, garden: &Garden, file: &str) -> usize {
    tokens(client, garden, file);
    let sent = client.server_requests.iter();
    sent.filter(|request| request["method"] == TOKENS_REFRESH)
        .count()
}

fn notes_garden() -> Garden {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("pages/Notes.md", "- Pick [[Pear]]\n  secret:: 42\n");
    garden
}

#[test]
fn a_change_to_the_hidden_properties_asks_for_the_tokens_again() {
    let garden = notes_garden();
    let mut client = Client::start(&garden, Options::default());
    let notes = garden.uri("pages/Notes.md");
    client.open(&notes, &garden.read("pages/Notes.md"));
    let config = garden.uri("logseq/config.edn");
    assert_eq!(token_refreshes(&mut client, &garden, "pages/Notes.md"), 0);

    garden.write(
        "logseq/config.edn",
        "{:block-hidden-properties #{:secret}}\n",
    );
    client.files_changed(&[(&config, 2)]);
    assert_eq!(token_refreshes(&mut client, &garden, "pages/Notes.md"), 1);
    assert_eq!(client.wait_for_server_request(TOKENS_REFRESH), Value::Null);
    let found = tokens(&mut client, &garden, "pages/Notes.md");
    assert_eq!(found[1], ("secret:: 42".to_owned(), "comment".to_owned()));

    // Another setting leaves the tokens as they were.
    garden.write(
        "logseq/config.edn",
        "{:block-hidden-properties #{:secret} :preferred-format :markdown}\n",
    );
    client.files_changed(&[(&config, 2)]);
    assert_eq!(token_refreshes(&mut client, &garden, "pages/Notes.md"), 1);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_client_that_cannot_fetch_tokens_again_gets_no_request() {
    let garden = notes_garden();
    let options = Options {
        refreshes_tokens: false,
        ..Options::default()
    };
    let mut client = Client::start(&garden, options);
    let notes = garden.uri("pages/Notes.md");
    client.open(&notes, &garden.read("pages/Notes.md"));
    garden.write(
        "logseq/config.edn",
        "{:block-hidden-properties #{:secret}}\n",
    );
    client.files_changed(&[(&garden.uri("logseq/config.edn"), 2)]);
    let found = tokens(&mut client, &garden, "pages/Notes.md");
    assert_eq!(found[1], ("secret:: 42".to_owned(), "comment".to_owned()));
    assert_eq!(token_refreshes(&mut client, &garden, "pages/Notes.md"), 0);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn names_in_the_value_of_a_comma_separated_key_are_pages() {
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        "{:property/separated-by-commas #{:authors}}\n",
    );
    garden.write("pages/Notes.md", "- Book\n  authors:: Ann Lee, Bo Chen\n");
    garden.write("pages/Ann Lee.md", "- A writer\n");
    let mut client = Client::start(&garden, Options::default());
    let found = tokens(&mut client, &garden, "pages/Notes.md");
    let expected: Vec<(String, String)> = [
        ("authors", "property"),
        ("Ann Lee", "class"),
        ("Bo Chen", "class"),
    ]
    .iter()
    .map(|(text, kind)| ((*text).to_owned(), (*kind).to_owned()))
    .collect();
    assert_eq!(found, expected);
    let notes = garden.uri("pages/Notes.md");
    let params = client.at(&notes, &garden.read("pages/Notes.md"), "Ann Lee", 2);
    let answer = client.request("textDocument/definition", params);
    let locations = answer.as_array().unwrap_or_else(|| panic!("{answer}"));
    assert_eq!(locations.len(), 1, "{answer}");
    assert_eq!(locations[0]["uri"], json!(garden.uri("pages/Ann Lee.md")));
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_change_to_the_comma_separated_keys_asks_for_the_tokens_again() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("pages/Notes.md", "- Book\n  authors:: Ann Lee\n");
    let mut client = Client::start(&garden, Options::default());
    let notes = garden.uri("pages/Notes.md");
    client.open(&notes, &garden.read("pages/Notes.md"));
    assert_eq!(
        tokens(&mut client, &garden, "pages/Notes.md"),
        [("authors".to_owned(), "property".to_owned())]
    );

    garden.write(
        "logseq/config.edn",
        "{:property/separated-by-commas #{:authors}}\n",
    );
    client.files_changed(&[(&garden.uri("logseq/config.edn"), 2)]);
    assert_eq!(token_refreshes(&mut client, &garden, "pages/Notes.md"), 1);
    let found = tokens(&mut client, &garden, "pages/Notes.md");
    assert_eq!(found[1], ("Ann Lee".to_owned(), "class".to_owned()));
    assert_eq!(client.shutdown().code(), Some(0));
}
