//! End-to-end tests of `lsg rename`, which renames a page and its links on disk.

#[path = "lsp/client.rs"]
mod client;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use client::Garden;
use serde_json::Value;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/lsp-rename-garden")
        .join(name)
}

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

/// A garden with a namespace parent that has no file, two favorites and a redirect.
fn namespace_garden() -> Garden {
    let garden = Garden::empty();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar\n :favorites [\"Home\"\n             \"lsg/How To/Install with mise\"]\n :lsg/redirects {\"Old Install\" \"lsg/How To/Install with mise\"\n                 \"Elsewhere\" \"Home\"}}\n",
    );
    garden.write(
        "pages/lsg___How To___Install with mise.md",
        "- Install `lsg` with mise.\n",
    );
    garden.write(
        "pages/Home.md",
        "- Start with [[lsg/How To/Install with mise]], or see #[[lsg/How To]].\n",
    );
    garden
}

#[test]
fn a_rename_rewrites_the_garden_as_the_expected_copy() {
    let garden = Garden::copy_of(&fixture("before"));
    let result = lsg(&garden.root, &["rename", "Fruit", "Sweet Produce"]);
    assert!(result.status.success(), "{result:?}");
    garden.assert_same_as(&fixture("after"));
    let stdout = text(&result.stdout);
    assert!(stdout.contains("pages/Recipes.md\n"), "{stdout}");
    assert!(
        stdout.contains("pages/Fruit.md -> pages/Sweet Produce.md\n"),
        "{stdout}"
    );
    assert!(text(&result.stderr).contains("changed"));
}

#[test]
fn a_dry_run_lists_the_same_files_and_writes_nothing() {
    let garden = Garden::copy_of(&fixture("before"));
    let dry = lsg(
        &garden.root,
        &["rename", "--dry-run", "Fruit", "Sweet Produce"],
    );
    assert!(dry.status.success(), "{dry:?}");
    garden.assert_same_as(&fixture("before"));
    assert!(text(&dry.stderr).contains("Nothing was written."));

    let other = Garden::copy_of(&fixture("before"));
    let real = lsg(&other.root, &["rename", "Fruit", "Sweet Produce"]);
    assert_eq!(dry.stdout, real.stdout);
}

#[test]
fn a_namespace_parent_with_no_file_renames_its_children() {
    let garden = namespace_garden();
    let result = lsg(
        Path::new("/"),
        &[
            "rename",
            "--graph",
            garden.root.to_str().unwrap(),
            "lsg/How To",
            "lsg/How-To",
        ],
    );
    assert!(result.status.success(), "{result:?}");
    assert!(
        garden
            .path("pages/lsg___How-To___Install with mise.md")
            .is_file()
    );
    assert!(
        !garden
            .path("pages/lsg___How To___Install with mise.md")
            .exists()
    );
    assert_eq!(
        garden.read("pages/Home.md"),
        "- Start with [[lsg/How-To/Install with mise]], or see #[[lsg/How-To]].\n"
    );
    let config = garden.read("logseq/config.edn");
    assert!(
        config.contains("\"Home\"\n             \"lsg/How-To/Install with mise\"]"),
        "{config}"
    );
    assert!(
        config.contains("{\"Old Install\" \"lsg/How-To/Install with mise\""),
        "{config}"
    );
}

#[test]
fn a_second_rename_keeps_redirects_direct() {
    let garden = namespace_garden();
    for (old, new) in [
        (
            "lsg/How To/Install with mise",
            "lsg/How-To/Install-with-mise",
        ),
        (
            "lsg/How-To/Install-with-mise",
            "lsg/Guide/Install-with-mise",
        ),
    ] {
        let result = lsg(&garden.path("pages"), &["rename", old, new]);
        assert!(result.status.success(), "{result:?}");
    }
    let config = garden.read("logseq/config.edn");
    assert!(
        config.contains("{\"Old Install\" \"lsg/Guide/Install-with-mise\"\n                 \"Elsewhere\" \"Home\"}"),
        "{config}"
    );
    assert!(
        config.contains("\"lsg/Guide/Install-with-mise\"]"),
        "{config}"
    );
    assert!(
        garden
            .path("pages/lsg___Guide___Install-with-mise.md")
            .is_file()
    );
    assert!(
        garden
            .read("pages/Home.md")
            .contains("[[lsg/Guide/Install-with-mise]]")
    );
}

#[test]
fn a_refused_rename_changes_no_file() {
    let garden = namespace_garden();
    garden.write("pages/Guide.md", "alias:: Manual\n\n- The guide.\n");
    let before = garden.files();
    let result = lsg(&garden.root, &["rename", "Home", "Manual"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert!(result.stdout.is_empty());
    assert!(text(&result.stderr).contains("pages/Guide.md"));
    assert_eq!(garden.files(), before);
}

#[test]
fn a_name_that_matches_no_page_changes_no_file() {
    let garden = namespace_garden();
    let before = garden.files();
    let result = lsg(&garden.root, &["rename", "Nothing Here", "Something"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert!(text(&result.stderr).contains("no page"));
    assert_eq!(garden.files(), before);
}

#[test]
fn a_folder_outside_a_garden_needs_graph() {
    let garden = Garden::empty();
    let result = lsg(&garden.root, &["rename", "A", "B"]);
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(text(&result.stderr).contains("--graph"));
}

#[test]
fn json_reports_each_file_and_page() {
    let garden = Garden::copy_of(&fixture("before"));
    let result = lsg(
        &garden.root,
        &[
            "rename",
            "--dry-run",
            "--format",
            "json",
            "Fruit",
            "Sweet Produce",
        ],
    );
    assert!(result.status.success(), "{result:?}");
    let value: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(value["format_version"], 1);
    assert_eq!(value["command_path"], serde_json::json!(["rename"]));
    assert_eq!(value["dry_run"], true);
    let files = value["files"].as_array().unwrap();
    assert!(files.iter().any(|file| file["path"] == "pages/Fruit.md"
        && file["new_path"] == "pages/Sweet Produce.md"
        && file["renamed"] == true));
    assert!(
        value["pages"]
            .as_array()
            .unwrap()
            .iter()
            .any(|page| page["from"] == "Fruit/Apple" && page["to"] == "Sweet Produce/Apple")
    );
}
