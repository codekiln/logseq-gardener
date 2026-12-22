//! `lsg fmt`: align the tables of Logseq pages on disk, or check that they are aligned.
//!
//! The command applies the SDK's page formatter, the same one `lsg lsp` answers
//! `textDocument/formatting` with.

use std::path::{Path, PathBuf};

use logseq_gardener_sdk::format::{apply, changes};
use logseq_gardener_sdk::index::{CONFIG_PATH, GardenIndex};
use serde_json::json;

use crate::cli::{Failure, Format, Response};
use crate::output;

/// What to format, and whether to only check.
pub struct Request {
    pub files: Vec<PathBuf>,
    pub check: bool,
}

fn failure(message: String, code: u8) -> Failure {
    Failure {
        message,
        code,
        diagnostics: String::new(),
    }
}

fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// The files to format, as given or as `lsg lsp` reads them, each with the spelling to print.
fn targets(files: Vec<PathBuf>) -> Result<Vec<(PathBuf, String)>, Failure> {
    if !files.is_empty() {
        return Ok(files
            .into_iter()
            .map(|path| {
                let shown = slashes(&path);
                (path, shown)
            })
            .collect());
    }
    let here = std::env::current_dir()
        .map_err(|error| failure(format!("cannot read the working directory: {error}"), 1))?;
    let root = here
        .ancestors()
        .find(|folder| folder.join(CONFIG_PATH).is_file())
        .ok_or_else(|| {
            failure(
                format!(
                    "no logseq/config.edn at or above {}; name the files to format; use 'lsg fmt help'",
                    here.display()
                ),
                2,
            )
        })?;
    let index = GardenIndex::load(root).map_err(|error| {
        failure(
            format!("cannot read the garden: {error}; use 'lsg fmt help'"),
            1,
        )
    })?;
    let relative_root = here.strip_prefix(root).unwrap_or(Path::new(""));
    Ok(index
        .documents()
        .map(|document| {
            let relative = &document.document.relative_path;
            let shown = relative
                .strip_prefix(relative_root)
                .map_or_else(|_| slashes(&root.join(relative)), slashes);
            (root.join(relative), shown)
        })
        .collect())
}

pub fn run(request: Request, format: Format) -> Result<Response, Failure> {
    let mut changed = Vec::new();
    let mut unaligned = Vec::new();
    for (path, shown) in targets(request.files)? {
        let source = std::fs::read_to_string(&path)
            .map_err(|error| failure(format!("cannot read {shown}: {error}"), 1))?;
        let found = changes(&source);
        if found.is_empty() {
            continue;
        }
        if request.check {
            for change in &found {
                unaligned.push((shown.clone(), change.lines.start + 1));
            }
        } else {
            let edits: Vec<_> = found.into_iter().flat_map(|c| c.edits).collect();
            std::fs::write(&path, apply(&source, &edits))
                .map_err(|error| failure(format!("cannot write {shown}: {error}"), 1))?;
        }
        changed.push(shown);
    }
    let stdout = match format {
        Format::Human if request.check => unaligned
            .iter()
            .map(|(path, line)| format!("{path}:{line}: table not aligned\n"))
            .collect(),
        Format::Human => changed.iter().map(|path| format!("{path}\n")).collect(),
        Format::Json => output::json_document(&json!({
            "format_version": 1,
            "command_path": ["fmt"],
            "check": request.check,
            "files": changed,
            "tables": unaligned
                .iter()
                .map(|(path, line)| json!({"path": path, "line": line}))
                .collect::<Vec<_>>(),
        })),
    };
    let found = unaligned.len();
    let stderr = match (request.check, format) {
        (true, Format::Human) if found > 0 => format!(
            "{found} {} not aligned; run 'lsg fmt' to align\n",
            if found == 1 { "table is" } else { "tables are" }
        ),
        _ => String::new(),
    };
    Ok(Response {
        stdout: output::clean(&stdout),
        stderr,
        code: u8::from(request.check && found > 0),
    })
}
