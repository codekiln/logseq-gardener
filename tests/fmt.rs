//! End-to-end tests of `lsg fmt`, which aligns the tables of Logseq pages on disk.

#[path = "lsp/client.rs"]
mod client;

use std::path::Path;
use std::process::{Command, Output, Stdio};

use client::Garden;
use serde_json::Value;

fn lsg(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(args)
        .current_dir(directory)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

const RAGGED: &str = "title:: Fruit\n\n- | Name | Colour |\n  |---|---|\n  | Apple | red |\n- ~~~\n  | a | b |\n  ~~~\n";
const ALIGNED: &str = "title:: Fruit\n\n- | Name  | Colour |\n  | ----- | ------ |\n  | Apple | red    |\n- ~~~\n  | a | b |\n  ~~~\n";

fn garden() -> Garden {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    garden.write("pages/Fruit.md", RAGGED);
    garden.write("pages/Plain.md", "- no table here\n");
    garden
}

#[test]
fn check_reports_an_unaligned_table_and_writes_nothing() {
    let garden = garden();
    let result = lsg(&garden.root, &["fmt", "--check"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert_eq!(
        text(&result.stdout),
        "pages/Fruit.md:3: table not aligned\n"
    );
    assert!(text(&result.stderr).contains("1 table is not aligned"));
    assert_eq!(garden.read("pages/Fruit.md"), RAGGED);
}

#[test]
fn fmt_aligns_the_table_and_a_second_check_passes() {
    let garden = garden();
    let result = lsg(&garden.root, &["fmt"]);
    assert_eq!(result.status.code(), Some(0), "{result:?}");
    assert_eq!(text(&result.stdout), "pages/Fruit.md\n");
    assert_eq!(garden.read("pages/Fruit.md"), ALIGNED);
    let again = lsg(&garden.root, &["fmt", "--check"]);
    assert_eq!(again.status.code(), Some(0), "{again:?}");
    assert!(again.stdout.is_empty());
}

#[test]
fn fmt_takes_files_and_reports_json() {
    let garden = garden();
    let result = lsg(
        &garden.root.join("pages"),
        &["fmt", "--check", "--format", "json", "Fruit.md", "Plain.md"],
    );
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let value: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(value["command_path"], serde_json::json!(["fmt"]));
    assert_eq!(value["files"], serde_json::json!(["Fruit.md"]));
    assert_eq!(
        value["tables"],
        serde_json::json!([{"path": "Fruit.md", "line": 3}])
    );
}

#[test]
fn fmt_outside_a_garden_without_files_is_a_usage_error() {
    let garden = Garden::empty();
    let result = lsg(&garden.root, &["fmt"]);
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(text(&result.stderr).contains("no logseq/config.edn"));
}
