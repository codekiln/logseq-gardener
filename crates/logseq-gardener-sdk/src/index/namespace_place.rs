//! Where a page sits in its namespace: its parent and the pages one level under it, as
//! Logseq 0.10.15's Hierarchy section places a page, for a picker that walks the namespace.

use std::path::PathBuf;

use super::{GardenIndex, PageId};
use crate::namespaces::RowFilter;
use crate::page_names::{lookup_key, namespace_parent};

/// A page in a namespace answer and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacedPage {
    /// The page's full name as Logseq shows it, such as `Fruit/Apple`.
    pub name: String,
    /// The page's file, or the file Logseq would create for it, relative to the garden root.
    pub path: PathBuf,
    /// Whether the file exists.
    pub exists: bool,
}

/// A page one level under the namespace, and how many pages are below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacedChild {
    pub page: PlacedPage,
    pub under: usize,
}

/// A page, its namespace parent and the pages one level under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamespacePlace {
    pub page: PlacedPage,
    /// `None` for a page with no `/` in its name.
    pub parent: Option<PlacedPage>,
    /// In the order the Hierarchy lists them, by name, ignoring letter case.
    pub children: Vec<PlacedChild>,
}

impl GardenIndex {
    /// The place of the page `name` in its namespace, ignoring letter case. A page whose
    /// first namespaced alias places it in a namespace, as Logseq's `get-relation` takes
    /// it, is answered by that alias's place. `None` for a journal and for a name the
    /// garden does not know.
    pub fn namespace_place(&self, name: &str) -> Option<NamespacePlace> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let tree = self.namespace_tree(name);
        match self.page_id(name) {
            PageId::Journal(_) => return None,
            PageId::Document(path) => {
                if self.documents.get(&path)?.journal.is_some() {
                    return None;
                }
            }
            PageId::Name(key) | PageId::Ambiguous(key) => {
                if tree.pages.is_empty() && !self.has_page_without_file(&key) {
                    return None;
                }
            }
        }
        // The Hierarchy's subject is the page itself, or its first namespaced alias.
        let subject = self
            .namespaces
            .hierarchy(name, RowFilter::All)
            .map(|hierarchy| hierarchy.subject)
            .filter(|subject| lookup_key(subject) != lookup_key(name));
        let page = self.placed(name);
        let (place_name, tree) = match subject {
            Some(alias) => {
                let tree = self.namespace_tree(&alias);
                (alias, tree)
            }
            None => (page.name.clone(), tree),
        };
        let parent = namespace_parent(&place_name).map(|parent| self.placed(parent));
        let mut children: Vec<PlacedChild> = Vec::new();
        for row in &tree.pages {
            if row.depth == 0 {
                let page = match &row.path {
                    Some(path) => PlacedPage {
                        name: row.name.clone(),
                        path: path.clone(),
                        exists: true,
                    },
                    None => match self.new_page_path(&row.name) {
                        Some(path) => PlacedPage {
                            name: row.name.clone(),
                            path,
                            exists: false,
                        },
                        None => continue,
                    },
                };
                children.push(PlacedChild { page, under: 0 });
            } else if let Some(last) = children.last_mut() {
                last.under += 1;
            }
        }
        Some(NamespacePlace {
            page,
            parent,
            children,
        })
    }

    /// A page by name: its title and file when it has one, or else the spelling of its
    /// first reference and the file Logseq would create.
    fn placed(&self, name: &str) -> PlacedPage {
        if let PageId::Document(path) = self.page_id(name) {
            let title = self
                .documents
                .get(&path)
                .and_then(|document| document.title.clone())
                .unwrap_or_else(|| name.to_owned());
            return PlacedPage {
                name: title,
                path,
                exists: true,
            };
        }
        let name = self.written_spelling(name);
        PlacedPage {
            path: self.new_page_path(&name).unwrap_or_default(),
            name,
            exists: false,
        }
    }

    /// How the garden first writes a page name that has no file: as a link writes it, or
    /// as the namespace prefix of a longer name, or as given.
    fn written_spelling(&self, name: &str) -> String {
        let key = lookup_key(name);
        if let Some(spelling) = self
            .page_links
            .get(&key)
            .and_then(|writers| self.link_spelling(&key, writers))
        {
            return spelling;
        }
        let depth = name.split('/').count();
        self.namespaces
            .descendants_of(name, RowFilter::All)
            .into_iter()
            .chain(
                self.namespace_tree(name)
                    .pages
                    .into_iter()
                    .map(|page| crate::namespaces::Row {
                        name: page.name,
                        stored: false,
                    }),
            )
            .map(|row| {
                row.name
                    .split('/')
                    .take(depth)
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .find(|prefix| lookup_key(prefix) == key)
            .unwrap_or_else(|| name.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    struct Garden(PathBuf);

    impl Garden {
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            let root = std::env::temp_dir()
                .join(format!("lsg-namespace-place-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let config = ("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
            for (path, text) in files.iter().chain([&config]) {
                let path = root.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            }
            Self(root)
        }

        fn load(&self) -> GardenIndex {
            GardenIndex::load(&self.0).unwrap()
        }
    }

    impl Drop for Garden {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn names(pages: &[PlacedChild]) -> Vec<(&str, bool, usize)> {
        pages
            .iter()
            .map(|child| (child.page.name.as_str(), child.page.exists, child.under))
            .collect()
    }

    #[test]
    fn a_namespace_with_no_file_lists_its_linked_children() {
        let garden = Garden::new(
            "no-file",
            &[(
                "pages/Notes.md",
                "- [[Fruit/Citrus/Lemon]] and [[Fruit/Citrus/Lime]]\n",
            )],
        );
        let index = garden.load();
        let place = index.namespace_place("fruit/citrus").unwrap();
        assert_eq!(place.page.name, "Fruit/Citrus");
        assert!(!place.page.exists);
        assert_eq!(place.parent.unwrap().name, "Fruit");
        assert_eq!(
            names(&place.children),
            [
                ("Fruit/Citrus/Lemon", false, 0),
                ("Fruit/Citrus/Lime", false, 0)
            ]
        );
        assert!(!garden.0.join("pages/Fruit___Citrus.md").exists());
    }

    #[test]
    fn a_page_with_a_file_names_its_parent_and_counts_below_each_child() {
        let garden = Garden::new(
            "with-file",
            &[
                ("pages/Fruit.md", "- food\n"),
                ("pages/Fruit___Apple.md", "- red\n"),
                ("pages/Fruit___Apple___Gala.md", "- sweet\n"),
                ("pages/Fruit___Apple___Gala___Royal.md", "- sweeter\n"),
                ("pages/Fruit___Pear.md", "- green\n"),
            ],
        );
        let index = garden.load();
        let place = index.namespace_place("FRUIT").unwrap();
        assert_eq!(place.page.name, "Fruit");
        assert_eq!(place.parent, None);
        assert_eq!(
            names(&place.children),
            [("Fruit/Apple", true, 2), ("Fruit/Pear", true, 0)]
        );
        let apple = index.namespace_place("fruit/apple").unwrap();
        assert_eq!(apple.page.name, "Fruit/Apple");
        let parent = apple.parent.unwrap();
        assert_eq!((parent.name.as_str(), parent.exists), ("Fruit", true));
    }

    #[test]
    fn a_page_takes_the_place_of_its_first_namespaced_alias() {
        let garden = Garden::new(
            "alias",
            &[(
                "pages/AGI.md",
                "alias:: General AI, AI/General/Intelligence\n\n- x\n",
            )],
        );
        let index = garden.load();
        let place = index.namespace_place("AGI").unwrap();
        assert_eq!(place.page.name, "AGI");
        assert_eq!(place.parent.unwrap().name, "AI/General");
    }

    #[test]
    fn a_journal_and_an_unknown_name_have_no_place() {
        let garden = Garden::new(
            "journal",
            &[
                ("journals/2026_01_02.md", "- [[Fruit/Apple]]\n"),
                ("pages/Plain.md", "- alone\n"),
            ],
        );
        let index = garden.load();
        assert_eq!(index.namespace_place("Jan 2nd, 2026"), None);
        assert_eq!(index.namespace_place("Nobody Wrote This"), None);
        let plain = index.namespace_place("plain").unwrap();
        assert_eq!((plain.parent, plain.children.len()), (None, 0));
    }
}
