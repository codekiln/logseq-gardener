//! What an editor shows when the pointer rests on a link: a summary of the page or block.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::namespace_macros::NamespacePage;
use super::planning_dates::planning_date_at;
use super::{
    BlockLocation, GardenIndex, IndexedDocument, PageId, SourceRange, Subject, Target, slashes,
};
use crate::ast::Block;
use crate::garden_settings::HierarchyRows;
use crate::outline::Outline;
use crate::page_names::{page_alias_spellings, remove_boundary_slashes};
use crate::page_properties::is_hidden_block_property;

/// How many lines of a page or a block a summary shows.
pub const SUMMARY_LINES: usize = 5;

/// How many pages under a page a summary lists before it says how many more there are.
pub const SUMMARY_HIERARCHY_ROWS: usize = 20;

/// How many child blocks a block's summary lists before it says how many more there are.
pub const SUMMARY_CHILD_ROWS: usize = 10;

/// A page, as a hover shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageSummary {
    /// The page's title, or the name as written for a page without a file.
    pub title: String,
    /// The page's file, or the file Logseq would create, relative to the garden root.
    pub path: Option<PathBuf>,
    /// Whether the index holds a document at `path`.
    pub exists: bool,
    /// The names in the page's `alias::` property, as written.
    pub aliases: Vec<String>,
    /// The first lines of the page after its properties, as written.
    pub first_lines: Vec<String>,
    /// How many places name the page, as [`GardenIndex::references`] lists them without the
    /// declaration.
    pub references: usize,
    /// The pages under the page's namespace, as Logseq's Hierarchy section lists them,
    /// including pages that only links name.
    pub hierarchy: Vec<NamespacePage>,
}

/// A block, as a hover shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockSummary {
    /// The file that holds the block, relative to the garden root.
    pub path: PathBuf,
    /// The title of the page that holds the block.
    pub page: Option<String>,
    /// The first line of each parent block, outermost first.
    pub parents: Vec<String>,
    /// The block's lines without indentation, its dash and the properties Logseq hides.
    pub text: Vec<String>,
    /// The first line of each block under the block that Logseq's preview shows, in
    /// document order, with its depth below the block: 0 for a child. A collapsed block's
    /// children stay hidden, as in Logseq. At most [`SUMMARY_CHILD_ROWS`] blocks.
    pub children: Vec<(usize, String)>,
    /// How many more blocks Logseq's preview shows than `children` lists.
    pub more_children: usize,
    /// How many blocks hold a block reference or block embed of the block, as Logseq counts
    /// `:block/_refs`.
    pub references: usize,
}

/// What a hover shows for the occurrence under the pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Summary {
    Page(PageSummary),
    /// A name that several pages answer to, with the title and path of each.
    Ambiguous(Vec<(String, PathBuf)>),
    Block(BlockSummary),
    /// A block id that no block writes.
    MissingBlock,
}

fn count(n: usize) -> String {
    match n {
        0 => "No references".to_owned(),
        1 => "1 reference".to_owned(),
        n => format!("{n} references"),
    }
}

impl Summary {
    /// The summary as Markdown. Paths use `/` on every system.
    pub fn markdown(&self) -> String {
        match self {
            Self::Page(page) => {
                let mut parts = vec![format!("**{}**", page.title)];
                if !page.aliases.is_empty() {
                    parts.push(format!("Aliases: {}", page.aliases.join(", ")));
                }
                if let (false, Some(path)) = (page.exists, &page.path) {
                    parts.push(format!(
                        "This page has no file. Go to definition opens `{}`.",
                        slashes(path)
                    ));
                }
                parts.push(count(page.references));
                if !page.first_lines.is_empty() {
                    parts.push("---".to_owned());
                    parts.push(page.first_lines.join("\n"));
                }
                if !page.hierarchy.is_empty() {
                    parts.push("---".to_owned());
                    parts.push(hierarchy_markdown(&page.hierarchy));
                }
                parts.join("\n\n")
            }
            Self::Ambiguous(pages) => {
                let mut text = "Several pages answer to this name:\n".to_owned();
                for (title, path) in pages {
                    text.push_str(&format!("\n- **{title}** in `{}`", slashes(path)));
                }
                text
            }
            Self::Block(block) => {
                let page = block.page.clone().unwrap_or_else(|| slashes(&block.path));
                let mut trail = vec![format!("**{page}**")];
                trail.extend(block.parents.iter().cloned());
                let mut parts = vec![trail.join(" › "), block.text.join("\n")];
                if !block.children.is_empty() {
                    parts.push(children_markdown(&block.children, block.more_children));
                }
                parts.push(count(block.references));
                parts.join("\n\n")
            }
            Self::MissingBlock => "No block has this id.".to_owned(),
        }
    }
}

/// The pages under a page as a nested list of labels, after a `Hierarchy` heading, cut
/// after [`SUMMARY_HIERARCHY_ROWS`] rows.
fn hierarchy_markdown(pages: &[NamespacePage]) -> String {
    let mut text = "Hierarchy\n".to_owned();
    for page in pages.iter().take(SUMMARY_HIERARCHY_ROWS) {
        text.push_str(&format!("\n{}- {}", "  ".repeat(page.depth), page.label));
    }
    match pages.len().saturating_sub(SUMMARY_HIERARCHY_ROWS) {
        0 => {}
        1 => text.push_str("\n\n1 more page"),
        more => text.push_str(&format!("\n\n{more} more pages")),
    }
    text
}

/// The blocks under a block as a nested list, followed by how many more blocks there are.
fn children_markdown(children: &[(usize, String)], more: usize) -> String {
    let mut text = children
        .iter()
        .map(|(depth, line)| {
            // A child's first line that opens a code fence would turn the rest of the hover
            // into code, so its backticks show as written.
            let line = if line.starts_with("```") || line.starts_with("~~~") {
                line.replace('`', "\\`").replace('~', "\\~")
            } else {
                line.clone()
            };
            format!("{}- {line}", "  ".repeat(*depth))
        })
        .collect::<Vec<_>>()
        .join("\n");
    match more {
        0 => {}
        1 => text.push_str("\n\n1 more block"),
        more => text.push_str(&format!("\n\n{more} more blocks")),
    }
    text
}

/// The lines of a document that write a property Logseq hides, such as `id::`.
pub(super) fn hidden_lines(document: &IndexedDocument) -> BTreeSet<usize> {
    document
        .properties
        .iter()
        .filter(|line| is_hidden_block_property(&line.key))
        .map(|line| document.lines.position(line.key_range.start).line)
        .collect()
}

/// A line of a block without the block's indentation and its dash. `indent` is how much
/// white space starts the block's first line.
fn without_bullet(line: &str, indent: usize, first: bool) -> &str {
    let space = line.len() - line.trim_start().len();
    let line = &line[space.min(indent)..];
    if first {
        let line = line.strip_prefix('-').unwrap_or(line);
        line.strip_prefix(' ').unwrap_or(line)
    } else {
        let line = line.strip_prefix(' ').unwrap_or(line);
        line.strip_prefix(' ').unwrap_or(line)
    }
}

fn line_text(document: &IndexedDocument, line: usize) -> &str {
    let (start, end) = document.lines.line_range(line, document.source());
    &document.source()[start..end]
}

fn indent_of(document: &IndexedDocument, line: usize) -> usize {
    let text = line_text(document, line);
    text.len() - text.trim_start().len()
}

/// The lines of the block that starts at `block_start`, without indentation, its dash, the
/// properties Logseq hides and trailing blank lines. `position` is the block's place in
/// `outline`.
fn block_lines(
    document: &IndexedDocument,
    outline: &Outline,
    position: Option<usize>,
    block_start: usize,
) -> Vec<String> {
    let hidden = hidden_lines(document);
    numbered_block_lines(document, outline, position, block_start, &hidden)
        .into_iter()
        .map(|(_, text)| text)
        .collect()
}

/// [`block_lines`], each with its line number in the document. `hidden` holds the lines
/// that [`hidden_lines`] gives for the document.
pub(super) fn numbered_block_lines(
    document: &IndexedDocument,
    outline: &Outline,
    position: Option<usize>,
    block_start: usize,
    hidden: &BTreeSet<usize>,
) -> Vec<(usize, String)> {
    let line_of = |offset: usize| document.lines.position(offset).line;
    let first = line_of(block_start);
    // A block ends where the next bullet of the outline starts.
    let end = position
        .and_then(|position| outline.blocks.get(position + 1)?.start)
        .map_or_else(
            || match position {
                Some(_) => document.lines.line_count(),
                None => first + 1,
            },
            line_of,
        );
    let indent = indent_of(document, first);
    let mut text: Vec<(usize, String)> = (first..end.max(first + 1))
        .filter(|line| !hidden.contains(line))
        .map(|line| {
            let text = without_bullet(line_text(document, line), indent, line == first);
            (line, text.to_owned())
        })
        .collect();
    while text.last().is_some_and(|(_, line)| line.trim().is_empty()) {
        text.pop();
    }
    text
}

/// The blocks under the block at `position` that Logseq's preview shows, in document
/// order, each with its depth below the block, 0 for a child. A collapsed block's
/// children are hidden, the block's own included, as Logseq's `blocks-container` hides them.
pub(super) fn shown_children(outline: &Outline, position: usize) -> Vec<(usize, usize)> {
    let base = outline.blocks[position].depth;
    let mut shown = Vec::new();
    // The depth below which a collapsed block hides what follows.
    let mut hidden_below = outline.blocks[position].collapsed.then_some(base);
    for (index, block) in outline.blocks.iter().enumerate().skip(position + 1) {
        if block.depth <= base {
            break;
        }
        if hidden_below.is_some_and(|depth| block.depth > depth) {
            continue;
        }
        shown.push((block.depth - base - 1, index));
        hidden_below = block.collapsed.then_some(block.depth);
    }
    shown
}

impl GardenIndex {
    /// A summary of the page a name leads to.
    pub fn page_summary(&self, name: &str) -> Summary {
        let page = self.page_id(name);
        let references = self.references(&Subject::Page(page.clone()), false).len();
        let document = match &page {
            PageId::Document(path) => self.documents.get(&**path),
            PageId::Ambiguous(_) => {
                return Summary::Ambiguous(
                    self.page_documents(name)
                        .into_iter()
                        .map(|document| {
                            (
                                document.title.clone().unwrap_or_default(),
                                document.path().to_path_buf(),
                            )
                        })
                        .collect(),
                );
            }
            _ => None,
        };
        let Some(document) = document else {
            let path = self.new_page_path(name);
            return Summary::Page(PageSummary {
                title: match page {
                    PageId::Journal(date) => self.journal_formats.title.format(date),
                    _ => remove_boundary_slashes(name).to_owned(),
                },
                exists: path
                    .as_ref()
                    .is_some_and(|path| self.documents.contains_key(path)),
                path,
                aliases: Vec::new(),
                first_lines: Vec::new(),
                references,
                hierarchy: match page {
                    PageId::Journal(_) => Vec::new(),
                    _ => self.hierarchy_rows(remove_boundary_slashes(name)),
                },
            });
        };
        let title = document.title.clone().unwrap_or_default();
        let after_properties = match document.document.parsed.blocks.first() {
            Some(Block::Properties {
                span: Some(span), ..
            }) => span.1,
            _ => 0,
        };
        let hidden = hidden_lines(document);
        let first = document.lines.position(after_properties).line;
        let first_lines = (first..document.lines.line_count())
            .filter(|line| !hidden.contains(line))
            .filter(|line| {
                document.lines.line_range(*line, document.source()).0 >= after_properties
            })
            .map(|line| line_text(document, line))
            .filter(|text| !text.trim().is_empty())
            .take(SUMMARY_LINES)
            .map(str::to_owned)
            .collect();
        Summary::Page(PageSummary {
            aliases: page_alias_spellings(&document.document, &title),
            hierarchy: self.hierarchy_rows(&title),
            title,
            path: Some(document.path().to_path_buf()),
            exists: true,
            first_lines,
            references,
        })
    }

    /// The pages under `name` that a page's hover lists. With `:lsg/hierarchy-rows
    /// :with-files`, only the pages that have a file, each labelled by its path below `name`.
    pub(super) fn hierarchy_rows(&self, name: &str) -> Vec<NamespacePage> {
        let pages = self.namespace_tree(name).pages;
        match self.settings.hierarchy_rows {
            HierarchyRows::Logseq => pages,
            HierarchyRows::WithFiles => {
                let base = name.split('/').count();
                pages
                    .into_iter()
                    .filter(|page| page.path.is_some())
                    .map(|page| NamespacePage {
                        label: page
                            .name
                            .split('/')
                            .skip(base)
                            .collect::<Vec<_>>()
                            .join("/"),
                        depth: 0,
                        ..page
                    })
                    .collect()
            }
        }
    }

    /// A summary of the block Logseq gives an id.
    pub fn block_summary(&self, id: &str) -> Summary {
        let Some(BlockLocation { document, site }) = self.block(id) else {
            return Summary::MissingBlock;
        };
        let outline = Outline::from_blocks(&document.document.parsed.blocks);
        let position = outline
            .blocks
            .iter()
            .position(|block| block.start == Some(site.block_start));
        let mut text = block_lines(document, &outline, position, site.block_start);
        if text.len() > SUMMARY_LINES {
            text.truncate(SUMMARY_LINES);
            text.push("…".to_owned());
        }
        let line_of = |offset: usize| document.lines.position(offset).line;
        let mut parents: Vec<String> = position
            .into_iter()
            .flat_map(|position| outline.ancestors(position))
            .filter_map(|parent| outline.blocks[parent].start)
            .map(|start| {
                let line = line_of(start);
                without_bullet(line_text(document, line), indent_of(document, line), true)
                    .to_owned()
            })
            .collect();
        parents.reverse();
        let shown = position.map_or_else(Vec::new, |position| shown_children(&outline, position));
        let more_children = shown.len().saturating_sub(SUMMARY_CHILD_ROWS);
        let children = shown
            .into_iter()
            .take(SUMMARY_CHILD_ROWS)
            .filter_map(|(depth, child)| {
                let line = line_of(outline.blocks[child].start?);
                let text =
                    without_bullet(line_text(document, line), indent_of(document, line), true);
                Some((depth, text.trim_end().to_owned()))
            })
            .collect();
        Summary::Block(BlockSummary {
            path: document.path().to_path_buf(),
            page: document.title.clone(),
            parents,
            text,
            children,
            more_children,
            references: self.referencing_blocks(&site.id),
        })
    }

    /// The lines of the block Logseq gives an id, as [`BlockSummary::text`] holds them
    /// before it is shortened. `None` when no block writes the id.
    pub(super) fn block_text(&self, id: &str) -> Option<Vec<String>> {
        let BlockLocation { document, site } = self.block(id)?;
        let outline = Outline::from_blocks(&document.document.parsed.blocks);
        let position = outline
            .blocks
            .iter()
            .position(|block| block.start == Some(site.block_start));
        Some(block_lines(document, &outline, position, site.block_start))
    }

    /// The range of the occurrence at an offset of a document and a summary of the page or
    /// block it names. In a planning date outside any occurrence, the range from `<` through
    /// `>` and a summary of the journal of its day. On a property key, a summary of its
    /// [`Self::property_page`]. `None` in plain text and on a property key when property
    /// pages are off.
    pub fn summary_at(&self, path: &Path, offset: usize) -> Option<(SourceRange, Summary)> {
        self.summary_in(self.documents.get(path)?, offset)
    }

    /// [`Self::summary_at`] in a document, which may be one [`Self::detached`] made.
    pub fn summary_in(
        &self,
        document: &IndexedDocument,
        offset: usize,
    ) -> Option<(SourceRange, Summary)> {
        let Some(occurrence) = document.occurrence_at(offset) else {
            let (range, date) = planning_date_at(document.source(), offset)?;
            return Some((range, self.page_summary(&self.journal_title(date))));
        };
        let summary = match &occurrence.target {
            Target::Page(name) => self.page_summary(name),
            Target::Block(id) => self.block_summary(id),
            Target::Property(key) => self.page_summary(&self.property_page(key)?),
        };
        Some((occurrence.range, summary))
    }
}
