//! End-to-end tests of semantic tokens in `lsg lsp`.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

/// Each token of a `textDocument/semanticTokens/full` answer as its text and type name.
fn tokens(client: &mut Client, garden: &Garden, file: &str) -> Vec<(String, String)> {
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
        owned(&[
            ("id", "property"),
            ("66f1a2b0-0000-4000-8000-000000000001", "macro"),
        ])
    );
    // A document the index does not hold has no tokens.
    let answer = client.request(
        "textDocument/semanticTokens/full",
        json!({ "textDocument": { "uri": garden.uri("pages/Missing.md") } }),
    );
    assert_eq!(answer, Value::Null);
    assert_eq!(client.shutdown().code(), Some(0));
}
