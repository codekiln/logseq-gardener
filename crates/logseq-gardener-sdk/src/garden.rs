//! Read Markdown sources without interpreting Logseq graph identities.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::ast::{Block, Projection};
use crate::block_ids;
use crate::first_load::FirstLoad;
use crate::garden_config;
use crate::note_folders::NoteFolders;
use crate::property_names::valid_property_name;
use crate::timing::Stopwatch;
use crate::title_spellings;

/// A read-only collection of Markdown documents, sorted by relative path.
#[derive(Debug, Clone, PartialEq)]
pub struct Garden {
    /// Visible Markdown documents from every folder of the garden that Logseq reads.
    pub documents: Vec<GardenDocument>,
    /// Where each file falls in the Logseq app's first load, which spells a page no file
    /// holds.
    pub first_load: FirstLoad,
}

/// Original source and syntax for a single garden file.
#[derive(Debug, Clone, PartialEq)]
pub struct GardenDocument {
    /// Location relative to the root supplied to [`load_garden`].
    pub relative_path: PathBuf,
    /// Journal beneath the journals folder, page anywhere else.
    pub kind: DocumentKind,
    /// Exact UTF-8 text read from disk, including whitespace and line endings.
    pub source: String,
    /// Parsed Markdown blocks and parser-extracted page and block references.
    /// References are unresolved syntax, not logical graph identities.
    pub parsed: Projection,
    /// The spelling Logseq gives the page's title, by the [`lookup_key`] of the title that
    /// the file name or `title::` property gives, when the page refers to itself in another
    /// spelling. [`load_garden`] fills it for both filename formats, and
    /// [`page_title`] uses it; empty for a journal and for a page that keeps its title.
    ///
    /// It also holds, by lookup key, the spelling Logseq gives each name in the file's `alias::`
    /// value that is no page's title, when a file writes that name in another case.
    /// [`page_alias_spellings`] uses it.
    ///
    /// [`lookup_key`]: crate::page_names::lookup_key
    /// [`page_title`]: crate::page_titles::page_title
    /// [`page_alias_spellings`]: crate::page_names::page_alias_spellings
    pub title_spellings: BTreeMap<String, String>,
}

/// Classification by source directory, without filename or date interpretation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    /// Source outside the journals folder, usually beneath the pages folder.
    Page,
    /// Source beneath the journals folder that `:journals-directory` names, `journals/` by
    /// default.
    Journal,
}

/// A failed load; no partial garden is returned.
#[derive(Debug)]
pub enum GardenLoadError {
    /// A filesystem or UTF-8 read failed.
    Io {
        /// Path of the failed operation.
        path: PathBuf,
        /// Underlying filesystem or decoding error.
        source: io::Error,
    },
    /// The input does not satisfy the supported garden layout.
    InvalidInput {
        /// Path that failed validation.
        path: PathBuf,
        /// Explanation of the unsupported input.
        reason: &'static str,
    },
}

impl GardenLoadError {
    /// Path of the input or operation that stopped loading.
    pub fn path(&self) -> &Path {
        match self {
            Self::Io { path, .. } | Self::InvalidInput { path, .. } => path,
        }
    }
}

impl fmt::Display for GardenLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::InvalidInput { path, reason } => write!(f, "{}: {reason}", path.display()),
        }
    }
}

impl Error for GardenLoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::InvalidInput { .. } => None,
        }
    }
}

fn io_error(path: &Path, source: io::Error) -> GardenLoadError {
    GardenLoadError::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn invalid(path: &Path, reason: &'static str) -> GardenLoadError {
    GardenLoadError::InvalidInput {
        path: path.to_path_buf(),
        reason,
    }
}

fn require_directory(path: &Path, metadata: &fs::Metadata) -> Result<(), GardenLoadError> {
    if metadata.file_type().is_symlink() {
        Err(invalid(path, "symlinks are unsupported"))
    } else if !metadata.is_dir() {
        Err(invalid(path, "expected a directory"))
    } else {
        Ok(())
    }
}

/// Load visible lowercase `.md` files from every folder of the garden, as Logseq does.
///
/// The note folders are the folders `:pages-directory` and `:journals-directory` in
/// `logseq/config.edn` name, `pages/` and `journals/` by default ([`NoteFolders`]).
/// The root must be a directory containing one of them; an absent counterpart and
/// empty note directories are allowed. A file beneath the journals folder has the
/// journal kind and every other file the page kind. The walk skips the
/// paths Logseq skips: any segment starting with `.`, any `node_modules` segment,
/// and `logseq/bak/`, `logseq/.recycle/` and `logseq/version-files/`. It then skips
/// files that an entry of `:hidden` in `logseq/config.edn` hides, with Logseq's
/// prefix rule, in every folder. Outside the note folders it also skips files
/// git ignores when the root is in a git work tree, so a local build loads what a
/// fresh checkout holds, and it skips symlinks and special files without following
/// them. Beneath the note directories, visible symlinks and special files stop
/// loading with a path-bearing error. Unreadable inputs and invalid UTF-8 stop
/// loading too. Ordinary non-Markdown files are ignored. No source files are written.
///
/// When blocks share an `id::`, the block Logseq reads first keeps it, and the others
/// lose their id properties, as in Logseq's file parser. Logseq reads journals first,
/// from the last path to the first, then files whose path holds `contents.`, then every
/// other file by path.
///
/// The result preserves raw parser output without deriving names from paths,
/// resolving links or aliases, or determining publication visibility; see
/// [`Garden::remove_shadowed_documents`] for title collisions across folders.
/// Markdown parsing is permissive, not strict input validation. Filesystem reads
/// form a local snapshot; concurrent filesystem changes and symlink ancestors of the
/// supplied root are outside this reader's guarantees.
pub fn load_garden(root: impl AsRef<Path>) -> Result<Garden, GardenLoadError> {
    load_garden_timed(root, &mut Stopwatch::start())
}

/// Load like [`load_garden`], adding the time spent finding and reading files to the `read`
/// phase of `stopwatch` and the time spent parsing them to its `parse` phase.
pub fn load_garden_timed(
    root: impl AsRef<Path>,
    stopwatch: &mut Stopwatch,
) -> Result<Garden, GardenLoadError> {
    let root = root.as_ref();
    // Remove trailing separators so metadata cannot follow a final symlink as a directory.
    let metadata_path: PathBuf = root.components().collect();
    let metadata = fs::symlink_metadata(&metadata_path).map_err(|error| io_error(root, error))?;
    require_directory(root, &metadata)?;
    let folders = NoteFolders::read(root).0;
    let mut found_directory = false;
    for name in folders.iter() {
        let path = root.join(name);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(io_error(&path, error)),
        };
        require_directory(&path, &metadata)?;
        found_directory = true;
    }
    if !found_directory {
        return Err(invalid(root, "expected a pages or journals directory"));
    }
    let hidden = garden_config::hidden_patterns(root);
    let first_load = FirstLoad::read(root, &hidden);
    let walk = Walk {
        root,
        hidden,
        checkout: Checkout::read(root, &folders),
        folders: &folders,
        notes: true,
    };
    let mut files = Vec::new();
    walk.directory(root, "", &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut documents = Vec::with_capacity(files.len());
    for (relative_path, kind) in files {
        let path = root.join(&relative_path);
        let source = fs::read_to_string(&path).map_err(|error| io_error(&path, error))?;
        stopwatch.lap("read");
        // Logseq's file parser reads no page from a file that holds only whitespace.
        if source.trim().is_empty() {
            continue;
        }
        let parsed = parse_document(&source);
        stopwatch.lap("parse");
        documents.push(GardenDocument {
            relative_path,
            kind,
            source,
            parsed,
            title_spellings: BTreeMap::new(),
        });
    }
    stopwatch.lap("read");
    block_ids::keep_each_block_id_once(&mut documents);
    title_spellings::spell_titles_as_logseq(&mut documents, &first_load);
    stopwatch.lap("parse");
    Ok(Garden {
        documents,
        first_load,
    })
}

impl GardenDocument {
    /// Whether the source sits beneath the pages folder or the journals folder, the
    /// folders that hold the pages the author maintains.
    pub fn in_note_directory(&self, folders: &NoteFolders) -> bool {
        folders.holds(&self.relative_path)
    }
}

/// A document that [`Garden::remove_shadowed_documents`] removed, and the document that
/// keeps its page name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShadowedDocument {
    /// The removed document's location relative to the garden root.
    pub path: PathBuf,
    /// The location of the document that keeps the page name.
    pub kept: PathBuf,
}

impl Garden {
    /// Remove each document outside the note folders whose page name another document
    /// keeps, and return what was removed.
    ///
    /// A document beneath the pages or journals folder keeps its name, because it is the
    /// page the author maintains. Among documents outside them that share a name, the one
    /// Logseq reads first keeps it, as Logseq 0.10.15 skips each later file whose page title
    /// it has already read (`parse-files-and-create-default-files-inner!` in
    /// `src/main/frontend/handler/repo.cljs`). Documents beneath the note folders that share
    /// a name all stay, so callers can report the collision.
    ///
    /// `name` gives a document's lookup key, such as [`crate::page_names::lookup_key`]
    /// of its title, or `None` when it has none. Callers report the removed paths.
    pub fn remove_shadowed_documents(
        &mut self,
        folders: &NoteFolders,
        mut name: impl FnMut(&GardenDocument) -> Option<String>,
    ) -> Vec<ShadowedDocument> {
        let names: Vec<_> = self.documents.iter().map(&mut name).collect();
        let mut keepers: HashMap<&String, usize> = HashMap::new();
        for index in block_ids::parse_order(&self.documents) {
            let Some(name) = &names[index] else {
                continue;
            };
            let keeper = keepers.entry(name).or_insert(index);
            if self.documents[index].in_note_directory(folders)
                && !self.documents[*keeper].in_note_directory(folders)
            {
                *keeper = index;
            }
        }
        let kept: Vec<Option<PathBuf>> = names
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let keeper = *keepers.get(name.as_ref()?)?;
                (keeper != index && !self.documents[index].in_note_directory(folders))
                    .then(|| self.documents[keeper].relative_path.clone())
            })
            .collect();
        let mut removed = Vec::new();
        let mut kept = kept.into_iter();
        self.documents
            .retain(|document| match kept.next().flatten() {
                Some(kept) => {
                    removed.push(ShadowedDocument {
                        path: document.relative_path.clone(),
                        kept,
                    });
                    false
                }
                None => true,
            });
        removed
    }
}

/// The Markdown files outside the note folders that [`load_garden`] reads, as paths relative
/// to `root`, sorted: each `.md` file Logseq reads from the graph folder, apart from those a
/// fresh checkout of the garden's repository would not hold.
///
/// Logseq 0.10.15 reads every Markdown file beneath the graph folder except dot-paths,
/// `node_modules`, its own backup folders and `:hidden` entries (`get-files` in
/// `deps/common/src/logseq/common/graph.cljs` and `remove-hidden-files` in
/// `src/main/frontend/handler/repo.cljs`), so its pages and `[[` menu include these files.
pub fn outside_note_files(
    root: impl AsRef<Path>,
    folders: &NoteFolders,
) -> Result<Vec<PathBuf>, GardenLoadError> {
    let root = root.as_ref();
    let walk = Walk {
        root,
        hidden: garden_config::hidden_patterns(root),
        checkout: Checkout::read(root, folders),
        folders,
        notes: false,
    };
    let mut files = Vec::new();
    walk.directory(root, "", &mut files)?;
    let mut paths: Vec<PathBuf> = files.into_iter().map(|(path, _)| path).collect();
    paths.sort();
    Ok(paths)
}

/// Folders Logseq keeps its own backups and history in.
const LOGSEQ_INTERNAL: [&str; 3] = ["logseq/bak", "logseq/.recycle", "logseq/version-files"];

/// Files a fresh checkout of the garden's repository would hold, outside the note folders.
struct Checkout {
    files: HashSet<String>,
    /// Every folder that holds a listed file, so the walk can skip the rest unread.
    folders: HashSet<String>,
}

impl Checkout {
    /// List tracked and untracked, not ignored, Markdown files outside the note folders
    /// with one `git ls-files` call. `None` when the root is not in a git work tree or git
    /// cannot run: then no git filter applies.
    fn read(root: &Path, folders: &NoteFolders) -> Option<Self> {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args([
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
                "--",
                "*.md",
            ])
            .args(folders.iter().map(|folder| {
                format!(
                    ":(exclude,literal){}/",
                    folder.to_string_lossy().replace('\\', "/")
                )
            }))
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let mut files = HashSet::new();
        let mut folders = HashSet::new();
        for path in output.stdout.split(|byte| *byte == 0) {
            let Ok(path) = std::str::from_utf8(path) else {
                continue;
            };
            if path.is_empty() {
                continue;
            }
            let mut folder = path;
            while let Some((parent, _)) = folder.rsplit_once('/') {
                if !folders.insert(parent.to_owned()) {
                    break;
                }
                folder = parent;
            }
            files.insert(path.to_owned());
        }
        Some(Self { files, folders })
    }
}

/// Logseq's `hidden?`: with a leading `/` on both, the path starts with an entry of `:hidden`.
/// `relative` is a path from the garden root with `/` separators; a folder ends with `/`.
pub(crate) fn hidden_path(patterns: &[String], relative: &str) -> bool {
    let path = format!("/{relative}");
    patterns.iter().any(|pattern| {
        if pattern.starts_with('/') {
            path.starts_with(pattern.as_str())
        } else {
            path.strip_prefix('/')
                .is_some_and(|rest| rest.starts_with(pattern.as_str()))
        }
    })
}

struct Walk<'a> {
    root: &'a Path,
    hidden: Vec<String>,
    checkout: Option<Checkout>,
    folders: &'a NoteFolders,
    /// Whether to read the note folders.
    notes: bool,
}

impl Walk<'_> {
    fn hidden(&self, relative: &str) -> bool {
        hidden_path(&self.hidden, relative)
    }

    fn directory(
        &self,
        directory: &Path,
        relative: &str,
        files: &mut Vec<(PathBuf, DocumentKind)>,
    ) -> Result<(), GardenLoadError> {
        let entries = fs::read_dir(directory).map_err(|error| io_error(directory, error))?;
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| io_error(directory, error))?;
            let name = entry.file_name();
            if !name.as_encoded_bytes().starts_with(b".") && name != "node_modules" {
                names.push(name);
            }
        }
        names.sort();
        for name in names {
            let path = directory.join(&name);
            let child = match name.to_str() {
                Some(name) if relative.is_empty() => name.to_owned(),
                Some(name) => format!("{relative}/{name}"),
                // Git and `:hidden` name paths as UTF-8; such a path matches neither.
                None => format!("{relative}/\u{fffd}"),
            };
            let child_path = Path::new(&child);
            let in_notes = self.folders.holds(child_path);
            let metadata = fs::symlink_metadata(&path).map_err(|error| io_error(&path, error))?;
            let file_type = metadata.file_type();
            if file_type.is_dir() {
                // A note folder, and a folder that holds one, such as `notes` for
                // `notes/pages`, escape the git filter, so it cannot skip a note folder.
                let keep = in_notes || self.folders.iter().any(|f| f.starts_with(child_path));
                if (!self.notes && (in_notes || self.folders.iter().any(|f| f == child_path)))
                    || LOGSEQ_INTERNAL.contains(&child.as_str())
                    // Every file beneath the folder starts with `/<folder>/`.
                    || self.hidden(&format!("{child}/"))
                    || (!keep
                        && self
                            .checkout
                            .as_ref()
                            .is_some_and(|checkout| !checkout.folders.contains(&child)))
                {
                    continue;
                }
                self.directory(&path, &child, files)?;
            } else if file_type.is_file() {
                if path.extension().is_none_or(|extension| extension != "md")
                    || (in_notes && !self.notes)
                    || self.hidden(&child)
                    || (!in_notes
                        && self
                            .checkout
                            .as_ref()
                            .is_some_and(|checkout| !checkout.files.contains(&child)))
                {
                    continue;
                }
                let kind = if self.folders.is_journal(child_path) {
                    DocumentKind::Journal
                } else {
                    DocumentKind::Page
                };
                // All entries descend from root; stripping is lexical, not filesystem resolution.
                let relative_path = path
                    .strip_prefix(self.root)
                    .expect("entry beneath root")
                    .to_path_buf();
                files.push((relative_path, kind));
            } else if in_notes {
                let reason = if file_type.is_symlink() {
                    "symlinks are unsupported"
                } else {
                    "special files are unsupported"
                };
                return Err(invalid(&path, reason));
            }
            // Symlinks and special files elsewhere belong to tooling; they are skipped unread.
        }
        Ok(())
    }
}

/// Parse a page's Markdown into Logseq's blocks.
///
/// Logseq starts a block at every heading, so a heading line written without a bullet,
/// such as `# [[Filed]]` after a bulleted block, is a block of its own rather than more
/// text of the bullet above. The parser reports such a line as a heading; this turns it
/// into a bullet at the same level.
///
/// Logseq also drops each property whose name it rejects, such as `` `status `` in a block
/// that starts with the code `` `status:: [[Done]]` ``
/// ([`crate::property_names::valid_property_name`]). The properties block stays, with the
/// properties Logseq keeps, so the outline keeps its shape.
pub fn parse_document(source: &str) -> Projection {
    let mut parsed = lsdoc::parse_to_projection(source);
    for block in &mut parsed.blocks {
        if let Block::Properties { props, .. } = block {
            props.retain(|prop| valid_property_name(&prop.0));
        }
        if let Block::Heading {
            level,
            size,
            inline,
            marker,
            priority,
            htags,
            span,
        } = block
        {
            *block = Block::Bullet {
                level: *level,
                size: *size,
                inline: std::mem::take(inline),
                marker: marker.take(),
                priority: priority.take(),
                htags: std::mem::take(htags),
                span: span.take(),
            };
        }
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::Outline;

    #[test]
    fn unbulleted_heading_starts_a_block() {
        let parsed = parse_document("- bulleted [[A]]\n# [[Filed]]\n\t- child\n- next\n");
        let outline = Outline::from_blocks(&parsed.blocks);
        let shape: Vec<_> = outline
            .blocks
            .iter()
            .map(|b| (b.depth, b.heading, b.id.to_string()))
            .collect();
        assert_eq!(
            shape,
            [
                (1, None, "1".to_owned()),
                (1, Some(1), "2".to_owned()),
                (2, None, "2.1".to_owned()),
                (1, None, "3".to_owned()),
            ]
        );
    }

    #[test]
    fn drops_the_properties_logseq_rejects() {
        let parsed =
            parse_document("- `status:: [[Done]]` marks a finished task.\n  kind:: note\n");
        let props: Vec<_> = parsed
            .blocks
            .iter()
            .filter_map(|block| match block {
                Block::Properties { props, .. } => Some(props),
                _ => None,
            })
            .flatten()
            .map(|prop| prop.0.as_str())
            .collect();
        assert_eq!(props, ["kind"]);
    }

    #[test]
    fn headings_inside_quotes_stay_text() {
        let parsed = parse_document("- a\n  > # quoted\n");
        let bullets = parsed
            .blocks
            .iter()
            .filter(|b| matches!(b, Block::Bullet { .. }))
            .count();
        assert_eq!(bullets, 1);
    }
}
