//! Where a link leads: the file and range an editor opens for go to definition.

use std::path::{Path, PathBuf};

use super::planning_dates::planning_date_at;
use super::{GardenIndex, IndexedDocument, Occurrence, PageId, SourceRange, Target};
use crate::file_names::{journal_file_path, page_file_path};
use crate::journals::JournalDate;

/// A place in a file of the garden.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Destination {
    /// The path relative to the garden root.
    pub path: PathBuf,
    /// The start of a page, or the first line of a block from its dash. Empty at offset 0
    /// for a file the index holds no document for.
    pub range: SourceRange,
    /// Whether the index holds a document at the path. `false` for the file Logseq would
    /// create for a page or journal that has none.
    pub exists: bool,
}

impl GardenIndex {
    /// The file Logseq creates for a page name that no file answers to:
    /// `<journals folder>/<date in :journal/file-name-format>.md` for a name that spells a
    /// date, and `<pages folder>/<file name>.md` otherwise, by
    /// [`crate::file_names::page_file_name`]. `None`
    /// for a name with no characters to make a file name from.
    pub fn new_page_path(&self, name: &str) -> Option<PathBuf> {
        match self.page_id(name) {
            PageId::Journal(date) => Some(journal_file_path(
                date,
                &self.journal_formats,
                &self.settings.note_folders,
            )),
            _ => page_file_path(
                name,
                self.settings.filename_format,
                &self.settings.note_folders,
            ),
        }
    }

    /// The title of a date's journal, in the garden's `:journal/page-title-format`.
    pub fn journal_title(&self, date: JournalDate) -> String {
        self.journal_formats.title.format(date)
    }

    /// Where the journal of a date is: the start of its file, or of the file Logseq would
    /// create for it. When several files answer to the journal's title, the first by path.
    pub fn journal_destination(&self, date: JournalDate) -> Destination {
        self.destinations(&Target::Page(self.journal_title(date)))
            .into_iter()
            .next()
            .unwrap_or_else(|| {
                self.page_start(&journal_file_path(
                    date,
                    &self.journal_formats,
                    &self.settings.note_folders,
                ))
            })
    }

    /// The date of the journal a path names: a Markdown file directly in the journals folder
    /// whose name is a date in `:journal/file-name-format`, whether or not the file exists.
    /// `None` for any other path.
    pub fn journal_date_of(&self, path: &Path) -> Option<JournalDate> {
        if path.parent() != Some(self.settings.note_folders.journals()) || path.extension()? != "md"
        {
            return None;
        }
        self.journal_formats
            .file_name
            .read(path.file_stem()?.to_str()?)
    }

    fn page_start(&self, path: &Path) -> Destination {
        Destination {
            path: path.to_path_buf(),
            range: SourceRange::new(0, 0),
            exists: self.documents.contains_key(path),
        }
    }

    /// The page a property key links to, as Logseq names it: the key in lower case with each
    /// `_` turned into `-`, and `custom-id` read as `id`. `None` when the garden turns
    /// property pages off with `:property-pages/enabled?`.
    pub fn property_page(&self, key: &str) -> Option<String> {
        if !self.settings.property_pages {
            return None;
        }
        let name = key.to_lowercase().replace('_', "-");
        Some(if name == "custom-id" {
            "id".into()
        } else {
            name
        })
    }

    /// Where a target leads. A page name leads to the start of its page's file, an alias to
    /// the page that declares it, a name several files answer to leads to each of them, and
    /// a name no file answers to leads to [`Self::new_page_path`]. A block id leads to the
    /// first line of the block Logseq gives the id. A property key leads where its
    /// [`Self::property_page`] does. A block id no block writes, and a property key when
    /// property pages are off, lead nowhere.
    pub fn destinations(&self, target: &Target) -> Vec<Destination> {
        match target {
            Target::Page(name) => match self.page_id(name) {
                PageId::Document(path) => vec![self.page_start(&path)],
                PageId::Ambiguous(_) => self
                    .page_documents(name)
                    .into_iter()
                    .map(|document| self.page_start(document.path()))
                    .collect(),
                PageId::Journal(_) | PageId::Name(_) => self
                    .new_page_path(name)
                    .map(|path| self.page_start(&path))
                    .into_iter()
                    .collect(),
            },
            Target::Block(id) => self
                .block(id)
                .map(|block| {
                    let source = block.document.source();
                    let line = block.document.lines.position(block.site.block_start).line;
                    let (start, end) = block.document.lines.line_range(line, source);
                    let text = &source[start..end];
                    let dash = start + (text.len() - text.trim_start().len());
                    Destination {
                        path: block.document.path().to_path_buf(),
                        range: SourceRange::new(dash, end),
                        exists: true,
                    }
                })
                .into_iter()
                .collect(),
            Target::Property(key) => match self.property_page(key) {
                Some(name) => self.destinations(&Target::Page(name)),
                None => Vec::new(),
            },
        }
    }

    /// The occurrence at an offset of a document and where it leads, or `None` when the
    /// offset is in no occurrence.
    pub fn definition_at(
        &self,
        path: &Path,
        offset: usize,
    ) -> Option<(&Occurrence, Vec<Destination>)> {
        self.definition_in(self.documents.get(path)?, offset)
    }

    /// [`Self::definition_at`] in a document, which may be one [`Self::detached`] made.
    pub fn definition_in<'a>(
        &self,
        document: &'a IndexedDocument,
        offset: usize,
    ) -> Option<(&'a Occurrence, Vec<Destination>)> {
        let occurrence = document.occurrence_at(offset)?;
        Some((occurrence, self.destinations(&occurrence.target)))
    }

    /// The planning date at an offset of a document and the journal of its date, as
    /// [`Self::journal_destination`] gives it. The range runs from `<` through `>`. `None`
    /// when the offset is in no planning date, or the planning date holds no `yyyy-MM-dd`
    /// date.
    pub fn planning_date_definition(
        &self,
        path: &Path,
        offset: usize,
    ) -> Option<(SourceRange, Destination)> {
        self.planning_date_definition_in(self.documents.get(path)?, offset)
    }

    /// [`Self::planning_date_definition`] in a document, which may be one [`Self::detached`]
    /// made.
    pub fn planning_date_definition_in(
        &self,
        document: &IndexedDocument,
        offset: usize,
    ) -> Option<(SourceRange, Destination)> {
        let (range, date) = planning_date_at(document.source(), offset)?;
        Some((range, self.journal_destination(date)))
    }
}
