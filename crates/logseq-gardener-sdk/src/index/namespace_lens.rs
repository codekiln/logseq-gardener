//! The pages under the page a document holds, which a code lens on the document's first line
//! counts and lists, as Logseq lists them in the Hierarchy section at the bottom of the page.

use std::path::{Path, PathBuf};

use super::GardenIndex;

/// The pages under a page, in the order its hover's Hierarchy lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamespaceLens {
    /// The page's title, such as `Fruit`.
    pub name: String,
    pub pages: Vec<LensPage>,
}

/// A page under the namespace and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LensPage {
    /// The page's full name, such as `Fruit/Apple`.
    pub name: String,
    /// The page's file, or the file Logseq would create for it, relative to the garden root.
    pub path: PathBuf,
    /// Whether the file exists.
    pub exists: bool,
}

impl GardenIndex {
    /// The pages under the page the document at `path` holds, as its hover's Hierarchy lists
    /// them under the garden's `:lsg/hierarchy-rows`. `None` for a journal, a document with
    /// no title, and a page with nothing under it.
    pub fn namespace_lens(&self, path: &Path) -> Option<NamespaceLens> {
        let document = self.document(path)?;
        if document.journal.is_some() {
            return None;
        }
        let name = document.title.clone()?;
        let pages: Vec<LensPage> = self
            .hierarchy_rows(&name)
            .into_iter()
            .filter_map(|row| match row.path {
                Some(path) => Some(LensPage {
                    name: row.name,
                    path,
                    exists: true,
                }),
                None => Some(LensPage {
                    path: self.new_page_path(&row.name)?,
                    name: row.name,
                    exists: false,
                }),
            })
            .collect();
        (!pages.is_empty()).then_some(NamespaceLens { name, pages })
    }
}
