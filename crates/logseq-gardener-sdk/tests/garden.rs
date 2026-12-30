use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use logseq_gardener_sdk::ast::{Block, Inline};
use logseq_gardener_sdk::garden::{DocumentKind, Garden, GardenLoadError, load_garden};
use logseq_gardener_sdk::note_folders::NoteFolders;
use logseq_gardener_sdk::page_names::lookup_key;
use logseq_gardener_sdk::page_titles::{FilenameFormat, page_title};

static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "lsg-loader-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, relative: &str, contents: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contents).unwrap();
        path
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn retains_exact_source_outline_properties_and_references() {
    let fixture = Fixture::new();
    let source = concat!(
        "title:: Example\r\n",
        "- Parent [[Visible/Page]]  \r\n",
        "\t- Child café ((12345678-1234-1234-1234-123456789abc))\r\n",
        "\t  id:: abcdefab-1234-1234-1234-123456789abc\r\n",
        "- Literal `[[Inline/Secret]]`\r\n",
        "```text\r\n[[Fence/Secret]] ((abcdefab-1234-1234-1234-123456789abc))\r\n```\r\n",
    );
    let path = fixture.write("pages/Example.md", source);
    let garden = load_garden(&fixture.0).unwrap();
    assert_eq!(garden.documents.len(), 1);
    let document = &garden.documents[0];
    assert_eq!(document.relative_path, Path::new("pages/Example.md"));
    assert_eq!(document.kind, DocumentKind::Page);
    assert_eq!(document.source, source);
    assert_eq!(fs::read(&path).unwrap(), source.as_bytes());
    assert_eq!(document.parsed.refs.page, ["Visible/Page"]);
    assert_eq!(
        document.parsed.refs.block,
        ["12345678-1234-1234-1234-123456789abc"]
    );
    let blocks = &document.parsed.blocks;
    assert!(blocks.iter().any(|block| matches!(block,
        Block::Properties { props, .. } if props.iter().any(|property| property.0 == "title" && property.1 == "Example")
    )));
    let levels: Vec<_> = blocks
        .iter()
        .filter_map(|block| match block {
            Block::Bullet { level, .. } => Some(*level),
            _ => None,
        })
        .collect();
    assert!(
        levels.windows(2).any(|levels| levels[1] > levels[0]),
        "{blocks:#?}"
    );
    assert!(blocks.iter().any(|block| matches!(block,
        Block::Src { lang, code, .. } if lang == "text" && code.contains("[[Fence/Secret]]")
    )));
    assert!(blocks.iter().any(|block| matches!(block,
        Block::Bullet { inline, .. } if inline.iter().any(|inline| matches!(inline, Inline::Code { text, .. } if text == "[[Inline/Secret]]"))
    )));
}

#[test]
fn loads_only_visible_markdown_in_deterministic_path_order() {
    let fixture = Fixture::new();
    fixture.write("pages/z.md", "- z");
    fixture.write("pages/nested/b.md", "- b");
    fixture.write("pages/a.md", "- a");
    fixture.write("journals/2026_10_06.md", "- journal");
    for path in [
        "pages/.hidden.md",
        "pages/.hidden/visible.md",
        "journals/.hidden.md",
        "pages/ignored.org",
        "pages/ignored.MD",
        "pages/ignored.txt",
        ".hidden-root/note.md",
        "assets/image.MD",
        "stray.txt",
    ] {
        fixture.write(path, [0xff]); // A skipped file must never be read or decoded.
    }
    let first = load_garden(&fixture.0).unwrap();
    let second = load_garden(&fixture.0).unwrap();
    assert_eq!(first, second);
    let paths: Vec<_> = first
        .documents
        .iter()
        .map(|document| document.relative_path.as_path())
        .collect();
    assert_eq!(
        paths,
        [
            "journals/2026_10_06.md",
            "pages/a.md",
            "pages/nested/b.md",
            "pages/z.md"
        ]
        .map(Path::new)
    );
    assert_eq!(first.documents[0].kind, DocumentKind::Journal);
    assert!(
        first.documents[1..]
            .iter()
            .all(|document| document.kind == DocumentKind::Page)
    );
}

#[test]
fn reads_no_page_from_a_file_that_holds_only_whitespace() {
    let fixture = Fixture::new();
    fixture.write("pages/empty.md", "");
    fixture.write("pages/newlines.md", "\n\n");
    fixture.write("pages/spaces.md", "  \n");
    fixture.write("pages/dash.md", "-\n");
    fixture.write("journals/2026_10_06.md", "");
    let garden = load_garden(&fixture.0).unwrap();
    let paths: Vec<_> = garden
        .documents
        .iter()
        .map(|document| document.relative_path.as_path())
        .collect();
    assert_eq!(paths, ["pages/dash.md"].map(Path::new));
}

#[test]
fn accepts_empty_pages_or_journals_but_rejects_unrelated_roots() {
    for name in ["pages", "journals"] {
        let fixture = Fixture::new();
        fs::create_dir(fixture.0.join(name)).unwrap();
        assert!(load_garden(&fixture.0).unwrap().documents.is_empty());
    }
    let fixture = Fixture::new();
    let error = load_garden(&fixture.0).unwrap_err();
    assert_eq!(error.path(), fixture.0);
    assert!(matches!(error, GardenLoadError::InvalidInput { .. }));
}

#[test]
fn identifies_missing_root_file_root_and_file_note_directory() {
    let fixture = Fixture::new();
    let file = fixture.write("file", "text");
    let absent = fixture.0.join("absent");
    for path in [&file, &absent] {
        let error = load_garden(path).unwrap_err();
        assert_eq!(error.path(), path);
        assert!(error.to_string().contains(&path.display().to_string()));
    }
    for name in ["pages", "journals"] {
        let garden = Fixture::new();
        let path = garden.write(name, "not a directory");
        let error = load_garden(&garden.0).unwrap_err();
        assert_eq!(error.path(), path);
    }
}

#[test]
fn invalid_utf8_stops_loading_and_identifies_note() {
    let fixture = Fixture::new();
    fixture.write("pages/a-valid.md", "- valid");
    let invalid = fixture.write("pages/z-invalid.md", [0xff]);
    let error = load_garden(&fixture.0).unwrap_err();
    assert_eq!(error.path(), invalid);
    assert!(
        matches!(error, GardenLoadError::Io { source, .. } if source.kind() == std::io::ErrorKind::InvalidData)
    );
}

#[cfg(unix)]
#[test]
fn rejects_symlink_root_note_directories_and_visible_entries() {
    use std::os::unix::fs::symlink;
    let target = Fixture::new();
    target.write("pages/real.md", "- real");
    let wrapper = Fixture::new();
    let root_link = wrapper.0.join("root");
    symlink(&target.0, &root_link).unwrap();
    assert_eq!(load_garden(&root_link).unwrap_err().path(), root_link);
    let trailing_root = PathBuf::from(format!("{}/", root_link.display()));
    assert_eq!(
        load_garden(&trailing_root).unwrap_err().path(),
        trailing_root
    );
    for name in ["pages", "journals"] {
        let fixture = Fixture::new();
        let path = fixture.0.join(name);
        symlink(target.0.join("pages"), &path).unwrap();
        assert_eq!(load_garden(&fixture.0).unwrap_err().path(), path);
    }
    for (name, destination) in [
        ("linked.md", target.0.join("pages/real.md")),
        ("linked.txt", target.0.join("pages/real.md")),
        ("linked-directory", target.0.join("pages")),
        ("broken.md", target.0.join("missing")),
    ] {
        let fixture = Fixture::new();
        fs::create_dir(fixture.0.join("pages")).unwrap();
        let path = fixture.0.join("pages").join(name);
        symlink(destination, &path).unwrap();
        assert_eq!(load_garden(&fixture.0).unwrap_err().path(), path);
    }
    let fixture = Fixture::new();
    fs::create_dir(fixture.0.join("pages")).unwrap();
    symlink(target.0.join("missing"), fixture.0.join("pages/.hidden")).unwrap();
    assert!(load_garden(&fixture.0).unwrap().documents.is_empty());
}

#[cfg(unix)]
#[test]
fn rejects_visible_special_files_without_attempting_to_read_them() {
    use std::os::unix::net::UnixListener;
    let fixture = Fixture::new();
    fs::create_dir(fixture.0.join("pages")).unwrap();
    let path = fixture.0.join("pages/socket.md");
    let _listener = UnixListener::bind(&path).unwrap();
    let error = load_garden(&fixture.0).unwrap_err();
    assert_eq!(error.path(), path);
    assert!(matches!(
        error,
        GardenLoadError::InvalidInput {
            reason: "special files are unsupported",
            ..
        }
    ));
}

#[cfg(unix)]
#[test]
fn unreadable_markdown_reports_its_path() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let path = fixture.write("pages/unreadable.md", "- private");
    let permissions = fs::metadata(&path).unwrap().permissions();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o0)).unwrap();
    // A privileged test process can bypass file permissions; it cannot exercise this case.
    if fs::read_to_string(&path).is_ok() {
        fs::set_permissions(&path, permissions).unwrap();
        return;
    }
    let result = load_garden(&fixture.0);
    fs::set_permissions(&path, permissions).unwrap();
    let error = result.unwrap_err();
    assert_eq!(error.path(), path);
    assert!(
        matches!(error, GardenLoadError::Io { source, .. } if source.kind() == std::io::ErrorKind::PermissionDenied)
    );
}

fn paths(garden: &Garden) -> Vec<&str> {
    garden
        .documents
        .iter()
        .map(|document| document.relative_path.to_str().unwrap())
        .collect()
}

fn git(root: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(status.status.success(), "git {args:?}: {status:?}");
}

#[test]
fn loads_markdown_from_every_folder_with_the_page_kind_outside_journals() {
    let fixture = Fixture::new();
    fixture.write("pages/a.md", "- a");
    fixture.write("journals/2026_10_28.md", "- day");
    fixture.write("tools-docs/PARAMETERS.md", "- parameters");
    fixture.write("assets/report.md", "- report");
    let garden = load_garden(&fixture.0).unwrap();
    assert_eq!(
        paths(&garden),
        [
            "assets/report.md",
            "journals/2026_10_28.md",
            "pages/a.md",
            "tools-docs/PARAMETERS.md"
        ]
    );
    let kinds: Vec<_> = garden.documents.iter().map(|d| d.kind).collect();
    assert_eq!(
        kinds,
        [
            DocumentKind::Page,
            DocumentKind::Journal,
            DocumentKind::Page,
            DocumentKind::Page
        ]
    );
    let parameters = &garden.documents[3];
    assert!(!parameters.in_note_directory(&NoteFolders::default()));
    assert!(garden.documents[2].in_note_directory(&NoteFolders::default()));
    assert_eq!(
        page_title(parameters, FilenameFormat::TripleLowbar).unwrap(),
        "PARAMETERS"
    );
}

#[test]
fn skips_the_paths_logseq_skips() {
    let fixture = Fixture::new();
    fixture.write("pages/kept.md", "- kept");
    fixture.write("notes/kept.md", "- kept");
    fixture.write("logseq/bakery/kept.md", "- kept");
    for path in [
        ".agents/skill.md",
        "notes/.draft.md",
        "node_modules/package/README.md",
        "notes/node_modules/package/README.md",
        "pages/node_modules/a.md",
        "logseq/bak/pages/a.md",
        "logseq/.recycle/pages/a.md",
        "logseq/version-files/base/pages/a.md",
    ] {
        fixture.write(path, [0xff]); // A skipped file must never be read or decoded.
    }
    let garden = load_garden(&fixture.0).unwrap();
    assert_eq!(
        paths(&garden),
        ["logseq/bakery/kept.md", "notes/kept.md", "pages/kept.md"]
    );
}

#[test]
fn hidden_entries_use_logseqs_prefix_rule_in_every_folder() {
    let fixture = Fixture::new();
    fixture.write(
        "logseq/config.edn",
        r#"{:hidden ["README.md" "../CLAUDE.md" "worktrees" "/pages/secret" "journals/2026_01_01.md"]}"#,
    );
    for path in [
        "README.md",
        "worktrees/one/pages/a.md",
        "pages/secret.md",
        "pages/secrets/b.md",
        "journals/2026_01_01.md",
    ] {
        fixture.write(path, [0xff]);
    }
    fixture.write("CLAUDE.md", "- claude");
    fixture.write("pages/README.md", "- readme");
    fixture.write("journals/2026_01_02.md", "- day");
    let garden = load_garden(&fixture.0).unwrap();
    assert_eq!(
        paths(&garden),
        ["CLAUDE.md", "journals/2026_01_02.md", "pages/README.md"]
    );
}

#[test]
fn git_ignored_files_are_skipped_outside_the_note_directories_only() {
    let fixture = Fixture::new();
    git(&fixture.0, &["init", "--quiet"]);
    fixture.write(".gitignore", "tools\npages/ignored.md\nnotes/ignored.md\n");
    fixture.write("tools/README.md", [0xff]);
    fixture.write("tools/nested/deep.md", [0xff]);
    fixture.write("notes/ignored.md", [0xff]);
    fixture.write("notes/kept.md", "- kept");
    fixture.write("tracked/kept.md", "- tracked");
    fixture.write("pages/draft.md", "- untracked draft");
    fixture.write("pages/ignored.md", "- ignored page");
    git(&fixture.0, &["add", "tracked/kept.md"]);
    let garden = load_garden(&fixture.0).unwrap();
    assert_eq!(
        paths(&garden),
        [
            "notes/kept.md",
            "pages/draft.md",
            "pages/ignored.md",
            "tracked/kept.md"
        ]
    );
}

#[test]
fn without_a_git_work_tree_no_git_filter_applies() {
    let fixture = Fixture::new();
    fixture.write(".gitignore", "tools\n");
    fixture.write("pages/a.md", "- a");
    fixture.write("tools/README.md", "- tool docs");
    let inside_work_tree = std::process::Command::new("git")
        .arg("-C")
        .arg(&fixture.0)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|output| output.status.success());
    if inside_work_tree {
        return; // The temporary folder sits in a repository; the case cannot be set up.
    }
    let garden = load_garden(&fixture.0).unwrap();
    assert_eq!(paths(&garden), ["pages/a.md", "tools/README.md"]);
}

#[cfg(unix)]
#[test]
fn symlinks_and_special_files_outside_the_note_directories_are_skipped() {
    use std::os::unix::fs::symlink;
    use std::os::unix::net::UnixListener;
    let fixture = Fixture::new();
    fixture.write("pages/real.md", "- real");
    fs::create_dir(fixture.0.join("tools")).unwrap();
    symlink(
        fixture.0.join("pages/real.md"),
        fixture.0.join("tools/linked.md"),
    )
    .unwrap();
    symlink(
        fixture.0.join("pages"),
        fixture.0.join("tools/linked-folder"),
    )
    .unwrap();
    symlink(fixture.0.join("missing"), fixture.0.join("broken.md")).unwrap();
    let _listener = UnixListener::bind(fixture.0.join("tools/socket.md")).unwrap();
    let garden = load_garden(&fixture.0).unwrap();
    assert_eq!(paths(&garden), ["pages/real.md"]);
}

#[test]
fn note_directory_pages_win_title_collisions() {
    let fixture = Fixture::new();
    fixture.write("pages/PARAMETERS.md", "- maintained");
    fixture.write("mise-tasks/PARAMETERS.md", "- tool copy");
    fixture.write("mise-tasks/other.md", "- other");
    fixture.write(
        "notes/Renamed.md",
        "title:: other\n- same title as mise-tasks/other.md",
    );
    let mut garden = load_garden(&fixture.0).unwrap();
    let removed = garden.remove_shadowed_documents(&NoteFolders::default(), |document| {
        page_title(document, FilenameFormat::TripleLowbar)
            .ok()
            .map(|title| lookup_key(&title))
    });
    let removed: Vec<_> = removed
        .into_iter()
        .map(|shadowed| (shadowed.path, shadowed.kept))
        .collect();
    // Outside the note folders, the file Logseq reads first by path keeps the title.
    assert_eq!(
        removed,
        [
            (
                PathBuf::from("mise-tasks/PARAMETERS.md"),
                PathBuf::from("pages/PARAMETERS.md")
            ),
            (
                PathBuf::from("notes/Renamed.md"),
                PathBuf::from("mise-tasks/other.md")
            ),
        ]
    );
    assert_eq!(
        paths(&garden),
        ["mise-tasks/other.md", "pages/PARAMETERS.md"]
    );
}

#[test]
fn pages_that_share_a_title_in_the_note_folders_all_stay() {
    let fixture = Fixture::new();
    fixture.write("pages/One.md", "title:: Shared\n- one");
    fixture.write("pages/Two.md", "title:: Shared\n- two");
    fixture.write("tools/Shared.md", "- tool copy");
    let mut garden = load_garden(&fixture.0).unwrap();
    let removed = garden.remove_shadowed_documents(&NoteFolders::default(), |document| {
        page_title(document, FilenameFormat::TripleLowbar)
            .ok()
            .map(|title| lookup_key(&title))
    });
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].path, PathBuf::from("tools/Shared.md"));
    assert_eq!(paths(&garden), ["pages/One.md", "pages/Two.md"]);
}

#[test]
fn timed_loading_matches_loading_and_records_read_then_parse() {
    let fixture = Fixture::new();
    fixture.write("pages/One.md", "- [[Two]]\n");
    fixture.write("pages/Two.md", "- text\n");
    let mut stopwatch = logseq_gardener_sdk::timing::Stopwatch::start();
    let timed = logseq_gardener_sdk::garden::load_garden_timed(&fixture.0, &mut stopwatch).unwrap();
    assert_eq!(timed, load_garden(&fixture.0).unwrap());
    let timings = stopwatch.finish();
    let phases: Vec<_> = timings.phases().iter().map(|time| time.phase).collect();
    assert_eq!(phases, ["read", "parse"]);
    assert_eq!(
        timings.total(),
        timings.get("read").unwrap() + timings.get("parse").unwrap()
    );
}

/// The titles of the garden's pages with the triple-lowbar filename format, by path.
fn titles(garden: &Garden) -> Vec<(&str, String)> {
    garden
        .documents
        .iter()
        .filter(|document| document.kind == DocumentKind::Page)
        .map(|document| {
            (
                document.relative_path.to_str().unwrap(),
                page_title(document, FilenameFormat::TripleLowbar).unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_page_that_names_itself_in_another_spelling_takes_that_spelling() {
    // Each expected title is the one Logseq's file parser gives the page (issue #444).
    let fixture = Fixture::new();
    fixture.write("pages/Solvespace.md", "alias:: [[SolveSpace]]\n\n- CAD\n");
    fixture.write("pages/Foo.md", "- see [[foo]]\n");
    fixture.write("pages/Qux.md", "- [[qux/child]]\n");
    fixture.write("pages/Tagged.md", "tags:: tagged\n\n- x\n");
    fixture.write("pages/Hashtag.md", "- #hashtag\n");
    fixture.write("pages/Other.md", "title:: Chosen\n\n- [[CHOSEN]]\n");
    fixture.write("pages/Todo.md", "- TODO do it\n");
    // A later block's spelling wins; within one block, the first one written.
    fixture.write("pages/Multi.md", "- [[MULTI]]\n- [[multi]]\n");
    fixture.write("pages/Multi2.md", "- [[MULTI2]] [[multi2]]\n");
    // A file read earlier in the page's batch is saved before the page's own file, so the
    // page's own reference wins (issue #2062).
    fixture.write(
        "journals/2024_01_01.md",
        "- [[bar]], [[baz]], [[same]] and [[word]]\n",
    );
    fixture.write("pages/Bar.md", "- [[BAR]]\n");
    fixture.write("pages/Same.md", "- [[Same]]\n");
    // Without a reference to itself, a page keeps the spelling of its file name.
    fixture.write("pages/Baz.md", "- nothing\n");
    fixture.write("pages/Plain.md", "- [[Elsewhere]]\n");
    fixture.write(
        "pages/Word.md",
        "- The text says WORD without a reference\n",
    );
    let garden = load_garden(&fixture.0).unwrap();
    assert_eq!(
        titles(&garden),
        [
            ("pages/Bar.md", "BAR".to_owned()),
            ("pages/Baz.md", "Baz".to_owned()),
            ("pages/Foo.md", "foo".to_owned()),
            ("pages/Hashtag.md", "hashtag".to_owned()),
            ("pages/Multi.md", "multi".to_owned()),
            ("pages/Multi2.md", "MULTI2".to_owned()),
            ("pages/Other.md", "CHOSEN".to_owned()),
            ("pages/Plain.md", "Plain".to_owned()),
            ("pages/Qux.md", "qux".to_owned()),
            ("pages/Same.md", "Same".to_owned()),
            ("pages/Solvespace.md", "SolveSpace".to_owned()),
            ("pages/Tagged.md", "tagged".to_owned()),
            ("pages/Todo.md", "TODO".to_owned()),
            ("pages/Word.md", "Word".to_owned()),
        ]
    );
}

#[test]
fn a_page_with_a_file_is_spelled_by_its_first_load_batch() {
    // The probe garden of issue #2062, which the Logseq 0.10.15 app's `[[` menu showed with
    // these spellings. `logseq/config.edn` is read first, so `p098.md` ends the first batch.
    let fixture = Fixture::new();
    fixture.write("logseq/config.edn", "{}");
    for n in 0..150 {
        fixture.write(&format!("pages/p{n:03}.md"), "- filler\n");
    }
    for (n, source) in [
        // The page's own reference, read after the earlier reference in its batch.
        (1, "- [[bar]]\n"),
        (2, "title:: Bar\n\n- [[BAR]]\n"),
        // A later file in the page's batch spells it over its title.
        (3, "title:: File Probe\n\n- x\n"),
        (4, "- [[file probe]]\n"),
        // An earlier batch saved the page, and a later file in the page's batch writes the
        // saved spelling; without that file, the title stays.
        (5, "- [[dee probe]]\n- [[ctl probe]]\n"),
        (120, "title:: Dee Probe\n\n- x\n"),
        (121, "- [[DEE PROBE]]\n"),
        (122, "title:: Ctl Probe\n\n- x\n"),
        // The page refers to itself and an earlier batch saved it.
        (6, "- [[self probe]]\n"),
        (123, "title:: SELF Probe\n\n- [[Self Probe]]\n"),
        // A file in a later batch keeps the title.
        (10, "title:: Late Probe\n\n- x\n"),
        (130, "- [[late probe]]\n"),
        // An alias with no file of its own: the last file in the batch spells it.
        (11, "alias:: [[ali probe]]\n\n- x\n"),
        (12, "- [[Ali Probe]]\n"),
        // A file read earlier in the page's batch is saved before the title.
        (13, "- [[baz probe]]\n"),
        (14, "title:: Baz Probe\n\n- x\n"),
    ] {
        fixture.write(&format!("pages/p{n:03}.md"), source);
    }
    let garden = load_garden(&fixture.0).unwrap();
    let titles: BTreeMap<&str, String> = titles(&garden).into_iter().collect();
    for (path, title) in [
        ("pages/p002.md", "BAR"),
        ("pages/p003.md", "file probe"),
        ("pages/p120.md", "dee probe"),
        ("pages/p122.md", "Ctl Probe"),
        ("pages/p123.md", "self probe"),
        ("pages/p010.md", "Late Probe"),
        ("pages/p014.md", "Baz Probe"),
    ] {
        assert_eq!(titles[path], title, "{path}");
    }
    let alias = garden
        .documents
        .iter()
        .find(|document| document.relative_path.ends_with("p011.md"))
        .unwrap();
    assert_eq!(alias.title_spellings["ali probe"], "Ali Probe");
}

#[test]
fn reads_notes_from_the_folders_config_names() {
    let fixture = Fixture::new();
    fixture.write(
        "logseq/config.edn",
        r#"{:pages-directory "notes" :journals-directory "daily" :hidden ["/notes/private"]}"#,
    );
    fixture.write("notes/Fruit.md", "- apple\n");
    fixture.write("notes/private.md", "- secret\n");
    fixture.write("daily/2026_01_02.md", "- today\n");
    fixture.write("journals/Notes.md", "- a page now\n");
    let garden = load_garden(&fixture.0).unwrap();
    let found: Vec<_> = garden
        .documents
        .iter()
        .map(|document| (document.relative_path.to_str().unwrap(), document.kind))
        .collect();
    assert_eq!(
        found,
        [
            ("daily/2026_01_02.md", DocumentKind::Journal),
            ("journals/Notes.md", DocumentKind::Page),
            ("notes/Fruit.md", DocumentKind::Page),
        ]
    );
    assert_eq!(
        page_title(&garden.documents[1], FilenameFormat::Legacy).unwrap(),
        "Notes"
    );
}

#[test]
fn a_root_needs_a_configured_folder() {
    let fixture = Fixture::new();
    fixture.write(
        "logseq/config.edn",
        r#"{:pages-directory "notes" :journals-directory "daily"}"#,
    );
    fixture.write("pages/Fruit.md", "- apple\n");
    assert!(matches!(
        load_garden(&fixture.0),
        Err(GardenLoadError::InvalidInput { .. })
    ));
}
