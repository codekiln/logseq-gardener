use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-publish-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn write(&self, name: &str, text: &str) {
        let path = self.0.join("garden").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn publish(&self, output: &Path, extra: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lsg"))
            .args([
                OsStr::new("publish"),
                OsStr::new("--graph"),
                self.0.join("garden").as_os_str(),
                OsStr::new("--output"),
                output.as_os_str(),
            ])
            .args(["--filename-format", "triple-lowbar"])
            .args(extra)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, path: &Path, result: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, result);
            } else {
                result.insert(
                    path.strip_prefix(root).unwrap().to_owned(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}
#[test]
fn cli_publishes_links_assets_and_diagnostics_without_excluded_content_or_source_changes() {
    let f = Fixture::new();
    f.write("pages/Notes___Start.md", "- [[Notes/Other]] [[Notes/Private/Hidden]]\n- {{embed [[Notes/Private/Hidden]]}}\n- ((12345678-1234-1234-1234-123456789abc))\n- ![visible](../assets/shared.png)\n");
    f.write("pages/Notes___Other.md", "- SELECTED_PAGE\n");
    f.write("pages/Extras___Included.md", "- SECOND_INCLUDE\n");
    f.write("pages/Notes___Private___Hidden.md", "- EXCLUDED_PAGE_SENTINEL\n  id:: 12345678-1234-1234-1234-123456789abc\n  - EXCLUDED_BLOCK_SENTINEL\n- ![excluded](../assets/excluded.png)\n");
    f.write("pages/Notes___Draft.md", "- EXCLUDED_DRAFT_SENTINEL\n");
    f.write(
        "pages/Notes___Withheld.md",
        "- WITHHELD_SENTINEL\n  public:: false\n",
    );
    f.write("journals/2026_10_07.md", "- JOURNAL_SENTINEL\n");
    f.write("assets/shared.png", "SELECTED_ASSET_CONTENT");
    f.write("assets/excluded.png", "EXCLUDED_ASSET_SENTINEL");
    let before = files(&f.0.join("garden"));
    let output = f.0.join("site");
    let result = f.publish(
        &output,
        &[
            "--include",
            "Notes",
            "--include",
            "Extras",
            "--include",
            "Notes/Private",
            "--exclude",
            "Notes/Private",
            "--exclude",
            "Notes/Draft",
            "--format",
            "json",
        ],
    );
    assert!(result.status.success(), "{result:?}");
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["format_version"], 1);
    assert_eq!(report["command_path"], serde_json::json!(["publish"]));
    assert_eq!(report["pages"], 3);
    assert_eq!(report["assets"], 1);
    assert_eq!(report["withheld_pages"], 1);
    assert_eq!(report["skipped_journals"], 1);
    assert!(report["diagnostic_count"].as_u64().unwrap() > 0);
    assert_eq!(
        report["index_path"],
        output.join("index.html").to_string_lossy().as_ref()
    );
    assert!(!result.stderr.is_empty());
    let generated = files(&output);
    let index = String::from_utf8_lossy(generated.get(Path::new("index.html")).unwrap());
    assert!(index.contains("Notes/Other") && index.contains("Extras/Included"));
    for text in generated.values().map(|v| String::from_utf8_lossy(v)) {
        for excluded in [
            "EXCLUDED_PAGE_SENTINEL",
            "EXCLUDED_BLOCK_SENTINEL",
            "EXCLUDED_ASSET_SENTINEL",
            "EXCLUDED_DRAFT_SENTINEL",
            "WITHHELD_SENTINEL",
            "JOURNAL_SENTINEL",
        ] {
            assert!(!text.contains(excluded), "{excluded}");
        }
    }
    let start = generated
        .values()
        .find(|v| String::from_utf8_lossy(v).contains("<h1>Notes/Start</h1>"))
        .unwrap();
    let start = String::from_utf8_lossy(start);
    assert!(start.contains("href=\"p-") && start.contains("<img"));
    assert!(generated.values().any(|v| v == b"SELECTED_ASSET_CONTENT"));
    assert_eq!(before, files(&f.0.join("garden")));
    let human = f.publish(&f.0.join("human-site"), &["--include", "Extras"]);
    assert!(human.status.success());
    // The fixture garden has no git history, so the only diagnostic is the missing dates.
    let stderr = String::from_utf8_lossy(&human.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("not in a git repository"), "{stderr}");
    assert!(String::from_utf8_lossy(&human.stdout).contains("Published 1 pages"));
}
#[test]
fn timings_report_every_phase_and_leave_output_and_published_files_unchanged() {
    const PHASES: [&str; 9] = [
        "read", "parse", "index", "plugins", "render", "history", "search", "graph", "write",
    ];
    let f = Fixture::new();
    f.write(
        "pages/Notes___Start.md",
        "- [[Notes/Other]] PRIVATE_TITLE_SENTINEL\n",
    );
    f.write("pages/Notes___Other.md", "- SELECTED_PAGE\n");
    let plain = f.publish(&f.0.join("plain"), &["--include", "Notes", "--search"]);
    let timed = f.publish(
        &f.0.join("timed"),
        &["--include", "Notes", "--search", "--timings"],
    );
    assert!(
        plain.status.success() && timed.status.success(),
        "{timed:?}"
    );
    let replace =
        |output: &Output, site: &str| String::from_utf8_lossy(&output.stdout).replace(site, "SITE");
    assert_eq!(replace(&plain, "plain"), replace(&timed, "timed"));
    assert_eq!(files(&f.0.join("plain")), files(&f.0.join("timed")));
    // Diagnostics come first; the timings line is the last line of stderr.
    let stderr = String::from_utf8_lossy(&timed.stderr);
    assert_eq!(
        stderr.lines().count(),
        String::from_utf8_lossy(&plain.stderr).lines().count() + 1
    );
    let line = stderr.lines().last().unwrap();
    assert!(line.starts_with("Timings in milliseconds: read "), "{line}");
    assert!(line.contains("; total "), "{line}");
    assert!(
        !line.contains("Notes") && !line.contains("SENTINEL"),
        "{line}"
    );
    let json = f.publish(
        &f.0.join("json"),
        &["--include", "Notes", "--timings", "--format", "json"],
    );
    assert!(json.status.success(), "{json:?}");
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    let phases: Vec<&str> = report["timings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|phase| phase["phase"].as_str().unwrap())
        .collect();
    assert_eq!(phases, PHASES);
    let sum: f64 = report["timings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|phase| phase["ms"].as_f64().unwrap())
        .sum();
    assert!((sum - report["total_ms"].as_f64().unwrap()).abs() < 1.0);
    let untimed = f.publish(
        &f.0.join("untimed"),
        &["--include", "Notes", "--format", "json"],
    );
    let untimed: serde_json::Value = serde_json::from_slice(&untimed.stdout).unwrap();
    assert!(untimed.get("timings").is_none() && untimed.get("total_ms").is_none());
}
#[test]
fn errors_have_empty_stdout_and_preserve_fatal_vs_argument_exits() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- visible\n");
    for flag in ["--graph", "--output", "--filename-format"] {
        let result = Command::new(env!("CARGO_BIN_EXE_lsg"))
            .args(["publish", flag])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("help"));
    }
    for extra in [
        vec!["--include", "Notes//Bad"],
        vec!["--exclude", " Notes"],
        vec!["--unknown"],
    ] {
        let result = f.publish(&f.0.join("site"), &extra);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(!f.0.join("site").exists());
    }
    fs::create_dir(f.0.join("existing")).unwrap();
    for (output, expected) in [
        (f.0.join("existing"), "already exists"),
        (f.0.join("garden/site"), "outside the source garden"),
        (f.0.join("missing/site"), "publication failed"),
    ] {
        let result = f.publish(&output, &["--include", "Notes", "--format", "json"]);
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains(expected));
    }
    f.write("pages/duplicate.md", "title:: Notes\n- duplicate\n");
    let result = f.publish(&f.0.join("collision"), &["--include", "Notes"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("ambiguous"));
    assert!(!f.0.join("collision").exists());
    fs::remove_dir_all(f.0.join("garden")).unwrap();
    let result = f.publish(&f.0.join("missing-source"), &[]);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("publication failed"));
}
#[cfg(unix)]
#[test]
fn native_paths_and_controls_are_preserved_for_files_and_escaped_in_reports() {
    #[cfg(target_os = "linux")]
    use std::os::unix::ffi::OsStringExt;
    let f = Fixture::new();
    f.write("pages/Notes.md", "- visible\n");
    #[cfg(target_os = "linux")]
    let output =
        f.0.join(std::ffi::OsString::from_vec(b"site-\xff-\x1b[31m".to_vec()));
    #[cfg(not(target_os = "linux"))]
    let output = f.0.join("site-庭-\x1b[31m");
    let result = f.publish(&output, &["--include", "Notes"]);
    assert!(result.status.success(), "{result:?}");
    assert!(!result.stdout.contains(&27));
    assert!(output.join("index.html").exists());
    #[cfg(target_os = "linux")]
    let json_output =
        f.0.join(std::ffi::OsString::from_vec(b"json-\xff-\x1b[31m".to_vec()));
    #[cfg(not(target_os = "linux"))]
    let json_output = f.0.join("json-庭-\x1b[31m");
    let result = f.publish(&json_output, &["--include", "Notes", "--format", "json"]);
    assert!(result.status.success());
    assert!(!result.stdout.contains(&27));
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        report["output_directory"],
        json_output.to_string_lossy().as_ref()
    );
    let result = f.publish(&output, &["--include", "Notes"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(!result.stderr.contains(&27));
}

#[test]
fn explicit_inputs_legacy_format_and_empty_selection() {
    let f = Fixture::new();
    f.write("pages/Notes%2FStart.md", "- visible\n");
    let graph = f.0.join("garden");
    for args in [
        vec![OsStr::new("publish")],
        vec![
            OsStr::new("publish"),
            OsStr::new("--graph"),
            graph.as_os_str(),
        ],
        vec![
            OsStr::new("publish"),
            OsStr::new("--graph"),
            graph.as_os_str(),
            OsStr::new("--output"),
            f.0.as_os_str(),
        ],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_lsg"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("missing required"));
    }
    let result = f.publish(&f.0.join("empty"), &["--format", "json"]);
    assert!(result.status.success());
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["pages"], 0);
    // The index page, the page list, the shell, outline, references and All pages scripts,
    // the right sidebar's script and styles, the View as slides script, and the graph view's
    // page, script, worker, styles and data file, and the flashcard review's script,
    // styles, deck list and `All` deck, the site manifest lsg-site.json, and the shared
    // lsg-site.css, lsg-theme.js and lsg-all-pages.css.
    assert_eq!(files(&f.0.join("empty")).len(), 22);
    let output = f.0.join("legacy");
    let result = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .arg("publish")
        .arg("--graph")
        .arg(graph)
        .arg("--output")
        .arg(&output)
        .args([
            "--filename-format",
            "legacy",
            "--include",
            "Notes",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["pages"], 1);
    assert!(
        fs::read_to_string(output.join("index.html"))
            .unwrap()
            .contains("Notes/Start")
    );
}

#[cfg(unix)]
#[test]
fn closed_diagnostics_pipe_keeps_success_json() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    let f = Fixture::new();
    f.write("pages/Notes.md", "- [[Missing]]\n");
    let (writer, reader) = UnixStream::pair().unwrap();
    drop(reader);
    let output = f.0.join("site");
    let result = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .arg("publish")
        .arg("--graph")
        .arg(f.0.join("garden"))
        .arg("--output")
        .arg(&output)
        .args([
            "--filename-format",
            "triple-lowbar",
            "--include",
            "Notes",
            "--format",
            "json",
        ])
        .stderr(Stdio::from(OwnedFd::from(writer)))
        .output()
        .unwrap();
    assert!(result.status.success());
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert!(report["diagnostic_count"].as_u64().unwrap() > 0);
}

#[cfg(unix)]
#[test]
fn unicode_control_paths_produce_valid_json_without_terminal_controls() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- visible\n");
    for control in ['\u{7f}', '\u{85}'] {
        let output = f.0.join(format!("site-{control}"));
        let result = f.publish(&output, &["--include", "Notes", "--format", "json"]);
        assert!(result.status.success(), "{result:?}");
        let text = std::str::from_utf8(&result.stdout).unwrap();
        assert!(!text.contains(control));
        let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(
            report["output_directory"],
            output.to_string_lossy().as_ref()
        );
        assert!(output.join("index.html").exists());
    }
}

#[test]
fn selected_media_renders_without_leaking_private_or_excluded_recordings() {
    let f = Fixture::new();
    f.write("pages/Podcast___Episode.md", "- ![Local recording](../assets/song.mp3)\n- ![Remote recording](https://media.example/selected.mp3)\n- ![Artwork](https://media.example/selected.gif)\n- [Plain download](https://media.example/download.mp3)\n- ![Wave recording](../assets/song.wav) ![Ogg recording](../assets/song.ogg)\n");
    f.write("pages/Podcast___Private___Hidden.md", "- EXCLUDED_MEDIA_TEXT\n- ![excluded](../assets/excluded.mp3)\n- ![remote](https://media.example/EXCLUDED_MEDIA_URL.mp3)\n");
    f.write("pages/Podcast___Withheld.md", "public:: false\n- WITHHELD_MEDIA_TEXT\n- ![private](../assets/private.ogg)\n- ![remote](https://media.example/PRIVATE_MEDIA_URL.gif)\n");
    f.write("assets/song.mp3", "SELECTED_MP3");
    f.write("assets/song.wav", "SELECTED_WAV");
    f.write("assets/song.ogg", "SELECTED_OGG");
    f.write("assets/excluded.mp3", "EXCLUDED_MEDIA_FILE");
    f.write("assets/private.ogg", "PRIVATE_MEDIA_FILE");
    let before = files(&f.0.join("garden"));
    let out = f.0.join("site");
    let response = f.publish(
        &out,
        &[
            "--include",
            "Podcast",
            "--exclude",
            "Podcast/Private",
            "--format",
            "json",
        ],
    );
    assert!(response.status.success(), "{:?}", response);
    let report: serde_json::Value = serde_json::from_slice(&response.stdout).unwrap();
    assert_eq!(report["pages"], 1);
    assert_eq!(report["assets"], 3);
    assert_eq!(report["withheld_pages"], 1);
    let generated = files(&out);
    let page = generated
        .iter()
        .find(|(p, _)| {
            p.extension().is_some_and(|e| e == "html")
                && !["index.html", "graph.html"].contains(&p.file_name().unwrap().to_str().unwrap())
        })
        .unwrap()
        .1;
    let html = String::from_utf8_lossy(page);
    assert_eq!(html.matches("<audio controls").count(), 4);
    assert!(html.contains("aria-label=\"Local recording\""));
    assert!(html.contains("<img src=\"https://media.example/selected.gif\" alt=\"Artwork\" title=\"Artwork\" loading=\"lazy\">"));
    assert!(html.contains("<a class=\"external-link\" target=\"_blank\" rel=\"noopener noreferrer\" href=\"https://media.example/download.mp3\">Plain download</a>"));
    assert!(html.contains(" download>Local recording</a>"));
    assert!(html.contains(
        "<a href=\"https://media.example/selected.mp3\">Open recording: Remote recording</a>"
    ));
    for content in generated.values() {
        let content = String::from_utf8_lossy(content);
        for sentinel in [
            "EXCLUDED_MEDIA_TEXT",
            "EXCLUDED_MEDIA_URL",
            "EXCLUDED_MEDIA_FILE",
            "WITHHELD_MEDIA_TEXT",
            "PRIVATE_MEDIA_URL",
            "PRIVATE_MEDIA_FILE",
        ] {
            assert!(!content.contains(sentinel), "{sentinel}");
        }
    }
    assert_eq!(files(&f.0.join("garden")), before);
}

#[test]
fn cli_stylesheet_is_copied_and_invalid_input_fails_without_output() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Visible\n");
    let css = fs::canonicalize(&f.0).unwrap().join("theme.css");
    fs::write(&css, "body { color: purple; }\n").unwrap();
    let output = f.0.join("styled");
    let result = f.publish(
        &output,
        &[
            "--include",
            "Notes",
            "--stylesheet",
            css.to_str().unwrap(),
            "--format",
            "json",
        ],
    );
    assert!(result.status.success(), "{result:?}");
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["pages"], 1);
    assert_eq!(report["assets"], 0);
    assert_eq!(
        fs::read(output.join("custom.css")).unwrap(),
        fs::read(&css).unwrap()
    );
    for (path, contents) in files(&output) {
        if path.extension().is_some_and(|ext| ext == "html") {
            assert!(
                String::from_utf8(contents)
                    .unwrap()
                    .contains("href=\"custom.css\"")
            );
        }
    }
    let failed_output = f.0.join("failed");
    let result = f.publish(
        &failed_output,
        &["--include", "Notes", "--stylesheet", "missing.css"],
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("missing.css"));
    assert!(!failed_output.exists());
    let help = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["publish", "help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--stylesheet PATH"));
}

#[test]
fn cli_homepage_selects_alias_and_rejects_withheld_targets() {
    let f = Fixture::new();
    f.write("pages/Home.md", "alias:: Welcome\n- HOMEPAGE_CONTENT\n");
    f.write("pages/Hidden.md", "public:: false\n- HIDDEN_CONTENT\n");
    let output = f.0.join("site");
    let result = f.publish(&output, &["--include", "Home", "--homepage", "Welcome"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        fs::read_to_string(output.join("index.html"))
            .unwrap()
            .contains("HOMEPAGE_CONTENT")
    );
    assert!(output.join("pages.html").exists());
    let rejected = f.0.join("rejected");
    let result = f.publish(&rejected, &["--include", "Hidden", "--homepage", "Hidden"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(!rejected.exists());
}

#[test]
fn cli_readable_urls_write_page_folders_and_collisions_fail_without_output() {
    let f = Fixture::new();
    f.write("pages/Notes___Q&A.md", "- [[Notes/Other page]]\n");
    f.write("pages/Notes___Other page.md", "- OTHER_PAGE\n");
    let output = f.0.join("site");
    let result = f.publish(
        &output,
        &["--include", "Notes", "--readable-urls", "--format", "json"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["pages"], 2);
    assert_eq!(
        report["index_path"],
        output.join("index.html").to_string_lossy().as_ref()
    );
    let emitted = files(&output);
    let page = String::from_utf8_lossy(&emitted[Path::new("Notes/Q&A/index.html")]);
    assert!(page.contains("<base href=\"../../\">"));
    assert!(page.contains("href=\"Notes/Other%20page/\""));
    assert!(emitted.contains_key(Path::new("Notes/Other page/index.html")));
    assert!(emitted.contains_key(Path::new("Notes/index.html")));
    assert!(
        !emitted
            .keys()
            .any(|path| path.to_string_lossy().starts_with("p-"))
    );

    // Read after `Notes___Q&A.md`, whose reference would otherwise respell this title in
    // Logseq's first load.
    f.write(
        "pages/Other lower.md",
        "title:: notes/other page\n\n- LOWER\n",
    );
    let rejected = f.0.join("rejected");
    let result = f.publish(
        &rejected,
        &[
            "--include",
            "Notes",
            "--include",
            "notes",
            "--readable-urls",
        ],
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(
        stderr.contains("\"Notes/Other page\" and \"notes/other page\""),
        "{stderr}"
    );
    assert!(!rejected.exists());
}

#[test]
fn cli_readable_urls_publish_an_unsafe_title_at_its_digest_file() {
    let f = Fixture::new();
    f.write(
        "pages/Notes___Q___Rename with %2Frename.md",
        "- SPACED_PAGE\n",
    );
    f.write("pages/Notes___Other page.md", "- OTHER_PAGE\n");
    let output = f.0.join("site");
    let result = f.publish(&output, &["--include", "Notes", "--readable-urls"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(
        stderr.contains("page \"Notes/Q/Rename with /rename\" cannot have a readable URL: a segment starts or ends with whitespace; it is published at p-"),
        "{stderr}"
    );
    let emitted = files(&output);
    assert!(emitted.contains_key(Path::new("Notes/Other page/index.html")));
    assert!(emitted.iter().any(|(path, contents)| {
        let name = path.to_string_lossy();
        name.starts_with("p-")
            && name.ends_with(".html")
            && String::from_utf8_lossy(contents).contains("SPACED_PAGE")
    }));
}

#[test]
fn cli_redirect_old_urls_write_digest_redirects_and_a_name_map() {
    let f = Fixture::new();
    f.write(
        "pages/Notes___Other page.md",
        "alias:: Elsewhere\n\n- OTHER_PAGE\n",
    );
    let output = f.0.join("site");
    let result = f.publish(
        &output,
        &[
            "--include",
            "Notes",
            "--readable-urls",
            "--redirect-old-urls",
        ],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let emitted = files(&output);
    assert!(emitted.iter().any(|(path, contents)| {
        let name = path.to_string_lossy();
        name.starts_with("p-")
            && String::from_utf8_lossy(contents)
                .contains("location.replace(\"Notes/Other%20page/\" + location.hash)")
    }));
    let map: serde_json::Value =
        serde_json::from_slice(&emitted[Path::new("lsg-old-urls.json")]).unwrap();
    assert_eq!(map["elsewhere"], "Notes/Other%20page/");
    let index = String::from_utf8_lossy(&emitted[Path::new("index.html")]);
    assert!(index.contains("data-lsg-old-urls"));
}

#[test]
fn cli_redirect_old_urls_redirect_an_alias_that_names_one_page() {
    let f = Fixture::new();
    f.write(
        "pages/Notes___Renamed page.md",
        "alias:: [[notes/Old Name]], [[Shared]], [[Notes/Kept]]\n\n- RENAMED\n",
    );
    f.write("pages/Notes___Kept.md", "- KEPT\n");
    f.write("pages/Notes___Second.md", "alias:: Shared\n\n- SECOND\n");
    f.write(
        "pages/Notes___Hidden.md",
        "public:: false\nalias:: [[Notes/Secret]]\n\n- HIDDEN\n",
    );
    f.write("journals/2026_12_05.md", "alias:: [[Retro]]\n\n- RETRO\n");
    let output = f.0.join("site");
    let result = f.publish(
        &output,
        &[
            "--include",
            "Notes",
            "--readable-urls",
            "--redirect-old-urls",
            "--journals",
        ],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let emitted = files(&output);
    let page = |path: &str| {
        String::from_utf8_lossy(emitted.get(Path::new(path)).unwrap_or_else(|| {
            panic!(
                "{path} missing from {:?}",
                emitted.keys().collect::<Vec<_>>()
            )
        }))
        .into_owned()
    };
    assert!(
        page("Notes/Old Name/index.html")
            .contains("location.replace(\"Notes/Renamed%20page/\" + location.hash)")
    );
    assert!(page("Notes/Kept/index.html").contains("KEPT"));
    assert!(page("Notes/Renamed page/index.html").contains("RENAMED"));
    let retro = page("Retro/index.html");
    assert!(
        !retro.contains("RETRO") && retro.contains("location.replace(") && retro.contains("2026"),
        "{retro}"
    );
    for missing in ["Shared/index.html", "Notes/Secret/index.html"] {
        assert!(!emitted.contains_key(Path::new(missing)), "{missing}");
    }
}

#[test]
fn search_flag_emits_only_opt_in_external_artifacts() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Searchable original text\n");
    let output = f.0.join("search");
    let result = f.publish(&output, &["--include", "Notes", "--search"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let emitted = files(&output);
    let manifests: Vec<_> = emitted
        .keys()
        .filter(|path| path.to_string_lossy().starts_with("lsg-search-manifest"))
        .collect();
    assert_eq!(manifests, [Path::new("lsg-search-manifest.json")]);
    assert!(
        emitted
            .keys()
            .any(|path| path.to_string_lossy().starts_with("lsg-search-engine-"))
    );
    assert!(
        String::from_utf8_lossy(&emitted[Path::new("index.html")]).contains("rel=\"lsg-search\"")
    );
}

#[test]
fn cli_plugin_adds_files_and_invalid_manifests_fail_without_output() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Visible\n");
    let manifest = |api: u8| {
        let folder = f.0.join(format!("player-{api}"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("player.mjs"), "export default {};\n").unwrap();
        let path = folder.join("lsg-plugin.json");
        fs::write(
            &path,
            format!(r#"{{"id":"player","apiVersion":{api},"version":"1","module":"player.mjs","activation":"after-load"}}"#),
        )
        .unwrap();
        path
    };
    let report = |output: &Path, extra: &[&str]| {
        let mut args = vec!["--include", "Notes", "--format", "json"];
        args.extend(extra);
        let result = f.publish(output, &args);
        assert!(result.status.success(), "{result:?}");
        let mut report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        report
            .as_object_mut()
            .unwrap()
            .retain(|key, _| !key.contains("path") && !key.contains("directory"));
        report
    };
    let valid = manifest(1);
    let plain = report(&f.0.join("plain"), &[]);
    let output = f.0.join("with-plugin");
    assert_eq!(
        report(&output, &["--plugin", valid.to_str().unwrap()]),
        plain
    );
    assert!(output.join("plugins/player/player.mjs").is_file());
    let site: serde_json::Value =
        serde_json::from_slice(&fs::read(output.join("lsg-site.json")).unwrap()).unwrap();
    assert_eq!(site["plugins"][0]["module"], "plugins/player/player.mjs");
    assert!(f.0.join("plain/lsg-site.json").is_file());

    let invalid = manifest(2);
    let failed_output = f.0.join("failed");
    let result = f.publish(
        &failed_output,
        &["--include", "Notes", "--plugin", invalid.to_str().unwrap()],
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains(invalid.to_str().unwrap()), "{stderr}");
    assert!(stderr.contains("unsupported apiVersion 2"), "{stderr}");
    assert!(!failed_output.exists());

    let help = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["publish", "help", "section", "plugins"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(help.contains("--plugin PATH"), "{help}");
    assert!(help.contains("plugins/<id>/"), "{help}");
    assert!(
        help.contains("lsg/Ref/Plugin-Host-API (https://codekiln.github.io/logseq-gardener/lsg/Ref/Plugin-Host-API/)"),
        "{help}"
    );
    assert!(
        help.contains("lsg/Ref/Build-Plugin-Protocol (https://codekiln.github.io/logseq-gardener/lsg/Ref/Build-Plugin-Protocol/)"),
        "{help}"
    );
    assert!(help.contains("optional build"), "{help}");
}

#[cfg(unix)]
#[test]
fn cli_failing_build_plugin_exits_one_without_output() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Visible\n");
    let folder = f.0.join("lister");
    fs::create_dir_all(&folder).unwrap();
    let script = folder.join("build.sh");
    fs::write(&script, "#!/bin/sh\ncat > /dev/null\nexit 1\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let manifest = folder.join("lsg-plugin.json");
    fs::write(
        &manifest,
        r#"{"id":"lister","apiVersion":1,"version":"1","build":{"command":["./build.sh"]}}"#,
    )
    .unwrap();
    let output = f.0.join("failed");
    let result = f.publish(
        &output,
        &["--include", "Notes", "--plugin", manifest.to_str().unwrap()],
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("build plugin lister"), "{stderr}");
    assert!(stderr.contains("exit status: 1"), "{stderr}");
    assert!(!output.exists());
}

#[test]
fn cli_first_party_plugins_come_from_config_edn_and_key_errors_fail_without_output() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Visible\n");
    f.write(
        "pages/Notes___Episode.md",
        "logseq-entity:: [[Logseq/Entity/Podcast/Episode]]\n\n- # Pilot\n\t- ![r](https://example.com/pilot.mp3)\n",
    );
    let config = |plugins: &str| {
        f.write(
            "logseq/config.edn",
            &format!("{{:publishing/all-pages-public? true {plugins}}}"),
        );
    };
    let report = |output: &Path| {
        let result = f.publish(output, &["--include", "Notes", "--format", "json"]);
        assert!(result.status.success(), "{result:?}");
        let mut report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        report
            .as_object_mut()
            .unwrap()
            .retain(|key, _| !key.contains("path") && !key.contains("directory"));
        report
    };
    config("");
    let plain = report(&f.0.join("plain"));
    config(":lsg/plugins [:podcast-episode]");
    let output = f.0.join("with-plugin");
    assert_eq!(report(&output), plain, "report fields are unchanged");
    assert!(
        output
            .join("plugins/podcast-episode/podcast-episode.mjs")
            .is_file()
    );
    let site: serde_json::Value =
        serde_json::from_slice(&fs::read(output.join("lsg-site.json")).unwrap()).unwrap();
    assert_eq!(site["plugins"][0]["id"], "podcast-episode");
    assert_eq!(site["plugins"][0]["version"], env!("CARGO_PKG_VERSION"));

    config(":lsg/plugins [:podcast-epsiode]");
    let failed = f.0.join("failed");
    let result = f.publish(&failed, &["--include", "Notes"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    for part in ["logseq/config.edn", ":podcast-epsiode", ":podcast-episode"] {
        assert!(stderr.contains(part), "{part} in {stderr}");
    }
    assert!(!failed.exists());

    config(":lsg/plugins [:podcast-episode]");
    let folder = f.0.join("clash");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("clash.mjs"), "export default {};\n").unwrap();
    let manifest = folder.join("lsg-plugin.json");
    fs::write(
        &manifest,
        r#"{"id":"podcast-episode","apiVersion":1,"version":"1","module":"clash.mjs","activation":"on-demand"}"#,
    )
    .unwrap();
    let result = f.publish(
        &failed,
        &["--include", "Notes", "--plugin", manifest.to_str().unwrap()],
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    for part in [
        "\"podcast-episode\"",
        "logseq/config.edn",
        manifest.to_str().unwrap(),
    ] {
        assert!(stderr.contains(part), "{part} in {stderr}");
    }
    assert!(!failed.exists());

    let help = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["publish", "help", "section", "first-party-plugins"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    for part in [
        ":lsg/plugins [:podcast-episode :sequence-header]",
        ":ableton-set shows",
        ":page-maturity shows",
        ":podcast-episode keeps",
        ":sequence-header shows",
        "lsg/Ref/First-Party-Plugins (https://codekiln.github.io/logseq-gardener/lsg/Ref/First-Party-Plugins/)",
    ] {
        assert!(help.contains(part), "{part} in {help}");
    }
}

#[test]
fn publish_ignores_the_live_view_s_plugin_list() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Scratch: buy pears\n");
    f.write(
        "plugins/scratch-clear/lsg-plugin.json",
        r#"{"id":"scratch-clear","apiVersion":1,"version":"1","module":"clear.mjs","activation":"after-load"}"#,
    );
    f.write("plugins/scratch-clear/clear.mjs", "export default {};\n");
    f.write(
        "logseq/config.edn",
        r#"{:publishing/all-pages-public? true :lsg/live-plugins ["plugins/scratch-clear/lsg-plugin.json"]}"#,
    );
    let output = f.0.join("site");
    let result = f.publish(&output, &["--include", "Notes"]);
    assert!(result.status.success(), "{result:?}");
    assert!(!output.join("plugins").exists());
    let site = fs::read_to_string(output.join("lsg-site.json")).unwrap();
    assert!(!site.contains("scratch-clear"), "{site}");
}

#[test]
fn publish_help_limitations_describe_journal_skipping_accurately() {
    let help = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["publish", "help", "section", "limitations"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(
        !help.contains("Journals are skipped pending configured date identities"),
        "{help}"
    );
    assert!(help.contains("Without --journals"), "{help}");
}

#[test]
fn reports_count_reference_only_pages_apart_from_pages() {
    let fixture = Fixture::new();
    fixture.write("logseq/config.edn", "{:publishing/all-pages-public? true}");
    fixture.write("pages/Start.md", "- [[Deno Deploy]] and #company\n");
    let human = fixture.0.join("human");
    let output = fixture.publish(&human, &["--include", "Start"]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.starts_with("Published 1 pages, 0 journals, 2 reference-only pages and 0 assets;"),
        "{stdout}"
    );
    let json = fixture.0.join("json");
    let output = fixture.publish(&json, &["--include", "Start", "--format", "json"]);
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["reference_only_pages"], 2);
    assert_eq!(report["pages"], 1);
}

#[test]
fn include_all_publishes_every_page_and_journal_less_exclusions_and_withheld_pages() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- NOTES_SENTINEL\n");
    f.write("pages/Projects___Alpha.md", "- ALPHA_SENTINEL\n");
    f.write(
        "pages/Solvespace.md",
        "alias:: [[SolveSpace]]\n\n- SOLVESPACE_SENTINEL\n",
    );
    f.write("journals/2026_11_08.md", "- JOURNAL_SENTINEL\n");
    let report = |output: &Path, extra: &[&str]| -> serde_json::Value {
        let result = f.publish(output, &[extra, &["--format", "json"]].concat());
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        serde_json::from_slice(&result.stdout).unwrap()
    };

    let all = f.0.join("all");
    let whole = report(&all, &["--include-all", "--journals"]);
    assert_eq!(
        (whole["pages"].as_u64(), whole["journals"].as_u64()),
        (Some(3), Some(1))
    );
    let site = String::from_utf8(fs::read(all.join("lsg-site.json")).unwrap()).unwrap();
    assert!(site.contains("\"SolveSpace\""), "{site}");

    let excluded = f.0.join("excluded");
    let less = report(
        &excluded,
        &["--include-all", "--journals", "--exclude", "Projects"],
    );
    assert_eq!(
        (less["pages"].as_u64(), less["journals"].as_u64()),
        (Some(2), Some(1))
    );
    let published = files(&excluded);
    let text = |needle: &str| {
        published
            .values()
            .any(|bytes| String::from_utf8_lossy(bytes).contains(needle))
    };
    assert!(!text("ALPHA_SENTINEL"));
    assert!(text("NOTES_SENTINEL") && text("SOLVESPACE_SENTINEL") && text("JOURNAL_SENTINEL"));

    let redundant = report(
        &f.0.join("redundant"),
        &["--include-all", "--journals", "--include", "Notes"],
    );
    assert_eq!(redundant["pages"], whole["pages"]);

    let invalid = f.0.join("invalid");
    let result = f.publish(&invalid, &["--include-all", "--include", "My//AI"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("invalid namespace in include"));
    assert!(!invalid.exists());

    f.write("pages/Secret.md", "public:: false\n\n- PRIVATE_SENTINEL\n");
    let private = f.0.join("private");
    let withheld = report(&private, &["--include-all", "--journals"]);
    assert_eq!(withheld["withheld_pages"], 1);
    assert_eq!(withheld["pages"], whole["pages"]);
    assert!(
        files(&private)
            .values()
            .all(|bytes| !String::from_utf8_lossy(bytes).contains("PRIVATE_SENTINEL"))
    );
}

#[test]
fn include_all_leaves_journals_to_the_journals_flag() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- NOTES_SENTINEL\n");
    f.write("journals/2026_11_08.md", "- JOURNAL_SENTINEL\n");
    let result = f.publish(&f.0.join("site"), &["--include-all", "--format", "json"]);
    assert!(result.status.success());
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["pages"], 1);
    assert_eq!(report["journals"], 0);
    assert_eq!(report["skipped_journals"], 1);
}

#[test]
fn include_tag_publishes_the_pages_that_carry_the_tag() {
    let f = Fixture::new();
    f.write(
        "pages/lsg___Example.md",
        "alias:: Sample\n\n- TAG_SENTINEL\n",
    );
    f.write(
        "pages/Foods___Apple.md",
        "tags:: [[lsg/Example]]\n\n- APPLE_SENTINEL\n",
    );
    f.write(
        "pages/Recipes___Pie.md",
        "tags:: sample\n\n- PIE_SENTINEL\n",
    );
    f.write("pages/Notes.md", "- NOTES_SENTINEL\n");
    let site = f.0.join("site");
    let result = f.publish(
        &site,
        &[
            "--include-tag",
            "LSG/example",
            "--exclude",
            "Recipes",
            "--format",
            "json",
        ],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["pages"], 1);
    let published = files(&site);
    let text = |needle: &str| {
        published
            .values()
            .any(|bytes| String::from_utf8_lossy(bytes).contains(needle))
    };
    assert!(text("APPLE_SENTINEL"));
    assert!(!text("PIE_SENTINEL") && !text("NOTES_SENTINEL") && !text("TAG_SENTINEL"));

    let aliased = f.0.join("aliased");
    let result = f.publish(&aliased, &["--include-tag", "Sample", "--format", "json"]);
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["pages"], 2, "Foods/Apple and Recipes/Pie");

    let invalid = f.0.join("invalid");
    let result = f.publish(&invalid, &["--include-tag", "lsg//Example"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("invalid tag in include-tag selector at index 0")
    );
    assert!(!invalid.exists());
}

fn icon_png(side: u32) -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
    bytes.extend(b"IHDR");
    bytes.extend(side.to_be_bytes());
    bytes.extend(side.to_be_bytes());
    bytes.resize(2_000, 0);
    bytes
}

#[test]
fn cli_install_key_writes_the_manifest_and_key_errors_fail_without_output() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Visible\n");
    let icon = f.0.join("garden/assets/app-icon.png");
    fs::create_dir_all(icon.parent().unwrap()).unwrap();
    fs::write(&icon, icon_png(512)).unwrap();
    let config = |install: &str| {
        f.write(
            "logseq/config.edn",
            &format!("{{:publishing/all-pages-public? true {install}}}"),
        );
    };
    config(
        r#":lsg/install {:name "Ghost in the Patch" :short-name "GitP" :icon "assets/app-icon.png"}"#,
    );
    let output = f.0.join("installable");
    let result = f.publish(&output, &["--include", "Notes", "--format", "json"]);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        fs::read(output.join("lsg-icon.png")).unwrap(),
        fs::read(&icon).unwrap()
    );
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(output.join("lsg.webmanifest")).unwrap()).unwrap();
    assert_eq!(manifest["short_name"], "GitP");
    assert!(output.join("lsg-install.js").is_file());
    let page = fs::read_to_string(output.join("index.html"))
        .or_else(|_| fs::read_to_string(output.join("pages.html")))
        .unwrap();
    assert!(page.contains("<link rel=\"manifest\" href=\"lsg.webmanifest\">"));

    for (install, parts) in [
        (
            r#":lsg/install {:name "Notes" :shortname "N" :icon "assets/app-icon.png"}"#,
            vec![":shortname", ":name, :short-name, :icon"],
        ),
        (
            r#":lsg/install {:name "Logseq Gardener Documentation" :icon "assets/app-icon.png"}"#,
            vec![":short-name of at most 12 characters"],
        ),
        (
            r#":lsg/install {:name "Notes" :icon "assets/missing.png"}"#,
            vec!["assets/missing.png", "does not exist"],
        ),
    ] {
        config(install);
        let failed = f.0.join("failed");
        let result = f.publish(&failed, &["--include", "Notes"]);
        assert_eq!(result.status.code(), Some(1), "{install}");
        assert!(result.stdout.is_empty(), "{install}");
        let stderr = String::from_utf8_lossy(&result.stderr);
        for part in ["logseq/config.edn", ":lsg/install"]
            .into_iter()
            .chain(parts)
        {
            assert!(stderr.contains(part), "{part} in {stderr}");
        }
        assert!(!failed.exists(), "{install}");
    }
}

#[test]
fn publish_help_describes_the_install_key_and_names_its_reference_page() {
    let help = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["publish", "help", "section", "installable-sites"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    for part in [
        ":lsg/install {:name \"Ghost in the Patch\" :short-name \"GitP\" :icon \"assets/app-icon.png\"}",
        "lsg.webmanifest",
        "no service worker",
        "lsg/Ref/Install-Options (https://codekiln.github.io/logseq-gardener/lsg/Ref/Install-Options/)",
    ] {
        assert!(help.contains(part), "{part} in {help}");
    }
}

#[test]
fn publish_help_describes_the_favicon_key_and_names_its_reference_page() {
    let help = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["publish", "help", "section", "favicons"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    for part in [
        ":lsg/favicon {:svg \"assets/favicon.svg\"",
        "favicon.ico, lsg-favicon.png, lsg-favicon.svg and lsg-apple-touch-icon.png",
        "lsg/Ref/Favicon-Options (https://codekiln.github.io/logseq-gardener/lsg/Ref/Favicon-Options/)",
    ] {
        assert!(help.contains(part), "{part} in {help}");
    }
}

#[test]
fn cli_favicon_key_copies_the_icons_and_key_errors_fail_without_output() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Visible\n");
    f.write(
        "assets/favicon.svg",
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
    );
    let config = |favicon: &str| {
        f.write(
            "logseq/config.edn",
            &format!("{{:publishing/all-pages-public? true {favicon}}}"),
        );
    };
    config(r#":lsg/favicon {:svg "assets/favicon.svg"}"#);
    let output = f.0.join("with-favicon");
    let result = f.publish(&output, &["--include", "Notes"]);
    assert!(result.status.success(), "{result:?}");
    assert!(output.join("lsg-favicon.svg").is_file());
    let page = fs::read_to_string(output.join("index.html"))
        .or_else(|_| fs::read_to_string(output.join("pages.html")))
        .unwrap();
    assert!(page.contains("<link rel=\"icon\" type=\"image/svg+xml\" href=\"lsg-favicon.svg\">"));
    config(r#":lsg/favicon {:icon "assets/favicon.svg"}"#);
    let failed = f.0.join("failed");
    let result = f.publish(&failed, &["--include", "Notes"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    for part in ["logseq/config.edn", ":lsg/favicon", ":icon"] {
        assert!(stderr.contains(part), "{part} in {stderr}");
    }
    assert!(!failed.exists());
}

#[test]
fn cli_offline_key_writes_the_worker_and_key_errors_fail_without_output() {
    let f = Fixture::new();
    f.write("pages/Notes.md", "- Visible\n");
    let config = |offline: &str| {
        f.write(
            "logseq/config.edn",
            &format!("{{:publishing/all-pages-public? true {offline}}}"),
        );
    };
    config(":lsg/offline true");
    let output = f.0.join("offline");
    let result = f.publish(&output, &["--include", "Notes", "--format", "json"]);
    assert!(result.status.success(), "{result:?}");
    assert!(output.join("lsg-sw.js").is_file() && output.join("lsg-offline.js").is_file());
    let page = fs::read_to_string(output.join("index.html"))
        .or_else(|_| fs::read_to_string(output.join("pages.html")))
        .unwrap();
    assert!(page.contains("<script defer src=\"lsg-offline.js\"></script>"));
    assert!(page.contains("data-lsg-offline-save hidden>Save pages for offline reading</button>"));

    for (offline, problem) in [
        (
            r#":lsg/offline "yes""#,
            r#"must be true or false, not "yes""#,
        ),
        (
            ":default-home {:lsg/offline true}",
            "cannot sit inside :default-home",
        ),
    ] {
        config(offline);
        let failed = f.0.join("failed");
        let result = f.publish(&failed, &["--include", "Notes"]);
        assert_eq!(result.status.code(), Some(1), "{offline}");
        assert!(result.stdout.is_empty(), "{offline}");
        let stderr = String::from_utf8_lossy(&result.stderr);
        for part in ["logseq/config.edn", ":lsg/offline", problem] {
            assert!(stderr.contains(part), "{part} in {stderr}");
        }
        assert!(!failed.exists(), "{offline}");
    }
}

#[test]
fn publish_help_describes_the_offline_key_and_names_its_reference_page() {
    let help = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["publish", "help", "section", "offline-reading"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    for part in [
        ":lsg/offline true",
        "lsg-sw.js",
        "Nothing is registered or stored until a reader chooses Save",
        ":lsg/offline false",
        "lsg/Ref/Offline-Options (https://codekiln.github.io/logseq-gardener/lsg/Ref/Offline-Options/)",
    ] {
        assert!(help.contains(part), "{part} in {help}");
    }
}
