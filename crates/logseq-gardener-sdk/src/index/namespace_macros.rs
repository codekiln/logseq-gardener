//! What a `{{namespace …}}` macro lists: the tree of pages under a namespace, as Logseq
//! 0.10.15 draws it in place of the macro.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::queries::named_macro_at;
use super::{GardenIndex, IndexedDocument, PageId, Reference, SourceRange};
use crate::namespaces::{Row, RowFilter};
use crate::page_names::lookup_key;

/// A `{{namespace …}}` macro in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceMacro {
    /// From the first `{` to the last `}`.
    pub range: SourceRange,
    /// The namespace the macro names, without the brackets of a link.
    pub name: String,
}

/// One page under a namespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespacePage {
    /// The page's full name, such as `Fruit/Apple`.
    pub name: String,
    /// The name's last segment, such as `Apple`, as Logseq labels the page in the tree.
    pub label: String,
    /// How many levels below the namespace the page is: 0 for a child of the namespace.
    pub depth: usize,
    /// The page's file relative to the garden root, or `None` for a page that has no file:
    /// a namespace parent, or a name only links write.
    pub path: Option<PathBuf>,
}

/// The pages under a namespace, in the order Logseq draws them: each page followed by the
/// pages under it, and the pages of one level sorted by name, ignoring letter case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceTree {
    /// The namespace's page title, or its name as the macro writes it when no page has it.
    pub name: String,
    pub pages: Vec<NamespacePage>,
}

impl NamespaceTree {
    /// The tree as Markdown: the namespace, then a nested list of page labels.
    pub fn markdown(&self) -> String {
        let mut text = format!("Namespace **{}**\n", self.name);
        if self.pages.is_empty() {
            text.push_str("\nNo pages are under this namespace.");
            return text;
        }
        text.push('\n');
        for page in &self.pages {
            text.push_str(&"  ".repeat(page.depth));
            text.push_str("- ");
            text.push_str(&page.label);
            text.push('\n');
        }
        text.pop();
        text
    }

    /// The start of each page's file, in tree order and once per file. A page without a
    /// file has no place, and a name that is an alias leads to its page's file.
    pub fn places(&self) -> Vec<Reference> {
        let mut seen = BTreeSet::new();
        self.pages
            .iter()
            .filter_map(|page| page.path.clone())
            .filter(|path| seen.insert(path.clone()))
            .map(|path| Reference {
                path,
                range: SourceRange::new(0, 0),
            })
            .collect()
    }
}

/// The namespace a macro's arguments name. As Logseq reads them, a link's brackets go and
/// the first argument before a comma counts, except inside a link.
fn namespace_argument(text: &str) -> &str {
    let text = text.trim();
    if let Some(inner) = text
        .strip_prefix("[[")
        .and_then(|rest| rest.strip_suffix("]]"))
    {
        return inner.trim();
    }
    text.split(',').next().unwrap_or_default().trim()
}

/// The `{{namespace …}}` macro on the line of `offset` whose braces hold `offset`, with a
/// cursor just after the closing braces counting.
pub fn namespace_macro_at(source: &str, offset: usize) -> Option<NamespaceMacro> {
    let (range, text) = named_macro_at(source, offset, "namespace")?;
    Some(NamespaceMacro {
        range,
        name: namespace_argument(&text).to_owned(),
    })
}

impl GardenIndex {
    /// The pages under the namespace `name`, ignoring letter case. Logseq creates a page for
    /// each namespace parent of a title and for each name a link, tag or property value
    /// writes, with its namespace parents, so those are listed too, without a file.
    pub fn namespace_tree(&self, name: &str) -> NamespaceTree {
        let title = match self.page_id(name) {
            PageId::Document(path) => self.documents.get(&*path).and_then(|d| d.title.clone()),
            _ => None,
        };
        let depth_of = |name: &str| name.split('/').count();
        let base = depth_of(name);
        let mut rows = self.namespaces.descendants_of(name, RowFilter::All);
        // A namespace parent without a file takes the spelling Logseq keeps.
        for row in rows.iter_mut().filter(|row| !row.stored) {
            row.name = self.parent_spelling(&row.name, &BTreeSet::new());
        }
        rows.extend(self.linked_names_under(name, &rows));
        rows.sort_by_cached_key(|row| row.name.split('/').map(lookup_key).collect::<Vec<_>>());
        let pages = rows
            .into_iter()
            .map(|row| {
                // A link's name can be the alias of a page, which then holds its file.
                let path = match self.page_id(&row.name) {
                    PageId::Document(path) => Some(path.to_path_buf()),
                    _ => None,
                };
                NamespacePage {
                    label: row.name.rsplit('/').next().unwrap_or_default().to_owned(),
                    depth: depth_of(&row.name).saturating_sub(base + 1),
                    name: row.name,
                    path,
                }
            })
            .collect();
        NamespaceTree {
            name: title.unwrap_or_else(|| name.to_owned()),
            pages,
        }
    }

    /// The names under the namespace `name` that only links write, and their namespace
    /// parents, each in the spelling of its first link. Names already in `rows` stay out.
    fn linked_names_under(&self, name: &str, rows: &[Row]) -> Vec<Row> {
        let prefix = format!("{}/", lookup_key(name));
        let listed: BTreeSet<String> = rows.iter().map(|row| lookup_key(&row.name)).collect();
        let links = self
            .page_links
            .range(prefix.clone()..)
            .take_while(|(key, _)| key.starts_with(&prefix));
        self.written_names_in(links.map(|(key, _)| key), &BTreeSet::new())
            .into_iter()
            .filter(|(key, _)| key.starts_with(&prefix) && !listed.contains(key))
            .map(|(_, name)| Row {
                name,
                stored: false,
            })
            .collect()
    }

    /// The `{{namespace …}}` macro at an offset of a document and the pages it lists.
    /// `None` outside such a macro and for a macro that names no namespace.
    pub fn namespace_at(&self, path: &Path, offset: usize) -> Option<(SourceRange, NamespaceTree)> {
        self.namespace_in(self.documents.get(path)?, offset)
    }

    /// [`Self::namespace_at`] in a document, which may be one [`Self::detached`] made.
    pub fn namespace_in(
        &self,
        document: &IndexedDocument,
        offset: usize,
    ) -> Option<(SourceRange, NamespaceTree)> {
        let found = namespace_macro_at(document.source(), offset)
            .filter(|found| document.parsed_macro_at(found.range.start))?;
        if found.name.is_empty() {
            return None;
        }
        Some((found.range, self.namespace_tree(&found.name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_macro_under_the_cursor() {
        let source = "- see {{namespace [[Fruit]]}} and {{query x}}";
        let found = namespace_macro_at(source, 10).unwrap();
        assert_eq!(found.name, "Fruit");
        assert_eq!(
            &source[found.range.start..found.range.end],
            "{{namespace [[Fruit]]}}"
        );
        assert_eq!(namespace_macro_at(source, 40), None);
        assert_eq!(namespace_macro_at(source, 2), None);
    }

    #[test]
    fn reads_the_first_argument() {
        assert_eq!(namespace_argument(" Fruit "), "Fruit");
        assert_eq!(namespace_argument("Fruit, more"), "Fruit");
        assert_eq!(namespace_argument("[[Pears, ripe]]"), "Pears, ripe");
        assert_eq!(namespace_argument(""), "");
    }

    #[test]
    fn markdown_nests_labels() {
        let page = |name: &str, label: &str, depth| NamespacePage {
            name: name.to_owned(),
            label: label.to_owned(),
            depth,
            path: None,
        };
        let tree = NamespaceTree {
            name: "Fruit".to_owned(),
            pages: vec![
                page("Fruit/Apple", "Apple", 0),
                page("Fruit/Apple/Red", "Red", 1),
                page("Fruit/Pear", "Pear", 0),
            ],
        };
        assert_eq!(
            tree.markdown(),
            "Namespace **Fruit**\n\n- Apple\n  - Red\n- Pear"
        );
        let empty = NamespaceTree {
            name: "Nuts".to_owned(),
            pages: Vec::new(),
        };
        assert_eq!(
            empty.markdown(),
            "Namespace **Nuts**\n\nNo pages are under this namespace."
        );
    }
}
