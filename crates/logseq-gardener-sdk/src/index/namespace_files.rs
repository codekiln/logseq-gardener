//! The files of a page and of every page under it, which an editor searches when a reader
//! searches the text of one namespace. Logseq 0.10.15 has no such search; the pages counted
//! are the ones its Hierarchy section lists.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{GardenIndex, PageId};

/// Where a namespace search starts: a page's name, or the page a document holds.
#[derive(Clone, Copy, Debug)]
pub enum NamespaceStart<'a> {
    Name(&'a str),
    Document(&'a Path),
}

/// The files to search for one namespace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamespaceFiles {
    /// The namespace's name, as its page's title spells it, or as it was written.
    pub name: String,
    /// The namespace page's own file, when it has one, then the file of each page under it,
    /// in the order of the Hierarchy, each once, relative to the garden root.
    pub paths: Vec<PathBuf>,
}

impl GardenIndex {
    /// Find the page `start` names or holds, go `up` levels above it, and list that
    /// namespace's files. An alias answers for the page it names. `None` for a journal, a document with no title, or an
    /// empty name.
    pub fn namespace_files(&self, start: NamespaceStart<'_>, up: usize) -> Option<NamespaceFiles> {
        let title = match start {
            NamespaceStart::Document(path) => self.page_title(path)?,
            NamespaceStart::Name(name) => {
                let name = name.trim().trim_matches('/').trim();
                if name.is_empty() {
                    return None;
                }
                match self.page_id(name) {
                    PageId::Document(path) => self.page_title(&path)?,
                    PageId::Journal(_) => return None,
                    PageId::Name(_) | PageId::Ambiguous(_) => name.to_owned(),
                }
            }
        };
        let parts: Vec<&str> = title.split('/').collect();
        let keep = parts.len().saturating_sub(up).max(1);
        let name = parts[..keep].join("/");
        let own = match self.page_id(&name) {
            PageId::Document(path) => Some(path.to_path_buf()),
            _ => None,
        };
        let tree = self.namespace_tree(&name);
        let mut seen = BTreeSet::new();
        let paths = own
            .into_iter()
            .chain(tree.pages.into_iter().filter_map(|page| page.path))
            .filter(|path| seen.insert(path.clone()))
            .collect();
        Some(NamespaceFiles {
            name: tree.name,
            paths,
        })
    }

    /// The title of the page the document at `path` holds; `None` for a journal or a
    /// document with no title.
    fn page_title(&self, path: &Path) -> Option<String> {
        let document = self.document(path)?;
        if document.journal.is_some() {
            return None;
        }
        document.title.clone()
    }
}
