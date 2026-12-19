//! Runs `tests/page-search/fixture.json`, which `mise run search:page-fixture` makes with
//! the Fuse.js and remove-accents releases Logseq 0.10.15 runs, so the Rust port lists the
//! same pages in the same order as Logseq. `tests/page-search.test.cjs` runs the same
//! fixture against the browser port.
use logseq_gardener_sdk::page_search::{LIMIT, PageSearch, menu_order};
use serde_json::Value;
use std::{fs, path::PathBuf};

fn read(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/page-search")
        .join(name);
    fs::read_to_string(path).unwrap()
}

#[test]
fn lists_the_pages_logseq_lists_in_its_order() {
    let names_text = read("names.txt");
    let names: Vec<&str> = names_text.lines().collect();
    let fixture: Value = serde_json::from_str(&read("fixture.json")).unwrap();
    let search = PageSearch::new(names.iter().copied());
    let numbers = |value: &Value| -> Vec<usize> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap() as usize)
            .collect()
    };
    let queries = fixture["queries"].as_array().unwrap();
    assert!(queries.len() > 100);
    let mut wrong = Vec::new();
    for entry in queries {
        let query = entry["query"].as_str().unwrap();
        let found = search.search(query, LIMIT, |_| false);
        if found != numbers(&entry["found"]) {
            wrong.push(format!("page-search {query:?}"));
            continue;
        }
        let menu = menu_order(found, |at| names[at], query);
        if menu != numbers(&entry["menu"]) {
            wrong.push(format!("menu {query:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} differ: {wrong:?}",
        wrong.len(),
        queries.len()
    );
}
