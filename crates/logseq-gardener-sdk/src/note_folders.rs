//! The folders that hold a garden's pages and journals, as `logseq/config.edn` names them.
//!
//! Logseq 0.10.15 reads `:pages-directory` and `:journals-directory` and falls back to
//! `pages` and `journals`
//! ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L319-L329)).
//!
//! ```
//! use logseq_gardener_sdk::note_folders::NoteFolders;
//! use std::path::Path;
//!
//! let (folders, _) = NoteFolders::parse(r#"{:journals-directory "daily"}"#);
//! assert_eq!(folders.journals(), Path::new("daily"));
//! assert!(folders.is_journal(Path::new("daily/2026_01_02.md")));
//! assert!(folders.holds(Path::new("pages/Fruit.md")));
//! ```

use std::path::{Component, Path, PathBuf};

use crate::garden_config::{self, Form};

/// Logseq's pages folder when `:pages-directory` is unset.
pub const DEFAULT_PAGES_DIRECTORY: &str = "pages";
/// Logseq's journals folder when `:journals-directory` is unset.
pub const DEFAULT_JOURNALS_DIRECTORY: &str = "journals";

const PAGES_KEY: &str = ":pages-directory";
const JOURNALS_KEY: &str = ":journals-directory";

/// The pages folder and the journals folder, relative to the garden root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteFolders {
    pages: PathBuf,
    journals: PathBuf,
}

impl Default for NoteFolders {
    fn default() -> Self {
        Self {
            pages: PathBuf::from(DEFAULT_PAGES_DIRECTORY),
            journals: PathBuf::from(DEFAULT_JOURNALS_DIRECTORY),
        }
    }
}

impl NoteFolders {
    /// The folders a garden's `logseq/config.edn` names. A garden without the file, or with
    /// one that cannot be read or parsed, gets the defaults; the settings readers report a
    /// config that cannot be read.
    pub fn read(root: impl AsRef<Path>) -> (Self, Vec<String>) {
        match garden_config::read_text(root.as_ref()) {
            Ok(Some(text)) => Self::parse(&text),
            _ => (Self::default(), Vec::new()),
        }
    }

    /// The folders `config.edn` text names, with a diagnostic for each value that does not
    /// name a folder inside the garden.
    pub fn parse(text: &str) -> (Self, Vec<String>) {
        let mut folders = Self::default();
        let mut diagnostics = Vec::new();
        let Ok(pairs) = garden_config::top_level(text) else {
            return (folders, diagnostics);
        };
        for (key, value) in pairs {
            let Form::Atom(key) = key else {
                continue;
            };
            let (target, default) = match key.as_str() {
                PAGES_KEY => (&mut folders.pages, DEFAULT_PAGES_DIRECTORY),
                JOURNALS_KEY => (&mut folders.journals, DEFAULT_JOURNALS_DIRECTORY),
                _ => continue,
            };
            match value {
                Form::Str(value) => match folder(&value) {
                    Some(path) => *target = path,
                    None => {
                        *target = PathBuf::from(default);
                        diagnostics.push(format!(
                            "Folder setting {key} {value:?} does not name a folder inside the garden; using {default:?}"
                        ));
                    }
                },
                _ => {
                    *target = PathBuf::from(default);
                    diagnostics.push(format!(
                        "Folder setting {key} is not a string; using {default:?}"
                    ));
                }
            }
        }
        (folders, diagnostics)
    }

    /// The folder that holds the garden's pages, such as `pages`.
    pub fn pages(&self) -> &Path {
        &self.pages
    }

    /// The folder that holds the garden's journals, such as `journals`.
    pub fn journals(&self) -> &Path {
        &self.journals
    }

    /// Both folders, the pages folder first, each once.
    pub fn iter(&self) -> impl Iterator<Item = &Path> {
        let journals = (self.journals != self.pages).then_some(self.journals.as_path());
        std::iter::once(self.pages.as_path()).chain(journals)
    }

    /// Whether a path relative to the garden root is beneath the journals folder.
    pub fn is_journal(&self, path: &Path) -> bool {
        beneath(path, &self.journals)
    }

    /// Whether a path relative to the garden root is beneath either folder.
    pub fn holds(&self, path: &Path) -> bool {
        self.iter().any(|folder| beneath(path, folder))
    }

    /// The path of a file directly in the pages folder.
    pub fn page_file(&self, file_name: &str) -> PathBuf {
        self.pages.join(file_name)
    }

    /// The path of a file directly in the journals folder.
    pub fn journal_file(&self, file_name: &str) -> PathBuf {
        self.journals.join(file_name)
    }
}

/// Whether `path` is strictly beneath `folder`, comparing whole components.
fn beneath(path: &Path, folder: &Path) -> bool {
    path != folder && path.starts_with(folder)
}

/// A setting's value as a folder relative to the root: segments separated by `/`, an
/// optional trailing `/`, no `\\`, and no segment empty, `.`, `..` or hidden. `None` for
/// anything else.
fn folder(value: &str) -> Option<PathBuf> {
    let value = value.strip_suffix('/').unwrap_or(value);
    if value.is_empty() || value.starts_with('/') || value.contains('\\') {
        return None;
    }
    let mut path = PathBuf::new();
    for segment in value.split('/') {
        if segment.is_empty() || segment.starts_with('.') {
            return None;
        }
        path.push(segment);
    }
    path.components()
        .all(|component| matches!(component, Component::Normal(_)))
        .then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_keys_and_drops_a_trailing_slash() {
        let (folders, diagnostics) =
            NoteFolders::parse(r#"{:pages-directory "notes" :journals-directory "daily/"}"#);
        assert_eq!(folders.pages(), Path::new("notes"));
        assert_eq!(folders.journals(), Path::new("daily"));
        assert!(diagnostics.is_empty());
    }

    #[test]
    fn defaults_without_keys_or_a_config() {
        assert_eq!(NoteFolders::parse("{}").0, NoteFolders::default());
        assert_eq!(NoteFolders::parse("not edn {").0, NoteFolders::default());
        let root = std::env::temp_dir().join("lsg-note-folders-missing-root");
        assert_eq!(NoteFolders::read(root).0, NoteFolders::default());
    }

    #[test]
    fn nested_folders() {
        let (folders, _) = NoteFolders::parse(r#"{:pages-directory "notes/pages"}"#);
        assert_eq!(folders.pages(), Path::new("notes/pages"));
        assert!(folders.holds(Path::new("notes/pages/Fruit.md")));
        assert!(!folders.holds(Path::new("notes/Fruit.md")));
    }

    #[test]
    fn refuses_values_that_name_no_folder_inside_the_garden() {
        for value in [
            r#""../elsewhere""#,
            r#""/abs""#,
            r#""""#,
            r#"".hidden""#,
            r#""a//b""#,
            r#""./daily""#,
            ":daily",
        ] {
            let (folders, diagnostics) =
                NoteFolders::parse(&format!("{{:journals-directory {value}}}"));
            assert_eq!(folders.journals(), Path::new("journals"), "{value}");
            assert_eq!(diagnostics.len(), 1, "{value}");
            assert!(diagnostics[0].contains(":journals-directory"), "{value}");
        }
    }

    #[test]
    fn matches_whole_components() {
        let folders = NoteFolders::default();
        assert!(folders.is_journal(Path::new("journals/2026_01_02.md")));
        assert!(!folders.is_journal(Path::new("journals-old/2026_01_02.md")));
        assert!(!folders.is_journal(Path::new("journals")));
        assert!(folders.holds(Path::new("pages/a/b.md")));
    }

    #[test]
    fn one_folder_for_both() {
        let (folders, _) =
            NoteFolders::parse(r#"{:pages-directory "notes" :journals-directory "notes"}"#);
        assert_eq!(folders.iter().count(), 1);
        assert!(folders.is_journal(Path::new("notes/2026_01_02.md")));
    }
}
