//! An in-memory index of a garden for editors: what each document writes and where.
//!
//! [`GardenIndex`] holds every Markdown file beneath the pages and journals folders that
//! `logseq/config.edn` names, `pages/` and `journals/` by default. For each document it
//! keeps the source, the parse and a list of [`Occurrence`]s: every page link, tag, block
//! reference, embed, property and block id with the range of source it occupies.
//! The index answers what is at an offset ([`GardenIndex::occurrence_at`]), which page or
//! block a name leads to ([`GardenIndex::resolve`]) and where a page or block is named
//! ([`GardenIndex::occurrences_of_page`], [`GardenIndex::occurrences_of_block`]).
//!
//! The index stays current one document at a time. An editor buffer's text takes the place
//! of the file on disk while the buffer is open ([`GardenIndex::set_buffer`],
//! [`GardenIndex::close_buffer`]), and [`GardenIndex::refresh_file`] reads one path again
//! after a change on disk. After any of these the index equals a fresh
//! [`GardenIndex::load`] of the same texts.
//!
//! ```
//! use logseq_gardener_sdk::index::{GardenIndex, OccurrenceKind, PageId};
//!
//! let root = std::env::temp_dir().join(format!("lsg-index-doc-{}", std::process::id()));
//! std::fs::create_dir_all(root.join("pages")).unwrap();
//! std::fs::create_dir_all(root.join("logseq")).unwrap();
//! std::fs::write(root.join("logseq/config.edn"), "{:file/name-format :triple-lowbar}").unwrap();
//! std::fs::write(root.join("pages/Fruit___Apple.md"), "alias:: Malus\n\n- Red\n").unwrap();
//! std::fs::write(root.join("pages/Notes.md"), "- See [[malus]]\n").unwrap();
//!
//! let index = GardenIndex::load(&root).unwrap();
//! let (_, occurrence) = index.occurrence_at("pages/Notes.md".as_ref(), 8).unwrap();
//! assert_eq!(occurrence.kind, OccurrenceKind::PageLink);
//! let apple = index.page_id("malus");
//! assert_eq!(apple, PageId::Document(std::path::Path::new("pages/Fruit___Apple.md").into()));
//! // The page's own `alias:: Malus` and the link in Notes.
//! assert_eq!(index.occurrences_of_page(&apple).len(), 2);
//! std::fs::remove_dir_all(root).unwrap();
//! ```

mod asset_files;
mod block_commands;
mod block_lens;
mod block_moves;
mod block_pages;
mod block_search;
mod card_decks;
mod card_writes;
mod completion;
mod datalog;
mod definition;
mod embeds;
mod exports;
mod favorites;
mod headings;
mod highlights;
mod hints;
mod hover;
mod image_sizes;
mod journal_files;
mod journal_queries;
mod lines;
mod linked_references;
mod logbook;
mod namespace_files;
mod namespace_lens;
mod namespace_macros;
mod namespace_place;
mod new_ids;
mod new_pages;
mod number_lists;
mod occurrences;
mod outline;
mod page_graph;
mod pdf_highlights;
mod planning_dates;
mod priorities;
mod problems;
mod queries;
mod query_filters;
mod query_results;
mod query_tables;
mod query_views;
mod recent_journals;
mod reference_blocks;
mod reference_replacements;
mod references;
mod rename;
mod repeating_tasks;
mod slash_commands;
mod spellings;
mod task_markers;
mod templates;
mod tokens;
mod unlinked;
mod video_links;
mod written_names;
pub use spellings::Spellings;
pub use written_names::LinkOnlyPage;

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::block_ids::read_order;
use crate::garden::{DocumentKind, GardenDocument, hidden_path, parse_document};
use crate::garden_config;
use crate::garden_settings::GardenSettings;
use crate::journals::{JournalDate, JournalFormats, journal_identity, parse_journal_reference};
use crate::namespaces::{NamespaceEntry, NamespaceIndex};
use crate::page_names::{
    Link, PageNameIndex, has_outer_space, is_empty_page, lookup_key, page_aliases, reference_key,
    remove_boundary_slashes, title_parents,
};
use crate::page_titles::page_title;

pub use asset_files::asset_destination;
pub use block_commands::rank_commands;
pub use block_lens::BlockLens;
pub use block_moves::{BlockMove, MoveRefusal};
pub use block_pages::BlockPage;
pub use block_search::{BLOCK_SEARCH_LIMIT, FoundBlock};
pub use card_decks::{ALL_CARDS, DeckBlock, DeckCount, DeckReview, ReviewCard};
pub use card_writes::{
    CardEdit, CardRefusal, card_properties, card_property_edit, review_summary_edit,
};
pub use completion::{
    Candidate, CandidateKind, CompletionContext, CompletionKind, Completions, RelativeDay,
    completion_context, completion_context_with,
};
pub use definition::Destination;
pub use embeds::{
    EMBED_DEPTH, EMBED_LINES, EMBED_TOO_DEEP, EmbedLine, EmbedLineKind, EmbedQueries, EmbedTarget,
    EmbedView,
};
pub use favorites::{FavoriteChange, FavoriteEdit, FavoriteRefusal, favorite_edit};
pub use headings::{Heading, HeadingRefusal, HeadingStep, HeadingSteps, set_headings_at};
pub use highlights::Highlight;
pub use hints::{BlockHint, HINT_CHARACTERS};
pub use hover::{
    BlockSummary, PageSummary, SUMMARY_CHILD_ROWS, SUMMARY_HIERARCHY_ROWS, SUMMARY_LINES, Summary,
};
pub use image_sizes::{ImageSize, ImageSizeEdit, ImageSizeRefusal};
pub use journal_queries::{JournalQuery, QueryItem};
pub use lines::{LineIndex, LinePosition};
pub use linked_references::{LinkedReferenceBlock, LinkedReferences};
pub use logbook::{ClockSummary, ClockTime, SUMMARY_CLOCK_LINES};
pub use namespace_files::{NamespaceFiles, NamespaceStart};
pub use namespace_lens::{LensPage, NamespaceLens};
pub use namespace_macros::{NamespaceMacro, NamespacePage, NamespaceTree, namespace_macro_at};
pub use namespace_place::{NamespacePlace, PlacedChild, PlacedPage};
pub use new_ids::{
    BlockIdWrite, BlockReference, BlockReferences, IdRefusal, ReferenceRefusal, id_line_edit,
    new_block_id,
};
pub use new_pages::{NEW_PAGE_TEXT, NewPage};
pub use number_lists::{NumberListRefusal, NumberListSteps, toggle_number_list_at};
pub use occurrences::{
    AssetLink, BlockIdSite, FileLink, ImageLink, Occurrence, OccurrenceKind, PropertyLine,
    SourceRange, Target, asset_file, graph_file,
};
pub use outline::{BlockTree, PageMatch, TreeBlock, block_tree};
pub use page_graph::{LinkedPage, PageGraph, PageGraphIndex};
pub use pdf_highlights::{PdfHighlightLink, PdfLocation};
pub use planning_dates::{PLANNING_DAYS, PlannedBlock};
pub use priorities::{Priority, PriorityRefusal, PriorityStep, PrioritySteps};
pub use problems::{Problem, ProblemKind, RelatedLocation, Severity};
pub use queries::{
    QueryBlock, QueryFailure, QueryIndex, QueryMacro, QueryMatches, query_block_at, query_macro_at,
};
pub use query_results::{QueryResultBlock, QueryResults, QueryResultsRefusal};
pub use query_tables::{CELL_WIDTH, QueryTableBlock, TableChange, TableRefusal, TableSettings};
pub use query_views::{QUERY_NO_RESULT, QueryLine, QueryLineKind, QueryView};
pub use recent_journals::{FIRST_JOURNALS, MORE_JOURNALS, RecentJournal, RecentJournals};
pub use reference_blocks::{BREADCRUMB_ANCESTORS, ReferenceBlock, ReferenceLine};
pub use reference_replacements::ReferenceReplacements;
pub use references::{NamedBy, PageReference, Reference, Subject};
pub use rename::{
    ApplyError, DocumentChange, FileMove, PageMerge, PageRename, RenamePlan, RenameRefusal,
    RenameTarget, Replacement,
};
pub use task_markers::{TaskRefusal, TaskStep, TaskSteps};
pub use templates::JournalTemplate;
pub use tokens::{SyntaxToken, TokenKind};
pub use video_links::TimestampLink;

/// The folder that holds the garden's asset files, relative to its root.
pub const ASSETS_DIRECTORY: &str = "assets";

/// The garden's settings file, relative to its root.
pub const CONFIG_PATH: &str = "logseq/config.edn";

/// One page or journal and what it writes.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexedDocument {
    /// Path relative to the garden root, kind, source text and parse. The parse keeps every
    /// `id::` the source writes; [`GardenIndex::block`] says which block Logseq gives an id
    /// that several blocks write.
    ///
    /// The parse keeps each block with its kind, span, level, task marker, priority and
    /// properties, and leaves out inline content: the text, links and formatting inside a
    /// block, list item or table cell. Inline content takes most of a parse's memory, and
    /// the index reads links, tags and other references from [`Self::occurrences`] and text
    /// from the source instead. A bullet or paragraph with text keeps one empty code span,
    /// so [`crate::outline::Outline`] still tells it from one with none. Call
    /// [`IndexedDocument::parse`] for the whole parse.
    pub document: GardenDocument,
    /// Line starts of the source.
    pub lines: LineIndex,
    /// The page title or journal title. `None` when the file name gives none, such as a
    /// journal file whose name is not a date.
    pub title: Option<String>,
    /// The date of a journal.
    pub journal: Option<JournalDate>,
    /// The names in the leading `alias::` value, as lookup keys.
    pub aliases: Vec<String>,
    /// Every link, tag, block reference, embed, property key, property value name and block
    /// id, sorted by position.
    pub occurrences: Vec<Occurrence>,
    /// How the document first spells each page name it writes, by [`reference_key`], without
    /// the slashes Logseq drops from its ends. A name with a space at either end is left out.
    pub page_spellings: Spellings,
    /// The spelling Logseq's parser keeps for each page the document refers to, by
    /// [`reference_key`]: each name it writes, each namespace parent of one, and the page of
    /// each property key it writes, which Logseq names in lower case. Where the document
    /// spells a page in more than one way, the last block that names the page gives the
    /// spelling, and within a block a property key wins. A name with a space at either end is
    /// left out, and so are its namespace parents. Each namespace parent of a page's title,
    /// other than one with a space at either end, is in too, spelled as the title spells it
    /// unless a block names the parent.
    pub kept_spellings: Spellings,
    /// Each property key the document writes, in the form Logseq stores it, such as `due-date`
    /// for `Due_Date::`.
    pub property_names: BTreeSet<String>,
    /// Every `key:: value` line, in source order.
    pub properties: Vec<PropertyLine>,
    /// Every block that writes a valid id, in source order.
    pub block_ids: Vec<BlockIdSite>,
    /// Every link and image to a file in the garden's `assets/` folder, in source order.
    pub asset_links: Vec<AssetLink>,
    /// Every link to a file outside `assets/` written relative to the garden, such as
    /// `[plan](../notes/plan.txt)`, in source order.
    pub file_links: Vec<FileLink>,
    /// Every Markdown image link, `![label](target)`, in source order.
    pub image_links: Vec<ImageLink>,
    /// Every highlight, `^^text^^` or `==text==`, delimiters included, in source order.
    pub highlights: Vec<SourceRange>,
    /// The opening braces and name of every macro, such as `{{query`, and its closing
    /// braces, in source order.
    pub macros: Vec<SourceRange>,
    /// `#+BEGIN_NAME` and `#+END_NAME` of every block such as `#+BEGIN_QUERY` …
    /// `#+END_QUERY`, in source order.
    pub block_delimiters: Vec<SourceRange>,
    /// Every drawer, such as `:LOGBOOK:` … `:END:`, from its opening line through `:END:`,
    /// in source order.
    pub drawers: Vec<SourceRange>,
    /// Every bullet, in source order.
    pub bullets: Vec<Bullet>,
    /// Every `SCHEDULED: <…>` and `DEADLINE: <…>` date with a `yyyy-MM-dd` date, from `<`
    /// through `>`, in source order.
    pub planning_dates: Vec<(SourceRange, JournalDate)>,
    /// Whether the page holds no text, which changes how an alias of its title resolves.
    empty: bool,
    /// The argument of every `{{cards}}` macro, in source order.
    deck_arguments: Vec<String>,
}

impl IndexedDocument {
    /// The path relative to the garden root.
    pub fn path(&self) -> &Path {
        &self.document.relative_path
    }

    /// The source text.
    pub fn source(&self) -> &str {
        &self.document.source
    }

    /// The `key:: value` lines of the page's own properties: the properties block that opens
    /// the page, which [`crate::query::leading_properties`] reads for the site. A property of
    /// a later block is not the page's.
    pub fn page_property_lines(&self) -> impl Iterator<Item = &PropertyLine> {
        let span = match self.document.parsed.blocks.first() {
            Some(crate::ast::Block::Properties {
                span: Some(span), ..
            }) => Some(*span),
            _ => None,
        };
        self.properties.iter().filter(move |line| {
            span.is_some_and(|span| {
                span.0 <= line.key_range.start && line.value_range.end <= span.1
            })
        })
    }

    /// The whole parse of the source, inline content included, which
    /// [`IndexedDocument::document`] leaves out. It parses the source again.
    pub fn parse(&self) -> crate::ast::Projection {
        parse_document(&self.document.source)
    }

    /// The document with its whole parse, for code that reads inline content.
    fn with_whole_parse(&self) -> GardenDocument {
        GardenDocument {
            relative_path: self.document.relative_path.clone(),
            kind: self.document.kind,
            source: self.document.source.clone(),
            parsed: self.parse(),
            title_spellings: self.document.title_spellings.clone(),
        }
    }

    /// Whether the parser read a macro, such as `{{query …}}`, that opens at `start`. A
    /// macro written in inline code or a code fence is text.
    pub fn parsed_macro_at(&self, start: usize) -> bool {
        self.macros.iter().any(|range| range.start == start)
    }

    /// Whether the parser read a block, such as `#+BEGIN_QUERY` … `#+END_QUERY`, whose
    /// `#+BEGIN_` opens at `start`. One written in a code fence is text.
    pub fn parsed_block_at(&self, start: usize) -> bool {
        self.block_delimiters
            .iter()
            .any(|range| range.start == start)
    }

    /// The occurrence whose whole range holds `offset`. An offset just after an occurrence
    /// counts when no other occurrence starts there, so a cursor at the end of a link finds it.
    pub fn occurrence_at(&self, offset: usize) -> Option<&Occurrence> {
        let after = self
            .occurrences
            .partition_point(|occurrence| occurrence.range.start <= offset);
        let before = self.occurrences[..after].iter().rev();
        before
            .clone()
            .find(|occurrence| occurrence.range.contains(offset))
            .or_else(|| before.clone().find(|o| o.range.end == offset))
    }
}

/// One bullet of a document, for matching blocks by their text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bullet {
    /// The start of the bullet's line, as in [`BlockIdSite::block_start`].
    pub start: usize,
    /// Where the block's own text ends: the start of the next bullet or of a heading line
    /// at the top level, or the end of the source.
    pub end: usize,
    /// The start of the bullet's parent block, or `None` at the top level.
    pub parent: Option<usize>,
    /// Every line of the block without its dash and the properties Logseq hides, normalized
    /// for search, as Logseq's `((` menu searches a block.
    pub searched: String,
}

/// What a page name leads to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PageId {
    /// The one page or journal with a file that answers to the name, by its path relative to
    /// the garden root.
    Document(Arc<Path>),
    /// A journal that has no file, by its date.
    Journal(JournalDate),
    /// A page that has no file, by [`reference_key`] of its name.
    Name(Arc<str>),
    /// A name that several files answer to, by its lookup key.
    Ambiguous(Arc<str>),
}

/// A block and the document that holds it.
#[derive(Debug, Clone, Copy)]
pub struct BlockLocation<'a> {
    pub document: &'a IndexedDocument,
    pub site: &'a BlockIdSite,
}

/// What a [`Target`] leads to.
#[derive(Debug, Clone)]
pub enum Resolved<'a> {
    Page(PageId),
    /// The block Logseq gives the id, or `None` when no block writes it.
    Block(Option<BlockLocation<'a>>),
    /// A property key and how many lines in the garden write it.
    Property {
        key: String,
        count: usize,
    },
}

/// The index could not read the garden.
#[derive(Debug)]
pub struct IndexError {
    /// The path of the failed read.
    pub path: PathBuf,
    pub source: io::Error,
}

impl fmt::Display for IndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.source)
    }
}

impl std::error::Error for IndexError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// Where a block id is written, ordered as Logseq reads files and then by position.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SiteKey {
    path: PathBuf,
    /// The path with `/` separators, which Logseq's read order compares.
    spelling: String,
    block_start: usize,
}

impl Ord for SiteKey {
    fn cmp(&self, other: &Self) -> Ordering {
        read_order(&self.spelling, &other.spelling)
            .then_with(|| self.spelling.cmp(&other.spelling))
            .then_with(|| self.block_start.cmp(&other.block_start))
    }
}

impl PartialOrd for SiteKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Every page and journal of a garden, and what each one writes.
#[derive(Debug, PartialEq)]
pub struct GardenIndex {
    root: PathBuf,
    settings: GardenSettings,
    journal_formats: JournalFormats,
    /// The entries of `:hidden`.
    hidden: Vec<String>,
    /// The Markdown files outside the note folders that Logseq reads, from
    /// [`crate::garden::outside_note_files`].
    outside: BTreeSet<PathBuf>,
    documents: BTreeMap<PathBuf, IndexedDocument>,
    /// The paths whose text comes from an editor buffer.
    buffers: BTreeSet<PathBuf>,
    names: PageNameIndex<PathBuf>,
    namespaces: NamespaceIndex,
    /// The documents that write each page name, by [`reference_key`].
    page_links: BTreeMap<String, BTreeSet<Arc<Path>>>,
    /// The pages whose titles sit under each namespace parent, by the parent's
    /// [`reference_key`]: Logseq's file parser makes the parent's page when it reads the file.
    title_parents: BTreeMap<String, BTreeSet<Arc<Path>>>,
    /// [`GardenIndex::link_only_pages`], kept until a document's titles or written names
    /// change.
    link_only: written_names::LinkOnlyCache,
    /// The garden's files in the Logseq app's first load, listed when a spelling needs them.
    first_load: written_names::FirstLoadCache,
    /// The page names completion searches, kept until a name may change.
    page_names: completion::PageNamesCache,
    /// The documents that refer to or embed each block id.
    block_links: BTreeMap<String, BTreeSet<Arc<Path>>>,
    /// The blocks that write each id, in the order Logseq reads them.
    block_ids: BTreeMap<String, BTreeSet<SiteKey>>,
    property_keys: BTreeMap<String, usize>,
    /// The documents that write each property key, in the form Logseq stores it.
    property_writers: BTreeMap<String, BTreeSet<Arc<Path>>>,
    property_values: BTreeMap<String, BTreeMap<String, usize>>,
}

/// Take the inline content out of parsed blocks, keeping each block and its properties.
/// See [`IndexedDocument::document`].
///
/// The outline asks whether a bullet or a paragraph has text: [`crate::outline`] gives a
/// bullet with no text the properties after its quote, and reads a lone task marker or a
/// paragraph of blank lines as no text. So a bullet keeps an empty inline list or a lone
/// task marker word, a paragraph of blank lines keeps its line breaks, and any other bullet
/// or paragraph keeps one empty code span in place of its text, which reads as text.
fn drop_inline_content(blocks: &mut Vec<crate::ast::Block>) {
    use crate::ast::{Block, Inline};
    fn drop_from_items(items: &mut [crate::ast::ListItem]) {
        for item in items {
            item.name = Vec::new();
            drop_inline_content(&mut item.content);
            drop_from_items(&mut item.items);
        }
    }
    fn some_text() -> Vec<Inline> {
        vec![Inline::Code {
            text: String::new(),
            span: None,
        }]
    }
    for block in blocks.iter_mut() {
        match block {
            Block::Bullet { inline, .. } => {
                let lone_marker = matches!(inline.as_slice(),
                    [Inline::Plain { text, .. }] if crate::outline::TaskMarker::parse(text).is_some());
                if !inline.is_empty() && !lone_marker {
                    *inline = some_text();
                }
            }
            Block::Paragraph { inline, .. } => {
                if !crate::outline::blank_inline(inline) {
                    *inline = some_text();
                }
            }
            Block::Heading { inline, .. } | Block::FootnoteDef { inline, .. } => {
                *inline = Vec::new()
            }
            Block::Table { header, rows, .. } => {
                *header = None;
                *rows = Vec::new();
            }
            Block::List { items, .. } => drop_from_items(items),
            Block::Quote { children, .. } | Block::Custom { children, .. } => {
                drop_inline_content(children)
            }
            _ => {}
        }
    }
    blocks.shrink_to_fit();
}

fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

impl GardenIndex {
    /// Read the settings and every page and journal of the garden at `root`.
    pub fn load(root: impl AsRef<Path>) -> Result<Self, IndexError> {
        Self::load_with_progress(root, &mut |_, _| {})
    }

    /// Load like [`Self::load`], calling `progress` with the number of files read so far and
    /// the total, before the first file and after each one.
    pub fn load_with_progress(
        root: impl AsRef<Path>,
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<Self, IndexError> {
        let mut index = Self::empty(root.as_ref());
        index.read_everything(progress)?;
        Ok(index)
    }

    fn empty(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            settings: GardenSettings::default(),
            journal_formats: JournalFormats::default(),
            hidden: Vec::new(),
            outside: BTreeSet::new(),
            documents: BTreeMap::new(),
            buffers: BTreeSet::new(),
            names: PageNameIndex::default(),
            namespaces: NamespaceIndex::default(),
            page_links: BTreeMap::new(),
            title_parents: BTreeMap::new(),
            link_only: Default::default(),
            first_load: Default::default(),
            page_names: Default::default(),
            block_links: BTreeMap::new(),
            block_ids: BTreeMap::new(),
            property_keys: BTreeMap::new(),
            property_writers: BTreeMap::new(),
            property_values: BTreeMap::new(),
        }
    }

    /// Read the settings and every file again, keeping the text of open buffers. Call this
    /// when `logseq/config.edn` changes.
    pub fn reload(&mut self, progress: &mut dyn FnMut(usize, usize)) -> Result<(), IndexError> {
        let buffers: Vec<(PathBuf, String)> = self
            .buffers
            .iter()
            .filter_map(|path| {
                let document = self.documents.get(path)?;
                Some((path.clone(), document.source().to_owned()))
            })
            .collect();
        let open = std::mem::take(&mut self.buffers);
        let mut fresh = Self::empty(&self.root);
        fresh.read_everything(progress)?;
        *self = fresh;
        self.buffers = open;
        for (path, text) in buffers {
            if self.holds(&path) {
                self.replace(&path, Some(text));
            }
        }
        Ok(())
    }

    fn read_everything(
        &mut self,
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<(), IndexError> {
        self.settings = GardenSettings::read(&self.root).0;
        self.journal_formats = JournalFormats::from_settings(&self.settings);
        self.hidden = garden_config::hidden_patterns(&self.root);
        let mut files = Vec::new();
        for folder in self.settings.note_folders.clone().iter() {
            self.list(folder, &mut files)?;
        }
        self.outside = self.list_outside()?;
        files.extend(self.outside.iter().cloned());
        files.sort();
        // A folder inside the other, such as `notes/daily` in `notes`, is listed twice.
        files.dedup();
        progress(0, files.len());
        for (done, path) in files.iter().enumerate() {
            // Logseq reads no page from a file that holds only whitespace.
            if let Some(text) = self.read(path)?.filter(|text| !text.trim().is_empty()) {
                self.insert(path, text);
            }
            progress(done + 1, files.len());
        }
        self.rebuild_names();
        Ok(())
    }

    /// The Markdown files outside the note folders that Logseq reads.
    fn list_outside(&self) -> Result<BTreeSet<PathBuf>, IndexError> {
        match crate::garden::outside_note_files(&self.root, &self.settings.note_folders) {
            Ok(files) => Ok(files.into_iter().collect()),
            Err(error) => Err(IndexError {
                path: error.path().to_path_buf(),
                source: match error {
                    crate::garden::GardenLoadError::Io { source, .. } => source,
                    other => io::Error::other(other.to_string()),
                },
            }),
        }
    }

    /// List the Markdown files outside the note folders again, and read each file that
    /// joined or left the list. Use it when a Markdown file or a folder outside them was
    /// created, renamed or deleted, since whether git ignores the file decides whether the
    /// index holds it.
    pub fn refresh_outside(&mut self) -> Result<(), IndexError> {
        let listed = self.list_outside()?;
        let joined: Vec<PathBuf> = listed.difference(&self.outside).cloned().collect();
        let left: Vec<PathBuf> = self.outside.difference(&listed).cloned().collect();
        self.outside = listed;
        for path in left {
            self.buffers.remove(&path);
            if self.documents.contains_key(&path) {
                self.replace(&path, None);
            }
        }
        for path in joined {
            self.refresh_file(&path)?;
        }
        Ok(())
    }

    /// The folders, relative to the root, that hold a Markdown file outside the note folders
    /// that the index holds, so a watcher can watch them.
    pub fn outside_folders(&self) -> BTreeSet<PathBuf> {
        self.outside
            .iter()
            .filter_map(|path| path.parent())
            .map(Path::to_path_buf)
            .collect()
    }

    /// List the Markdown files beneath `folder`, a path relative to the root.
    fn list(&self, folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), IndexError> {
        let directory = self.root.join(folder);
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(source) => {
                return Err(IndexError {
                    path: directory,
                    source,
                });
            }
        };
        for entry in entries {
            let entry = entry.map_err(|source| IndexError {
                path: directory.clone(),
                source,
            })?;
            let path = folder.join(entry.file_name());
            // `file_type` does not follow a symlink, so a symlink is neither.
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                if self.visible(&path, true) {
                    self.list(&path, files)?;
                }
            } else if file_type.is_file() && self.holds(&path) {
                files.push(path);
            }
        }
        Ok(())
    }

    /// Whether no segment of a relative path starts with a dot or is `node_modules`, and no
    /// entry of `:hidden` hides the path.
    fn visible(&self, path: &Path, folder: bool) -> bool {
        let mut spelling = slashes(path);
        if spelling
            .split('/')
            .any(|segment| segment.starts_with('.') || segment == "node_modules")
        {
            return false;
        }
        if folder {
            spelling.push('/');
        }
        !hidden_path(&self.hidden, &spelling)
    }

    /// The folders whose Markdown files the index holds: the pages folder and the journals
    /// folder that `logseq/config.edn` names.
    pub fn note_folders(&self) -> &crate::note_folders::NoteFolders {
        &self.settings.note_folders
    }

    /// Whether the index holds a document for a path relative to the root when the file
    /// exists: a visible `.md` file beneath the pages folder or the journals folder, or a
    /// Markdown file elsewhere that Logseq reads, as [`crate::garden::outside_note_files`]
    /// lists them.
    pub fn holds(&self, path: &Path) -> bool {
        if self.outside.contains(path) {
            return true;
        }
        let mut components = path.components();
        self.settings.note_folders.holds(path)
            && components.all(|part| matches!(part, std::path::Component::Normal(_)))
            && path.extension().is_some_and(|extension| extension == "md")
            && self.visible(path, false)
    }

    /// The text of a file, or `None` when there is no regular file at the path or it is not
    /// UTF-8.
    fn read(&self, path: &Path) -> Result<Option<String>, IndexError> {
        let full = self.root.join(path);
        match fs::symlink_metadata(&full) {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => return Ok(None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(IndexError { path: full, source }),
        }
        match fs::read_to_string(&full) {
            Ok(text) => Ok(Some(text)),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::InvalidData
                ) =>
            {
                Ok(None)
            }
            Err(source) => Err(IndexError { path: full, source }),
        }
    }

    /// Use an editor buffer's text for a path until [`Self::close_buffer`]. Returns whether
    /// the index holds documents for this path; a path [`Self::holds`] refuses changes
    /// nothing.
    pub fn set_buffer(&mut self, path: &Path, text: String) -> bool {
        if !self.holds(path) {
            return false;
        }
        self.buffers.insert(path.to_path_buf());
        self.replace(path, Some(text));
        true
    }

    /// Forget a path's editor buffer and read its file again.
    pub fn close_buffer(&mut self, path: &Path) -> Result<(), IndexError> {
        if self.buffers.remove(path) {
            self.refresh_file(path)?;
        }
        Ok(())
    }

    /// Read one path again after its file was created, changed or deleted. A path with an
    /// open buffer keeps the buffer's text. A failed read leaves the document as it was.
    pub fn refresh_file(&mut self, path: &Path) -> Result<(), IndexError> {
        // Saving a buffer's new file for the first time, or deleting an open buffer's file,
        // changes the files Logseq's first load reads.
        if self.buffers.contains(path) {
            self.first_load_saw(path);
        }
        if self.buffers.contains(path) || !self.holds(path) {
            return Ok(());
        }
        let text = self.read(path)?;
        self.replace(path, text);
        Ok(())
    }

    /// Read again every file at or beneath a path relative to the root, and drop the
    /// documents beneath it whose files are gone. Use it when a folder was created, renamed
    /// or deleted.
    pub fn refresh_folder(&mut self, folder: &Path) -> Result<(), IndexError> {
        let mut paths: BTreeSet<PathBuf> = self
            .documents
            .keys()
            .filter(|path| path.starts_with(folder))
            .cloned()
            .collect();
        let folders = self.settings.note_folders.clone();
        let in_notes = folders
            .iter()
            .any(|name| folder.starts_with(name) || name.starts_with(folder));
        if !folders.holds(folder) {
            self.refresh_outside()?;
        }
        if in_notes {
            let mut files = Vec::new();
            for name in folders.iter() {
                if name.starts_with(folder) {
                    self.list(name, &mut files)?;
                } else if folder.starts_with(name) && self.visible(folder, true) {
                    self.list(folder, &mut files)?;
                }
            }
            paths.extend(files);
        }
        for path in paths {
            self.refresh_file(&path)?;
        }
        Ok(())
    }

    /// Put `text` in place of a path's document, or remove the document for `None` and for
    /// a text of only whitespace, which Logseq reads as no page.
    fn replace(&mut self, path: &Path, text: Option<String>) {
        let old = self.remove(path);
        let identity = |document: &IndexedDocument| {
            (
                document.title.clone(),
                document.journal,
                document.aliases.clone(),
                document.empty,
            )
        };
        let before = old.as_ref().map(identity);
        let written = |document: &IndexedDocument| {
            (
                document.page_spellings.clone(),
                document.kept_spellings.clone(),
                document.property_names.clone(),
            )
        };
        let written_before = old.as_ref().map(written);
        let inserted = text
            .filter(|text| !text.trim().is_empty())
            .map(|text| self.insert(path, text))
            .map(|document| (identity(document), written(document)));
        let (after, written_after) = inserted.unzip();
        // A file that joins or leaves the garden moves the batches of the files after it. An
        // editor buffer with no file changes no batch, so a new page's first keystroke lists
        // no files.
        if before.is_some() != after.is_some() && !self.buffers.contains(path) {
            self.first_load.clear();
        }
        if before != after {
            self.update_names(path, old.as_ref());
            self.link_only.clear();
            // Completion adds the titles and aliases of open buffers to its list on each
            // request, so a person's first keystroke in a new page leaves the list in place.
            if !self.buffers.contains(path) {
                self.page_names.clear();
            }
        } else if written_before != written_after {
            self.link_only.clear();
            // Completion adds the names an open buffer writes to its list on each request.
            if !self.buffers.contains(path) {
                self.page_names.clear();
            }
        }
    }

    /// Parse a text and add its document to every map but the name index.
    fn insert(&mut self, path: &Path, source: String) -> &IndexedDocument {
        let indexed = self.detached(path, source);
        self.count(&indexed, true);
        self.documents.entry(path.to_path_buf()).or_insert(indexed)
    }

    /// Parse a text as the document at a path, as the index would hold it, without adding it
    /// to the index. Use it to answer hover, go to definition and find references in an
    /// editor buffer the index holds no file for, such as a view that shows several pages,
    /// with the `*_in` methods. The index gains no page, link or reference from the text.
    pub fn detached(&self, path: &Path, source: String) -> IndexedDocument {
        let kind = if self.settings.note_folders.is_journal(path) {
            DocumentKind::Journal
        } else {
            DocumentKind::Page
        };
        let parsed = parse_document(&source);
        let found = occurrences::extract(
            &source,
            &parsed.blocks,
            &self.settings.comma_separated_properties,
        );
        // Each bullet's start, and the start of the nearest block above it in the outline
        // that has a bullet.
        let outline = crate::outline::Outline::from_blocks(&parsed.blocks);
        let starts: Vec<(usize, Option<usize>)> = outline
            .blocks
            .iter()
            .filter_map(|block| {
                let start = block.start?;
                let parent = std::iter::successors(block.parent, |&at| outline.blocks[at].parent)
                    .find_map(|at| outline.blocks[at].start);
                Some((start, parent))
            })
            .collect();
        let hidden: Vec<usize> = found
            .properties
            .iter()
            .filter(|line| completion::hides_property(&self.settings.hidden_properties, &line.key))
            .map(|line| line.key_range.start)
            .collect();
        // A block's own text ends at the next bullet, or at a heading line at the top level,
        // which starts a block of its own in Logseq.
        let mut stops: Vec<usize> = parsed
            .blocks
            .iter()
            .filter_map(|block| match block {
                crate::ast::Block::Heading {
                    level: 1,
                    span: Some(span),
                    ..
                } => Some(span.0),
                _ => None,
            })
            .chain(starts.iter().map(|&(start, _)| start))
            .collect();
        stops.sort_unstable();
        let bullets = starts
            .iter()
            .map(|&(start, parent)| {
                let at = stops.partition_point(|&stop| stop <= start);
                let end = stops.get(at).copied().unwrap_or(source.len());
                let lines = completion::block_lines(&source, start, end, &hidden);
                Bullet {
                    start,
                    end,
                    parent,
                    searched: crate::search::normalize(&lines.join(" ")),
                }
            })
            .collect();
        let document = GardenDocument {
            relative_path: path.to_path_buf(),
            kind,
            source,
            parsed,
            title_spellings: BTreeMap::new(),
        };
        let (title, journal) = match kind {
            DocumentKind::Journal => match journal_identity(&document, &self.journal_formats) {
                Ok(identity) => (Some(identity.title), Some(identity.date)),
                Err(_) => (None, None),
            },
            DocumentKind::Page => (
                page_title(&document, self.settings.filename_format).ok(),
                None,
            ),
        };
        let aliases = title
            .as_deref()
            .map(|title| page_aliases(&document, title))
            .unwrap_or_default();
        let mut page_spellings: BTreeMap<String, String> = BTreeMap::new();
        // Every spelling the document gives each page it refers to, its namespace parents
        // included.
        let mut written: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for occurrence in &found.occurrences {
            if let Target::Page(written_name) = &occurrence.target {
                let name = remove_boundary_slashes(written_name);
                if has_outer_space(name) {
                    continue;
                }
                let key = reference_key(written_name);
                page_spellings
                    .entry(key.clone())
                    .or_insert_with(|| name.to_owned());
                // Lower-casing keeps each slash, so a parent's key is the start of the key.
                let ends = name.match_indices('/').map(|(end, _)| end);
                for end in ends.chain([name.len()]) {
                    let part = &name[..end];
                    if part.trim().is_empty() {
                        continue;
                    }
                    let part_key = match name.is_ascii() && key.len() == name.len() {
                        true => key[..end].to_owned(),
                        false => reference_key(part),
                    };
                    written.entry(part_key).or_default().insert(part.to_owned());
                }
            }
        }
        let property_names: BTreeSet<String> = found
            .properties
            .iter()
            .map(|line| crate::property_names::logseq_property_key(&line.key))
            .collect();
        for name in &property_names {
            if let Some(page) = self.property_key_page(name) {
                written.entry(page.clone()).or_default().insert(page);
            }
        }
        let contested: HashSet<&str> = written
            .iter()
            .filter(|(_, spellings)| spellings.len() > 1)
            .map(|(key, _)| key.as_str())
            .collect();
        let mut kept = if contested.is_empty() {
            Default::default()
        } else {
            crate::title_spellings::last_spellings(&document, &contested, &|name| {
                self.property_key_page(name)
            })
        };
        let mut kept_spellings: BTreeMap<String, String> = written
            .iter()
            .filter_map(|(key, spellings)| {
                let spelling = match kept.remove(key) {
                    Some(spelling) => spelling,
                    None => spellings.first()?.clone(),
                };
                Some((key.clone(), spelling))
            })
            .collect();
        // Logseq makes a page for each namespace parent of the title before it reads the
        // blocks, so a block that names the parent gives the spelling instead.
        if let (Some(title), None) = (&title, journal) {
            for parent in title_parents(title).filter(|parent| !has_outer_space(parent)) {
                kept_spellings
                    .entry(reference_key(parent))
                    .or_insert_with(|| parent.to_owned());
            }
        }
        let deck_arguments = crate::cards::deck_arguments([&document]);
        let mut document = document;
        drop_inline_content(&mut document.parsed.blocks);
        IndexedDocument {
            page_spellings: page_spellings.into(),
            kept_spellings: kept_spellings.into(),
            property_names,
            lines: LineIndex::new(&document.source),
            planning_dates: planning_dates::dated_planning_dates(&document.source),
            empty: is_empty_page(&document),
            deck_arguments,
            title,
            journal,
            aliases,
            occurrences: found.occurrences,
            properties: found.properties,
            block_ids: found.block_ids,
            asset_links: found.asset_links,
            file_links: found.file_links,
            image_links: found.image_links,
            highlights: found.highlights,
            macros: found.macros,
            block_delimiters: found.block_delimiters,
            drawers: found.drawers,
            bullets,
            document,
        }
    }

    /// Take a path's document out of every map but the name index.
    fn remove(&mut self, path: &Path) -> Option<IndexedDocument> {
        let document = self.documents.remove(path)?;
        self.count(&document, false);
        Some(document)
    }

    /// Add a document's entries to the garden-wide maps, or take them out.
    fn count(&mut self, document: &IndexedDocument, add: bool) {
        fn mark(
            map: &mut BTreeMap<String, BTreeSet<Arc<Path>>>,
            key: String,
            path: &Arc<Path>,
            add: bool,
        ) {
            if add {
                map.entry(key).or_default().insert(Arc::clone(path));
            } else if let Some(paths) = map.get_mut(&key) {
                paths.remove(&**path);
                if paths.is_empty() {
                    map.remove(&key);
                }
            }
        }
        let path = document.path();
        // One path that every map's entries for the document share, so each entry costs a
        // pointer instead of a copy of the path.
        let shared: Arc<Path> = Arc::from(path);
        for occurrence in &document.occurrences {
            match (&occurrence.target, occurrence.kind) {
                (Target::Page(name), _) => {
                    mark(&mut self.page_links, reference_key(name), &shared, add);
                }
                // An `id::` line is where a block gets its id; `block_ids` holds those.
                (Target::Block(_), OccurrenceKind::BlockId) | (Target::Property(_), _) => {}
                (Target::Block(id), _) => mark(&mut self.block_links, id.clone(), &shared, add),
            }
        }
        for site in &document.block_ids {
            let key = SiteKey {
                path: path.to_path_buf(),
                spelling: slashes(path),
                block_start: site.block_start,
            };
            if add {
                self.block_ids
                    .entry(site.id.clone())
                    .or_default()
                    .insert(key);
            } else if let Some(sites) = self.block_ids.get_mut(&site.id) {
                sites.remove(&key);
                if sites.is_empty() {
                    self.block_ids.remove(&site.id);
                }
            }
        }
        for name in &document.property_names {
            mark(&mut self.property_writers, name.clone(), &shared, add);
        }
        if let (Some(title), None) = (&document.title, document.journal) {
            for parent in title_parents(title) {
                mark(&mut self.title_parents, reference_key(parent), &shared, add);
            }
        }
        for line in &document.properties {
            if add {
                let count = self.property_keys.entry(line.key.clone()).or_default();
                if *count == 0 {
                    // A new key can name a new page.
                    self.page_names.clear();
                }
                *count += 1;
                *self
                    .property_values
                    .entry(line.key.clone())
                    .or_default()
                    .entry(line.value.clone())
                    .or_default() += 1;
                continue;
            }
            if let Some(count) = self.property_keys.get_mut(&line.key) {
                *count -= 1;
                if *count == 0 {
                    self.property_keys.remove(&line.key);
                    self.page_names.clear();
                }
            }
            if let Some(values) = self.property_values.get_mut(&line.key) {
                if let Some(count) = values.get_mut(&line.value) {
                    *count -= 1;
                    if *count == 0 {
                        values.remove(&line.value);
                    }
                }
                if values.is_empty() {
                    self.property_values.remove(&line.key);
                }
            }
        }
    }

    /// Bring the name index and the namespaces up to date after the document at `path`,
    /// which was `old`, changed its title, aliases, journal date or emptiness. Only that
    /// document's entries change, unless the document is a file outside the note folders or
    /// such a file shares its title, which decides whether that file gives a page: then every
    /// entry is built again.
    fn update_names(&mut self, path: &Path, old: Option<&IndexedDocument>) {
        let title_key = |document: Option<&IndexedDocument>| {
            document.and_then(|document| document.title.as_deref().map(lookup_key))
        };
        let keys: Vec<String> = [title_key(old), title_key(self.documents.get(path))]
            .into_iter()
            .flatten()
            .collect();
        let shared = self.outside.iter().any(|outside| {
            outside == path
                || title_key(self.documents.get(outside)).is_some_and(|key| keys.contains(&key))
        });
        if shared {
            self.rebuild_names();
            return;
        }
        if let Some(old) = old
            && let Some(title) = &old.title
        {
            self.names
                .remove(&path.to_path_buf(), title, &old.document, old.journal);
        }
        let key = slashes(path);
        self.namespaces.remove(&key);
        let Some(document) = self.documents.get(path) else {
            return;
        };
        let Some(title) = &document.title else {
            return;
        };
        self.names
            .insert(path.to_path_buf(), title, &document.document);
        if let Some(date) = document.journal {
            self.names.insert_journal(path.to_path_buf(), date);
        }
        self.namespaces.replace(NamespaceEntry::new(
            key,
            title.clone(),
            document.aliases.clone(),
        ));
    }

    /// Build name resolution and namespaces from the titles and aliases the documents hold.
    /// Nothing is parsed again.
    fn rebuild_names(&mut self) {
        let mut names = PageNameIndex::with_journal_formats(self.journal_formats.clone());
        let mut entries = Vec::new();
        // A file outside the note folders gives no page when a file in them has its title,
        // or when another file outside them that Logseq reads first has it, as Logseq 0.10.15
        // skips each later file whose title it already holds and `lsg publish` leaves it out.
        let mut taken: BTreeSet<String> = self
            .documents
            .iter()
            .filter(|(path, _)| !self.outside.contains(*path))
            .filter_map(|(_, document)| document.title.as_deref().map(lookup_key))
            .collect();
        let mut outside: Vec<&PathBuf> = self.outside.iter().collect();
        outside.sort_by(|a, b| read_order(&slashes(a), &slashes(b)));
        let skipped: HashSet<&PathBuf> = outside
            .into_iter()
            .filter(|path| {
                let Some(title) = self
                    .documents
                    .get(*path)
                    .and_then(|document| document.title.as_deref())
                else {
                    return false;
                };
                !taken.insert(lookup_key(title))
            })
            .collect();
        for (path, document) in &self.documents {
            let Some(title) = &document.title else {
                continue;
            };
            if skipped.contains(path) {
                continue;
            }
            names.insert(path.clone(), title, &document.document);
            if let Some(date) = document.journal {
                names.insert_journal(path.clone(), date);
            }
            entries.push(NamespaceEntry::new(
                slashes(path),
                title.clone(),
                document.aliases.clone(),
            ));
        }
        self.names = names;
        self.namespaces = NamespaceIndex::build(entries, []);
        self.link_only.clear();
        self.page_names.clear();
    }

    /// The garden root this index was loaded from.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The settings read from `logseq/config.edn`.
    pub fn settings(&self) -> &GardenSettings {
        &self.settings
    }

    /// The journal title and file name formats in use.
    pub fn journal_formats(&self) -> &JournalFormats {
        &self.journal_formats
    }

    /// The document at a path relative to the garden root.
    pub fn document(&self, path: &Path) -> Option<&IndexedDocument> {
        self.documents.get(path)
    }

    /// Every document, by path.
    pub fn documents(&self) -> impl Iterator<Item = &IndexedDocument> {
        self.documents.values()
    }

    /// How many documents the index holds.
    pub fn len(&self) -> usize {
        self.documents.len()
    }

    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }

    /// The paths whose text comes from an editor buffer.
    pub fn buffers(&self) -> impl Iterator<Item = &Path> {
        self.buffers.iter().map(PathBuf::as_path)
    }

    /// Titles, aliases and journal dates of the documents, for lookups this index has no
    /// method for.
    pub fn names(&self) -> &PageNameIndex<PathBuf> {
        &self.names
    }

    /// Namespace parents and children of the documents' titles. An entry's key is its
    /// document's path with `/` separators.
    pub fn namespaces(&self) -> &NamespaceIndex {
        &self.namespaces
    }

    /// The document at `path` and the occurrence at a UTF-8 offset into its source.
    pub fn occurrence_at(
        &self,
        path: &Path,
        offset: usize,
    ) -> Option<(&IndexedDocument, &Occurrence)> {
        let document = self.documents.get(path)?;
        Some((document, document.occurrence_at(offset)?))
    }

    /// What a page name leads to, as Logseq resolves a page reference: a title, then an
    /// alias, then the journal with the date the name spells, ignoring letter case.
    pub fn page_id(&self, name: &str) -> PageId {
        self.page_id_from(name, self.names.link(name))
    }

    /// [`Self::page_id`] as if the documents `without` were not in the garden.
    pub(super) fn page_id_without(&self, name: &str, without: &BTreeSet<PathBuf>) -> PageId {
        if without.is_empty() {
            return self.page_id(name);
        }
        self.page_id_from(
            name,
            self.names.link_where(name, |path| !without.contains(path)),
        )
    }

    fn page_id_from(&self, name: &str, link: Link<'_, PathBuf>) -> PageId {
        match link {
            Link::Page(path) | Link::Generated(path, _, _) => {
                PageId::Document(path.as_path().into())
            }
            Link::Ambiguous => PageId::Ambiguous(reference_key(name).into()),
            Link::Missing => {
                let date = (!has_outer_space(name))
                    .then(|| parse_journal_reference(name, &self.journal_formats))
                    .flatten();
                match date {
                    Some(date) => PageId::Journal(date),
                    None => PageId::Name(reference_key(name).into()),
                }
            }
        }
    }

    /// Whether Logseq has a page named `name`, as its database does when `g h` looks up
    /// `:default-home {:page …}`: a page with a file or an alias, a page that a link, tag or
    /// page-valued property names, a namespace parent of one or of a file's title, a property
    /// key's page, or a page Logseq creates in every graph, such as `Contents`. Letter case is
    /// ignored.
    pub fn knows_page(&self, name: &str) -> bool {
        if matches!(
            self.page_id(name),
            PageId::Document(_) | PageId::Ambiguous(_)
        ) || crate::page_names::built_in_page_title(name).is_some()
        {
            return true;
        }
        let key = lookup_key(name.trim());
        self.link_only_pages()
            .iter()
            .any(|page| lookup_key(&page.name) == key)
            || self
                .property_key_pages()
                .iter()
                .any(|page| lookup_key(page) == key)
            || self.documents.values().any(|document| {
                document.title.as_deref().is_some_and(|title| {
                    crate::page_names::title_parents(title).any(|parent| lookup_key(parent) == key)
                })
            })
    }

    /// The documents a page name leads to: one, none, or several for an ambiguous name.
    pub fn page_documents(&self, name: &str) -> Vec<&IndexedDocument> {
        if has_outer_space(name) {
            return Vec::new();
        }
        self.names
            .candidates(name)
            .iter()
            .filter_map(|path| self.documents.get(path))
            .collect()
    }

    /// Every occurrence in the garden that leads to `page`, with its document, in path and
    /// then source order.
    pub fn occurrences_of_page(&self, page: &PageId) -> Vec<(&IndexedDocument, &Occurrence)> {
        // The written names that lead to the page, and the documents that write them.
        let mut keys = BTreeSet::new();
        let mut paths = BTreeSet::new();
        for (key, writers) in &self.page_links {
            if &self.page_id(key) == page {
                keys.insert(key.as_str());
                paths.extend(writers);
            }
        }
        let mut found = Vec::new();
        for path in paths {
            let Some(document) = self.documents.get(&**path) else {
                continue;
            };
            found.extend(
                document
                    .occurrences
                    .iter()
                    .filter(|occurrence| match &occurrence.target {
                        Target::Page(name) => keys.contains(reference_key(name).as_str()),
                        _ => false,
                    })
                    .map(|occurrence| (document, occurrence)),
            );
        }
        found
    }

    /// Every block that writes an id, in the order Logseq reads them. Logseq gives the id to
    /// the first and a new id to each of the others.
    pub fn block_id_sites(&self, id: &str) -> Vec<BlockLocation<'_>> {
        let Some(sites) = self.block_ids.get(&id.trim().to_ascii_lowercase()) else {
            return Vec::new();
        };
        sites
            .iter()
            .filter_map(|key| {
                let document = self.documents.get(&key.path)?;
                let site = document
                    .block_ids
                    .iter()
                    .find(|site| site.block_start == key.block_start)?;
                Some(BlockLocation { document, site })
            })
            .collect()
    }

    /// The block a block id names: the first of [`Self::block_id_sites`].
    pub fn block(&self, id: &str) -> Option<BlockLocation<'_>> {
        self.block_id_sites(id).into_iter().next()
    }

    /// Every block id that more than one block writes.
    pub fn duplicated_block_ids(&self) -> impl Iterator<Item = &str> {
        self.block_ids
            .iter()
            .filter(|(_, sites)| sites.len() > 1)
            .map(|(id, _)| id.as_str())
    }

    /// Every block reference and block embed of an id, with its document, in path and then
    /// source order.
    pub fn occurrences_of_block(&self, id: &str) -> Vec<(&IndexedDocument, &Occurrence)> {
        let id = id.trim().to_ascii_lowercase();
        let Some(paths) = self.block_links.get(&id) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for path in paths {
            let Some(document) = self.documents.get(&**path) else {
                continue;
            };
            found.extend(
                document
                    .occurrences
                    .iter()
                    .filter(|occurrence| {
                        occurrence.kind != OccurrenceKind::BlockId
                            && occurrence.target == Target::Block(id.clone())
                    })
                    .map(|occurrence| (document, occurrence)),
            );
        }
        found
    }

    /// What an occurrence's target leads to.
    pub fn resolve(&self, target: &Target) -> Resolved<'_> {
        match target {
            Target::Page(name) => Resolved::Page(self.page_id(name)),
            Target::Block(id) => Resolved::Block(self.block(id)),
            Target::Property(key) => Resolved::Property {
                key: key.clone(),
                count: self.property_keys.get(key).copied().unwrap_or(0),
            },
        }
    }

    /// Every property key, in lower case, with the number of lines that write it.
    pub fn property_keys(&self) -> impl Iterator<Item = (&str, usize)> {
        self.property_keys
            .iter()
            .map(|(key, count)| (key.as_str(), *count))
    }

    /// Every value written for a property key, with the number of lines that write it.
    pub fn property_values(&self, key: &str) -> impl Iterator<Item = (&str, usize)> {
        self.property_values
            .get(&key.trim().to_lowercase())
            .into_iter()
            .flatten()
            .map(|(value, count)| (value.as_str(), *count))
    }
}

#[cfg(test)]
mod tests;
