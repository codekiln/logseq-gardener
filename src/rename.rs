//! `lsg rename`: rename a page and every link to it, on disk.
//!
//! The command plans the rename with [`GardenIndex::rename_page`], the plan `lsg lsp` answers
//! `textDocument/rename` with, and carries it out with [`RenamePlan::apply`].

use std::path::{Path, PathBuf};

use logseq_gardener_sdk::index::{CONFIG_PATH, GardenIndex, PageId, RenamePlan};
use serde_json::json;

use crate::cli::{Failure, Format, Response};
use crate::output;

/// What to rename and where.
pub struct Request {
    pub old: String,
    pub new: String,
    pub graph: Option<PathBuf>,
    pub dry_run: bool,
}

fn failure(message: String, code: u8) -> Failure {
    Failure {
        message,
        code,
        diagnostics: String::new(),
    }
}

/// The nearest folder at or above `start` that holds `logseq/config.edn`.
fn find_garden(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|folder| folder.join(CONFIG_PATH).is_file())
        .map(Path::to_path_buf)
}

fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn run(request: Request, format: Format) -> Result<Response, Failure> {
    let root = match request.graph {
        Some(graph) => graph,
        None => {
            let here = std::env::current_dir().map_err(|error| {
                failure(format!("cannot read the working directory: {error}"), 1)
            })?;
            find_garden(&here).ok_or_else(|| {
                failure(
                    format!(
                        "no logseq/config.edn at or above {}; pass --graph PATH; use 'lsg rename help'",
                        here.display()
                    ),
                    2,
                )
            })?
        }
    };
    let index = GardenIndex::load(&root).map_err(|error| {
        failure(
            format!("cannot read the garden: {error}; use 'lsg rename help'"),
            1,
        )
    })?;
    let page = index.page_id(&request.old);
    if let PageId::Name(key) = &page
        && !index.has_page_without_file(key)
    {
        return Err(failure(
            format!(
                "no page title, alias or page link matches {:?}; check the spelling",
                request.old
            ),
            1,
        ));
    }
    let plan = index
        .rename_page(&page, &request.new)
        .map_err(|refusal| failure(format!("cannot rename {:?}: {refusal}", request.old), 1))?;
    if !request.dry_run {
        plan.apply(&root)
            .map_err(|error| failure(format!("the rename stopped: {error}"), 1))?;
    }
    Ok(report(
        &request.old,
        &request.new,
        request.dry_run,
        &root,
        &plan,
        format,
    ))
}

fn report(
    old: &str,
    new: &str,
    dry_run: bool,
    root: &Path,
    plan: &RenamePlan,
    format: Format,
) -> Response {
    match format {
        Format::Human => {
            let stdout: String = plan
                .documents
                .iter()
                .map(|document| {
                    let path = slashes(&document.path);
                    if document.delete {
                        format!("{path} (deleted)\n")
                    } else if document.moves.is_empty() {
                        format!("{path}\n")
                    } else {
                        format!("{path} -> {}\n", slashes(document.new_path()))
                    }
                })
                .collect();
            let verb = if dry_run { "would change" } else { "changed" };
            let stderr = if plan.is_empty() {
                format!("Renaming {old:?} to {new:?} changes no file.\n")
            } else {
                format!(
                    "Renaming {old:?} to {new:?} {verb} {} files in {}: {} renamed, {} deleted.{}\n",
                    plan.documents.len(),
                    root.display(),
                    plan.renamed_file_count(),
                    plan.deleted_file_count(),
                    if dry_run { " Nothing was written." } else { "" }
                )
            };
            Response {
                stdout: output::clean(&stdout),
                stderr: output::clean(&stderr),
                code: 0,
            }
        }
        Format::Json => {
            let files: Vec<_> = plan
                .documents
                .iter()
                .map(|document| {
                    json!({
                        "path": slashes(&document.path),
                        "new_path": (!document.delete).then(|| slashes(document.new_path())),
                        "replacements": document.replacements.len(),
                        "renamed": !document.moves.is_empty(),
                        "deleted": document.delete,
                    })
                })
                .collect();
            let pages: Vec<_> = plan
                .pages
                .iter()
                .map(|page| json!({"path": slashes(&page.path), "from": page.from, "to": page.to}))
                .collect();
            let merges: Vec<_> = plan
                .merges
                .iter()
                .map(|merge| {
                    json!({"path": slashes(&merge.path), "from": merge.from,
                        "into_path": slashes(&merge.into_path), "into": merge.into})
                })
                .collect();
            Response {
                stdout: output::json_document(&json!({
                    "format_version": 1,
                    "command_path": ["rename"],
                    "from": old,
                    "to": new,
                    "graph": root.to_string_lossy(),
                    "dry_run": dry_run,
                    "files": files,
                    "pages": pages,
                    "merges": merges,
                })),
                stderr: String::new(),
                code: 0,
            }
        }
    }
}
