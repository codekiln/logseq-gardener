//! What one document writes: its links, tags, block references, embeds, properties,
//! block ids and links to asset files, each with the source range it occupies.

use std::path::PathBuf;

use super::ASSETS_DIRECTORY;
use crate::ast::{Block, Inline, ListItem, Url};
use crate::block_ids::id_property;
use crate::inline_references::tag_page_name;
use crate::outline::uuid;
use crate::page_names::is_linkable_property;
use crate::property_names::valid_property_name;

/// A range of a document's source, as offsets into its UTF-8 text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceRange {
    pub start: usize,
    /// The offset after the range's last character.
    pub end: usize,
}

impl SourceRange {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Whether the range holds `offset`.
    pub fn contains(&self, offset: usize) -> bool {
        self.start <= offset && offset < self.end
    }

    /// The text of the range in `source`; empty when the range is outside it.
    pub fn text<'a>(&self, source: &'a str) -> &'a str {
        source.get(self.start..self.end).unwrap_or_default()
    }
}

/// What an [`Occurrence`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OccurrenceKind {
    /// `[[Page]]`, also as the target of a labelled link, `[label]([[Page]])`.
    PageLink,
    /// `#tag` or `#[[multi word]]`.
    Tag,
    /// `((uuid))`, also as the target of a labelled link.
    BlockReference,
    /// `{{embed [[Page]]}}`.
    PageEmbed,
    /// `{{embed ((uuid))}}`.
    BlockEmbed,
    /// The key of a `key:: value` line.
    PropertyKey,
    /// A page name written bare in an `alias::`, `aliases::` or `tags::` value.
    PropertyValue,
    /// The value of an `id::`, `custom-id::` or `custom_id::` line.
    BlockId,
}

/// What an [`Occurrence`] points at, as its author wrote it. [`super::GardenIndex::resolve`]
/// finds the page or block.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Target {
    /// A page, by the name written.
    Page(String),
    /// A block, by its id in lower case.
    Block(String),
    /// A property, by its key in lower case.
    Property(String),
}

/// One place where a document names a page, a block or a property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occurrence {
    pub kind: OccurrenceKind,
    /// The whole syntax, such as `[[Page]]`, `#tag` or `{{embed ((uuid))}}`.
    pub range: SourceRange,
    /// The name inside it, such as `Page`, `tag` or the uuid: the text a rename replaces.
    pub name_range: SourceRange,
    pub target: Target,
}

/// One `key:: value` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyLine {
    /// The key in lower case.
    pub key: String,
    pub key_range: SourceRange,
    /// The value without the spaces around it.
    pub value: String,
    pub value_range: SourceRange,
    /// Where the block the line belongs to starts: the start of its bullet's line, before
    /// any indentation, or the properties themselves for the properties before a page's
    /// first bullet.
    pub block_start: usize,
}

/// A block that writes a valid `id::`, `custom-id::` or `custom_id::`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockIdSite {
    /// The id in lower case.
    pub id: String,
    /// The id as written in the property's value.
    pub range: SourceRange,
    /// Where the block starts, as in [`PropertyLine::block_start`].
    pub block_start: usize,
}

/// A link or an image whose destination is a file in the garden's `assets/` folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetLink {
    /// The whole link or image, such as `![photo](../assets/photo.png)`.
    pub range: SourceRange,
    /// The file's path relative to the garden root, such as `assets/photo.png`.
    pub path: PathBuf,
}

/// A link to a file outside the garden's `assets/` folder, written relative to the garden,
/// such as `[plan](../notes/plan.txt)` or `[plan](file:./notes/plan.txt)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLink {
    /// The whole link, such as `[plan](../notes/plan.txt)`.
    pub range: SourceRange,
    /// The file's path relative to the garden root, such as `notes/plan.txt`.
    pub path: PathBuf,
}

/// A Markdown image link, `![label](target)`, with the map of settings Logseq may write right
/// after it, such as the size `{:height 331, :width 397}` that a drag on the image saves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageLink {
    /// The whole image link, the map after it included.
    pub range: SourceRange,
    /// The map after the link, braces included, when the link has one.
    pub map: Option<SourceRange>,
}

/// The path, relative to the garden root, of the asset file a link destination names.
///
/// Logseq reads a destination as a file of the garden's `assets/` folder when it holds no
/// `://` and starts with any run of `.` and `/` followed by `assets`, so `../assets/a.png`,
/// `assets/a.png` and `/assets/a.png` all name `assets/a.png`. Percent escapes are decoded
/// when they spell UTF-8. A destination that names no file, or that climbs out of the
/// folder with `..`, gives `None`.
pub fn asset_file(destination: &str) -> Option<PathBuf> {
    if destination.contains("://") {
        return None;
    }
    let rest = destination
        .trim_start_matches(['.', '/'])
        .strip_prefix(ASSETS_DIRECTORY)?
        .strip_prefix('/')?;
    let decoded = percent_decode(rest);
    let rest = decoded.as_deref().unwrap_or(rest);
    let mut path = PathBuf::from(ASSETS_DIRECTORY);
    for segment in rest.split('/') {
        match segment {
            "" | "." => {}
            ".." => return None,
            name if name.chars().any(char::is_control) => return None,
            name => path.push(name),
        }
    }
    (path.components().count() > 1).then_some(path)
}

/// The path, relative to the garden root, of the file a link destination names when the
/// destination is written relative to the garden, as Logseq 0.10.15 reads it.
///
/// Logseq drops a leading `file:`, then any run of `.` and `/`, and looks for the rest in the
/// graph's folder, whatever page the link is on, so `../notes/plan.txt`, `./notes/plan.txt`,
/// `notes/plan.txt` and `file:./notes/plan.txt` all name `notes/plan.txt`. A destination
/// with another protocol, such as `https:` or `mailto:`, one without a `.`, which names a
/// page, and one that starts with `/` or a Windows drive such as `C:`, which already names a
/// file on the computer, give
/// `None`, as does one that climbs out of the garden with `..` after its first name. Percent
/// escapes are decoded when they spell UTF-8.
pub fn graph_file(destination: &str) -> Option<PathBuf> {
    let rest = destination.strip_prefix("file:").unwrap_or(destination);
    let drive = rest.as_bytes().get(1) == Some(&b':')
        && rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
    if drive || rest.starts_with('/') || rest.starts_with('#') || !rest.contains('.') {
        return None;
    }
    if let Some(colon) = rest.find(':') {
        let protocol = &rest[..colon];
        if protocol.len() >= 2
            && protocol
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_+-.".contains(c))
        {
            return None;
        }
    }
    let rest = rest.trim_start_matches(['.', '/']);
    let decoded = percent_decode(rest);
    let rest = decoded.as_deref().unwrap_or(rest);
    let mut path = PathBuf::new();
    for segment in rest.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if !path.pop() {
                    return None;
                }
            }
            name if name.chars().any(char::is_control) => return None,
            name => path.push(name),
        }
    }
    (path.components().count() > 0).then_some(path)
}

/// `text` with each `%XX` as the byte it spells, or `None` when an escape is malformed or
/// the result is not UTF-8.
pub(super) fn percent_decode(text: &str) -> Option<String> {
    if !text.contains('%') {
        return None;
    }
    let mut decoded = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            decoded.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            decoded.push(byte);
        }
    }
    String::from_utf8(decoded).ok()
}

/// Everything [`extract`] reads from one document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Extracted {
    pub occurrences: Vec<Occurrence>,
    pub properties: Vec<PropertyLine>,
    pub block_ids: Vec<BlockIdSite>,
    pub asset_links: Vec<AssetLink>,
    pub file_links: Vec<FileLink>,
    pub image_links: Vec<ImageLink>,
    pub highlights: Vec<SourceRange>,
    pub macros: Vec<SourceRange>,
    pub block_delimiters: Vec<SourceRange>,
    pub drawers: Vec<SourceRange>,
}

/// Read what a parsed document writes. Occurrences and asset links come back sorted by
/// position. `comma_separated` holds the lower-case keys of the garden's
/// `:property/separated-by-commas`, whose values are read as `tags::` values are.
pub(crate) fn extract(source: &str, blocks: &[Block], comma_separated: &[String]) -> Extracted {
    let mut reader = Reader {
        source,
        comma_separated,
        found: Extracted::default(),
        in_property_value: false,
    };
    reader.blocks(blocks, 0);
    reader
        .found
        .occurrences
        .sort_by_key(|occurrence| (occurrence.range.start, occurrence.range.end));
    reader
        .found
        .asset_links
        .sort_by_key(|link| (link.range.start, link.range.end));
    reader
        .found
        .file_links
        .sort_by_key(|link| (link.range.start, link.range.end));
    reader
        .found
        .image_links
        .sort_by_key(|link| (link.range.start, link.range.end));
    reader.found.highlights.sort();
    reader.found.macros.sort();
    reader.found.block_delimiters.sort();
    reader.found.drawers.sort();
    reader.found
}

struct Reader<'a> {
    source: &'a str,
    comma_separated: &'a [String],
    found: Extracted,
    /// Reading a property value, where a Markdown link to a file names no page.
    in_property_value: bool,
}

impl Reader<'_> {
    fn blocks(&mut self, blocks: &[Block], depth: usize) {
        if depth > 64 {
            return;
        }
        // Where the most recent bullet at this level starts.
        let mut owner = None;
        for block in blocks {
            match block {
                Block::Bullet { inline, span, .. } | Block::Heading { inline, span, .. } => {
                    owner = span.map(|span| span.0);
                    self.inlines(inline, 0, 0);
                }
                Block::Paragraph { inline, .. } | Block::FootnoteDef { inline, .. } => {
                    self.inlines(inline, 0, 0);
                }
                Block::Properties {
                    span: Some(span), ..
                } => self.properties(span.0, span.1, owner.unwrap_or(span.0)),
                Block::Quote { children, span } | Block::Custom { children, span, .. } => {
                    if let Some(span) = span {
                        self.block_delimiters(span.0, span.1);
                    }
                    self.blocks(children, depth + 1);
                }
                Block::Src {
                    span: Some(span), ..
                }
                | Block::Example {
                    span: Some(span), ..
                }
                | Block::Export {
                    span: Some(span), ..
                }
                | Block::CommentBlock {
                    span: Some(span), ..
                } => self.block_delimiters(span.0, span.1),
                Block::Drawer {
                    span: Some(span), ..
                } => self.found.drawers.push(SourceRange::new(span.0, span.1)),
                Block::List { items, .. } => self.list(items, depth + 1),
                Block::Table { header, rows, .. } => {
                    for cell in header.iter().flatten().chain(rows.iter().flatten()) {
                        self.inlines(cell, 0, 0);
                    }
                }
                _ => {}
            }
        }
    }

    fn list(&mut self, items: &[ListItem], depth: usize) {
        if depth > 64 {
            return;
        }
        for item in items {
            self.inlines(&item.name, 0, 0);
            self.blocks(&item.content, depth + 1);
            self.list(&item.items, depth + 1);
        }
    }

    /// Read inline nodes whose spans start counting at `base` in the source.
    fn inlines(&mut self, nodes: &[Inline], base: usize, depth: usize) {
        if depth > 64 {
            return;
        }
        for node in nodes {
            match node {
                Inline::Link {
                    url: Url::PageRef { v },
                    image: false,
                    span: Some(span),
                    ..
                } => self.named(
                    OccurrenceKind::PageLink,
                    base + span.0,
                    base + span.1,
                    "[[",
                    v,
                    "]]",
                ),
                // Logseq names a page after the first plain text of a Markdown link to a
                // file (`get-page-reference` in Logseq 0.10.15's `block.cljs`):
                // `[terminology.md](terminology.md)` refers to the page `terminology.md`. In a
                // property value it names no page, as Logseq 0.10.15's export of the encode
                // garden shows for `source-md:: [Report.md](../assets/Report.md)`.
                Inline::Link {
                    url: Url::File { .. },
                    label,
                    image: false,
                    span: Some(span),
                    ..
                } if !self.in_property_value => {
                    if let Some(Inline::Plain { text, .. }) = label.first() {
                        self.named(
                            OccurrenceKind::PageLink,
                            base + span.0,
                            base + span.1,
                            "[",
                            text,
                            "]",
                        );
                    }
                }
                Inline::Link {
                    url: Url::BlockRef { v },
                    span: Some(span),
                    ..
                } => self.named(
                    OccurrenceKind::BlockReference,
                    base + span.0,
                    base + span.1,
                    "((",
                    v,
                    "))",
                ),
                Inline::NestedLink {
                    content,
                    span: Some(span),
                } => {
                    if let Some(name) = content
                        .strip_prefix("[[")
                        .and_then(|inner| inner.strip_suffix("]]"))
                    {
                        self.named(
                            OccurrenceKind::PageLink,
                            base + span.0,
                            base + span.1,
                            "[[",
                            name,
                            "]]",
                        );
                    }
                }
                Inline::Tag {
                    children,
                    span: Some(span),
                } => self.tag(children, base + span.0, base + span.1),
                Inline::Macro {
                    name,
                    args,
                    span: Some(span),
                } => {
                    self.macro_delimiters(name, base + span.0, base + span.1);
                    if !name.eq_ignore_ascii_case("embed") {
                        continue;
                    }
                    let argument = args.first().map_or("", |argument| argument.trim());
                    let inner = |open: &str, close: &str| {
                        argument
                            .strip_prefix(open)
                            .and_then(|rest| rest.strip_suffix(close))
                    };
                    if let Some(name) = inner("[[", "]]") {
                        self.named(
                            OccurrenceKind::PageEmbed,
                            base + span.0,
                            base + span.1,
                            "[[",
                            name,
                            "]]",
                        );
                    } else if let Some(id) = inner("((", "))") {
                        self.named(
                            OccurrenceKind::BlockEmbed,
                            base + span.0,
                            base + span.1,
                            "((",
                            id,
                            "))",
                        );
                    }
                }
                Inline::Link {
                    url,
                    label,
                    span,
                    image,
                    metadata,
                    ..
                } => {
                    if let (true, Some(span)) = (*image, span) {
                        let range = SourceRange::new(base + span.0, base + span.1);
                        let map = (!metadata.is_empty())
                            .then(|| SourceRange::new(range.end - metadata.len(), range.end))
                            .filter(|map| map.text(self.source) == metadata);
                        self.found.image_links.push(ImageLink { range, map });
                    }
                    let destination = match url {
                        Url::File { v } | Url::Search { v } => Some(v.as_str()),
                        Url::Complex {
                            protocol: None,
                            link,
                        } => link.as_deref(),
                        _ => None,
                    };
                    if let (Some(span), Some(path)) = (span, destination.and_then(asset_file)) {
                        self.found.asset_links.push(AssetLink {
                            range: SourceRange::new(base + span.0, base + span.1),
                            path,
                        });
                    } else if let (Some(span), false) = (span, *image) {
                        // A click on an image shows it in Logseq rather than opening its file,
                        // and a link to a `.md` file is a link to its page. A `file://` link
                        // whose path does not start with `/`, such as `file://./notes/a.txt`,
                        // counts from the graph's folder too.
                        let relative = match url {
                            Url::Search { v } => Some(v.as_str()),
                            Url::Complex {
                                protocol: Some(protocol),
                                link: Some(link),
                            } if protocol.eq_ignore_ascii_case("file") => Some(link.as_str()),
                            _ => None,
                        };
                        if let Some(path) = relative.and_then(graph_file) {
                            self.found.file_links.push(FileLink {
                                range: SourceRange::new(base + span.0, base + span.1),
                                path,
                            });
                        }
                    }
                    self.inlines(label, base, depth + 1);
                }
                Inline::Emphasis {
                    emph,
                    children,
                    span,
                } => {
                    if let (Some(span), "Highlight") = (span, emph.as_str()) {
                        self.highlight(base + span.0, base + span.1);
                    }
                    self.inlines(children, base, depth + 1);
                }
                Inline::Subscript { children, .. } | Inline::Superscript { children, .. } => {
                    self.inlines(children, base, depth + 1)
                }
                _ => {}
            }
        }
    }

    /// Record the opening braces and name of the macro `{{name arguments}}` at `start..end`,
    /// and its closing braces, when the source there holds them. A macro may also be written
    /// with three braces on each side.
    fn macro_delimiters(&mut self, name: &str, start: usize, end: usize) {
        let text = SourceRange::new(start, end).text(self.source);
        let Some(braces) = ["{{{", "{{"]
            .into_iter()
            .find(|open| text.starts_with(open) && text.ends_with(&"}".repeat(open.len())))
        else {
            return;
        };
        let head = braces.len() + name.len();
        if name.is_empty()
            || text.len() < head + braces.len()
            || text.get(braces.len()..head) != Some(name)
        {
            return;
        }
        self.found
            .macros
            .push(SourceRange::new(start, start + head));
        self.found
            .macros
            .push(SourceRange::new(end - braces.len(), end));
    }

    /// Record `#+BEGIN_NAME` and `#+END_NAME` of the block at `start..end`, when the source
    /// there opens with `#+BEGIN_`, in any case. A Markdown quote, `> text`, records nothing.
    /// The options after the name, such as the language of `#+BEGIN_SRC python`, and the
    /// text after the closing name stay outside the tokens.
    fn block_delimiters(&mut self, start: usize, end: usize) {
        let text = SourceRange::new(start, end).text(self.source);
        // After property lines, the parser starts the block at the line's indent.
        let opening = text.len() - text.trim_start_matches([' ', '\t']).len();
        let Some(open) = delimiter(&text[opening..], "#+begin_") else {
            return;
        };
        let at = start + opening;
        self.found
            .block_delimiters
            .push(SourceRange::new(at, at + open));
        let body = text.trim_end_matches(['\n', '\r']);
        let last = body.rfind('\n').map_or(0, |at| at + 1);
        let line = &body[last..];
        let indent = line.len() - line.trim_start().len();
        if last > 0
            && let Some(close) = delimiter(&line[indent..], "#+end_")
        {
            let at = start + last + indent;
            self.found
                .block_delimiters
                .push(SourceRange::new(at, at + close));
        }
    }

    /// Record the highlight `^^text^^` or `==text==` at `start..end`, when the source there
    /// opens and closes with the same delimiter.
    fn highlight(&mut self, start: usize, end: usize) {
        let text = SourceRange::new(start, end).text(self.source);
        let marked = ["^^", "=="]
            .iter()
            .any(|mark| text.len() > 4 && text.starts_with(mark) && text.ends_with(mark));
        if marked {
            self.found.highlights.push(SourceRange::new(start, end));
        }
    }

    /// Record `open name close` written somewhere in `start..end`. The parser's range is
    /// checked against the source, so a range that does not hold the name records nothing.
    fn named(
        &mut self,
        kind: OccurrenceKind,
        start: usize,
        end: usize,
        open: &str,
        name: &str,
        close: &str,
    ) {
        let Some(text) = self.source.get(start..end) else {
            return;
        };
        // The parser unescapes a name, so `[[¯\_(ツ)_/¯]]` names `¯_(ツ)_/¯`, which the source
        // does not hold as written; the name then sits between the first opening and the last
        // closing delimiter.
        let (name_start, name_end) = match text.find(&format!("{open}{name}{close}")) {
            Some(at) => (
                start + at + open.len(),
                start + at + open.len() + name.len(),
            ),
            None => {
                let Some(at) = text.find(open) else {
                    return;
                };
                let Some(stop) = text.rfind(close).filter(|stop| *stop >= at + open.len()) else {
                    return;
                };
                (start + at + open.len(), start + stop)
            }
        };
        let target = match kind {
            OccurrenceKind::BlockReference | OccurrenceKind::BlockEmbed => {
                Target::Block(name.trim().to_ascii_lowercase())
            }
            _ => Target::Page(name.to_owned()),
        };
        self.found.occurrences.push(Occurrence {
            kind,
            range: SourceRange::new(start, end),
            name_range: SourceRange::new(name_start, name_end),
            target,
        });
    }

    fn tag(&mut self, children: &[Inline], start: usize, end: usize) {
        let Some(text) = self.source.get(start..end) else {
            return;
        };
        let Some(written) = text.strip_prefix('#') else {
            return;
        };
        let name = tag_page_name(children);
        if name.is_empty() {
            return;
        }
        let bracketed = written.starts_with("[[") && written.ends_with("]]") && written.len() >= 4;
        let name_range = if bracketed {
            SourceRange::new(start + 3, end - 2)
        } else {
            SourceRange::new(start + 1, end)
        };
        self.found.occurrences.push(Occurrence {
            kind: OccurrenceKind::Tag,
            range: SourceRange::new(start, end),
            name_range,
            target: Target::Page(name),
        });
    }

    /// Read the `key:: value` lines of a properties block that spans `start..end`.
    fn properties(&mut self, start: usize, end: usize, block_start: usize) {
        let Some(text) = self.source.get(start..end) else {
            return;
        };
        let first = self.found.properties.len();
        let mut line_start = start;
        for line in text.split_inclusive('\n') {
            let here = line_start;
            line_start += line.len();
            let content = line.trim_end_matches(['\n', '\r']);
            let indent = content.len() - content.trim_start().len();
            let Some(separator) = content[indent..].find("::").map(|at| at + indent) else {
                continue;
            };
            let after = &content[separator + 2..];
            let key = &content[indent..separator];
            if !(after.is_empty() || after.starts_with([' ', '\t']))
                || key.is_empty()
                || key.contains(char::is_whitespace)
                || !valid_property_name(key)
            {
                continue;
            }
            let value = after.trim();
            let value_start = here + separator + 2 + (after.len() - after.trim_start().len());
            let line = PropertyLine {
                key: key.to_lowercase(),
                key_range: SourceRange::new(here + indent, here + separator),
                value: value.to_owned(),
                value_range: SourceRange::new(value_start, value_start + value.len()),
                block_start,
            };
            self.found.occurrences.push(Occurrence {
                kind: OccurrenceKind::PropertyKey,
                range: line.key_range,
                name_range: line.key_range,
                target: Target::Property(line.key.clone()),
            });
            self.property_value(&line);
            self.found.properties.push(line);
        }
        // The id Logseq reads from the block: `custom-id` before `custom_id` before `id`, and
        // the last line of that key.
        let lines = &self.found.properties[first..];
        let id = ["custom-id", "custom_id", "id"]
            .into_iter()
            .find_map(|key| lines.iter().rev().find(|line| line.key == key))
            .and_then(|line| Some((uuid(&line.value)?, line.value_range)));
        if let Some((id, range)) = id {
            self.found.block_ids.push(BlockIdSite {
                id,
                range,
                block_start,
            });
        }
    }

    fn property_value(&mut self, line: &PropertyLine) {
        if id_property(&line.key) {
            if let Some(id) = uuid(&line.value) {
                self.found.occurrences.push(Occurrence {
                    kind: OccurrenceKind::BlockId,
                    range: line.value_range,
                    name_range: line.value_range,
                    target: Target::Block(id),
                });
            }
            return;
        }
        let value = line.value.as_str();
        let base = line.value_range.start;
        let nodes = lsdoc::inline(value, "markdown");
        self.in_property_value = true;
        self.inlines(&nodes, base, 0);
        self.in_property_value = false;
        // Logseq reads the plain text of these values as page names separated by commas, and
        // reads a value in double quotes as text.
        let quoted = value.len() >= 2 && value.starts_with('"') && value.ends_with('"');
        let listed = |key: &str| {
            let key = key.trim().to_lowercase();
            self.comma_separated.contains(&key)
        };
        if !(is_linkable_property(&line.key) || listed(&line.key)) || quoted {
            return;
        }
        for node in &nodes {
            let Inline::Plain {
                text,
                span: Some(span),
                ..
            } = node
            else {
                continue;
            };
            // A plain node whose text differs from its source, such as one with an escape,
            // gives no reliable ranges.
            if value.get(span.0..span.1) != Some(text.as_str()) {
                continue;
            }
            let mut part_start = span.0;
            for part in text.split([',', '，']) {
                let name = part.trim();
                if !name.is_empty() {
                    let start = base + part_start + (part.len() - part.trim_start().len());
                    let range = SourceRange::new(start, start + name.len());
                    self.found.occurrences.push(Occurrence {
                        kind: OccurrenceKind::PropertyValue,
                        range,
                        name_range: range,
                        target: Target::Page(name.to_owned()),
                    });
                }
                // Both separators are one character; step over the one that ended the part.
                let separator = text[part_start - span.0 + part.len()..]
                    .chars()
                    .next()
                    .map_or(0, char::len_utf8);
                part_start += part.len() + separator;
            }
        }
    }
}

/// The length of `prefix` and the name after it at the start of `text`, where `prefix` is
/// matched in any case and the name runs to the first white space.
fn delimiter(text: &str, prefix: &str) -> Option<usize> {
    let head = text.get(..prefix.len())?;
    if !head.eq_ignore_ascii_case(prefix) {
        return None;
    }
    let name = text[prefix.len()..]
        .find(char::is_whitespace)
        .unwrap_or(text.len() - prefix.len());
    (name > 0).then_some(prefix.len() + name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::parse_document;

    const ID: &str = "66f1a2b0-0000-4000-8000-000000000001";

    #[test]
    fn a_markdown_link_to_a_file_names_the_page_its_label_says() {
        let source = "source-md:: [Report.md](../assets/Report.md)\n\n- see [terminology.md](terminology.md)\n";
        let pages: Vec<(String, String)> = read(source)
            .occurrences
            .into_iter()
            .filter_map(|occurrence| match occurrence.target {
                Target::Page(name) => Some((
                    name,
                    source[occurrence.range.start..occurrence.range.end].to_owned(),
                )),
                _ => None,
            })
            .collect();
        // In a property value the link names no page, as in Logseq's export.
        assert_eq!(
            pages,
            [(
                "terminology.md".to_owned(),
                "[terminology.md](terminology.md)".to_owned()
            )]
        );
    }

    #[test]
    fn a_link_with_an_escape_names_the_page_its_parser_reads() {
        let source = "- see [[¯\\_(ツ)_/¯]]\n";
        let found = read(source);
        let occurrence = &found.occurrences[0];
        assert_eq!(occurrence.target, Target::Page("¯_(ツ)_/¯".to_owned()));
        assert_eq!(
            &source[occurrence.name_range.start..occurrence.name_range.end],
            "¯\\_(ツ)_/¯"
        );
    }

    fn read(source: &str) -> Extracted {
        extract(source, &parse_document(source).blocks, &[])
    }

    /// Each occurrence as its kind, whole text, name text and target.
    fn summary(source: &str) -> Vec<(OccurrenceKind, String, String, Target)> {
        read(source)
            .occurrences
            .into_iter()
            .map(|occurrence| {
                (
                    occurrence.kind,
                    occurrence.range.text(source).to_owned(),
                    occurrence.name_range.text(source).to_owned(),
                    occurrence.target,
                )
            })
            .collect()
    }

    fn page(name: &str) -> Target {
        Target::Page(name.to_owned())
    }

    fn entry(
        kind: OccurrenceKind,
        whole: &str,
        name: &str,
        target: Target,
    ) -> (OccurrenceKind, String, String, Target) {
        (kind, whole.to_owned(), name.to_owned(), target)
    }

    #[test]
    fn reads_links_tags_references_and_embeds_in_nested_blocks() {
        let source = format!(
            "- Parent é [[Fruit/Apple]] and #recipes\n\t- child #[[multi word]] (({ID}))\n\t\t- {{{{embed [[Fruit]]}}}} {{{{embed (({ID}))}}}} [the apple]([[Fruit/Apple]]) **[[Bold]]**\n"
        );
        use OccurrenceKind::*;
        let block = Target::Block(ID.to_owned());
        assert_eq!(
            summary(&source),
            [
                entry(
                    PageLink,
                    "[[Fruit/Apple]]",
                    "Fruit/Apple",
                    page("Fruit/Apple")
                ),
                entry(Tag, "#recipes", "recipes", page("recipes")),
                entry(Tag, "#[[multi word]]", "multi word", page("multi word")),
                entry(BlockReference, &format!("(({ID}))"), ID, block.clone()),
                entry(PageEmbed, "{{embed [[Fruit]]}}", "Fruit", page("Fruit")),
                entry(BlockEmbed, &format!("{{{{embed (({ID}))}}}}"), ID, block),
                entry(
                    PageLink,
                    "[the apple]([[Fruit/Apple]])",
                    "Fruit/Apple",
                    page("Fruit/Apple")
                ),
                entry(PageLink, "[[Bold]]", "Bold", page("Bold")),
            ]
        );
    }

    #[test]
    fn reads_page_and_block_properties() {
        let source = format!(
            "tags:: [[Fruit]], recipes, #sweet\nalias:: Malus, \"quoted\"\n\n- Block\n  id:: {ID}\n  Type:: [[Recipe]] for two\n"
        );
        use OccurrenceKind::*;
        let key = |name: &str| {
            entry(
                PropertyKey,
                name,
                name,
                Target::Property(name.to_lowercase()),
            )
        };
        assert_eq!(
            summary(&source),
            [
                key("tags"),
                entry(PageLink, "[[Fruit]]", "Fruit", page("Fruit")),
                entry(PropertyValue, "recipes", "recipes", page("recipes")),
                entry(Tag, "#sweet", "sweet", page("sweet")),
                key("alias"),
                entry(PropertyValue, "Malus", "Malus", page("Malus")),
                entry(
                    PropertyValue,
                    "\"quoted\"",
                    "\"quoted\"",
                    page("\"quoted\"")
                ),
                key("id"),
                entry(BlockId, ID, ID, Target::Block(ID.to_owned())),
                key("Type"),
                entry(PageLink, "[[Recipe]]", "Recipe", page("Recipe")),
            ]
        );
        let found = read(&source);
        let bullet = source.find("- Block").unwrap();
        assert_eq!(
            found.block_ids,
            [BlockIdSite {
                id: ID.to_owned(),
                range: SourceRange::new(source.find(ID).unwrap(), source.find(ID).unwrap() + 36),
                block_start: bullet,
            }]
        );
        let lines: Vec<_> = found
            .properties
            .iter()
            .map(|line| (line.key.as_str(), line.value.as_str(), line.block_start))
            .collect();
        assert_eq!(
            lines,
            [
                ("tags", "[[Fruit]], recipes, #sweet", 0),
                ("alias", "Malus, \"quoted\"", 0),
                ("id", ID, bullet),
                ("type", "[[Recipe]] for two", bullet),
            ]
        );
    }

    #[test]
    fn leaves_out_code_and_quoted_values() {
        assert_eq!(
            summary("- `[[Not A Link]]` text\n- ```\n  [[Nor This]]\n  ```\n"),
            []
        );
        let quoted = summary("tags:: \"a, b\"\n");
        assert_eq!(quoted.len(), 1, "{quoted:?}");
    }

    #[test]
    fn reads_page_names_in_the_values_of_the_garden_comma_separated_keys() {
        let source =
            "- Book\n  Authors:: Ann Lee, [[Bo Chen]]\n  editor:: Cy Day\n  type:: \"a, b\"\n";
        let found = extract(
            source,
            &parse_document(source).blocks,
            &["authors".to_owned(), "type".to_owned()],
        );
        let names: Vec<(OccurrenceKind, &str)> = found
            .occurrences
            .iter()
            .filter(|occurrence| occurrence.kind != OccurrenceKind::PropertyKey)
            .map(|occurrence| (occurrence.kind, occurrence.range.text(source)))
            .collect();
        assert_eq!(
            names,
            [
                (OccurrenceKind::PropertyValue, "Ann Lee"),
                (OccurrenceKind::PageLink, "[[Bo Chen]]"),
            ]
        );
        // With no keys listed, only the link is a page name.
        let plain = summary(source);
        assert!(
            !plain
                .iter()
                .any(|(kind, ..)| *kind == OccurrenceKind::PropertyValue),
            "{plain:?}"
        );
    }

    /// Each asset link of `source` as its text and the file it names.
    fn assets(source: &str) -> Vec<(String, String)> {
        read(source)
            .asset_links
            .iter()
            .map(|link| {
                (
                    link.range.text(source).to_owned(),
                    link.path.to_string_lossy().replace('\\', "/"),
                )
            })
            .collect()
    }

    #[test]
    fn reads_links_and_images_to_files_in_assets() {
        let found = assets(
            "cover:: ![c](../assets/cover.png)\n\n- ![photo](../assets/photo.png) and [paper](assets/Papers/paper.pdf)\n\t- [a b](../assets/a%20b.png) ![s](/assets/s.png) ![d](./assets/d.png)\n\t- > quoted ![q](../assets/q.png)\n",
        );
        assert_eq!(
            found,
            [
                ("![c](../assets/cover.png)", "assets/cover.png"),
                ("![photo](../assets/photo.png)", "assets/photo.png"),
                (
                    "[paper](assets/Papers/paper.pdf)",
                    "assets/Papers/paper.pdf"
                ),
                ("[a b](../assets/a%20b.png)", "assets/a b.png"),
                ("![s](/assets/s.png)", "assets/s.png"),
                ("![d](./assets/d.png)", "assets/d.png"),
                ("![q](../assets/q.png)", "assets/q.png"),
            ]
            .map(|(text, path)| (text.to_owned(), path.to_owned()))
        );
    }

    #[test]
    fn leaves_out_links_that_name_no_asset_file() {
        assert_eq!(
            assets(
                "- [site](https://example.com/assets/a.png) [page]([[assets/a]]) [note](../pages/Note.md)\n- [up](../assets/../logseq/config.edn) [folder](../assets/) `![code](../assets/code.png)`\n- ```\n  ![fenced](../assets/fenced.png)\n  ```\n"
            ),
            Vec::<(String, String)>::new()
        );
    }

    /// Each file link of `source` as its text and the file it names.
    fn files(source: &str) -> Vec<(String, String)> {
        read(source)
            .file_links
            .iter()
            .map(|link| {
                (
                    link.range.text(source).to_owned(),
                    link.path.to_string_lossy().replace('\\', "/"),
                )
            })
            .collect()
    }

    #[test]
    fn reads_links_to_files_from_the_garden_folder() {
        let found = files(
            "- [plan](../notes/plan.txt) and [same](./notes/plan.txt) [top](notes/a%20b.txt)\n\t- [org](file:./notes/x.org) [url](file://./notes/u.txt) [deep](../../notes/y.csv) [up](../notes/../draft.txt)\n",
        );
        assert_eq!(
            found,
            [
                ("[plan](../notes/plan.txt)", "notes/plan.txt"),
                ("[same](./notes/plan.txt)", "notes/plan.txt"),
                ("[top](notes/a%20b.txt)", "notes/a b.txt"),
                ("[org](file:./notes/x.org)", "notes/x.org"),
                ("[url](file://./notes/u.txt)", "notes/u.txt"),
                ("[deep](../../notes/y.csv)", "notes/y.csv"),
                ("[up](../notes/../draft.txt)", "draft.txt"),
            ]
            .map(|(text, path)| (text.to_owned(), path.to_owned()))
        );
    }

    #[test]
    fn leaves_out_links_that_name_no_file_in_the_garden() {
        assert_eq!(
            files(
                "- [site](https://example.com/a.txt) [mail](mailto:a@b.co) [page](Some Page) [note](../pages/Note.md) [abs](/home/me/a.txt) [home](file:///home/me/a.txt)\n- [asset](../assets/a.pdf) ![image](../images/a.png) [out](notes/../../a.txt) [anchor](#a.b) [drive](C:/Users/me/a.txt)\n"
            ),
            Vec::<(String, String)>::new()
        );
    }

    #[test]
    fn a_destination_names_a_file_in_assets_as_logseq_reads_it() {
        let file = |destination| {
            asset_file(destination).map(|path| path.to_string_lossy().replace('\\', "/"))
        };
        assert_eq!(file("../assets/a.png").as_deref(), Some("assets/a.png"));
        assert_eq!(
            file("../../assets/b/c.png").as_deref(),
            Some("assets/b/c.png")
        );
        assert_eq!(
            file("assets/%E2%9C%93.png").as_deref(),
            Some("assets/✓.png")
        );
        // An escape that spells no UTF-8 stays as written.
        assert_eq!(file("assets/100%.png").as_deref(), Some("assets/100%.png"));
        assert_eq!(file("assets://a.png"), None);
        assert_eq!(file("assetsfolder/a.png"), None);
        assert_eq!(file("../pages/assets/a.png"), None);
        assert_eq!(file("../assets"), None);
    }

    #[test]
    fn every_block_that_writes_an_id_is_a_site() {
        let source = format!("- a\n  id:: {ID}\n- b\n  id:: {ID}\n- c\n  id:: not-a-uuid\n");
        let sites = read(&source).block_ids;
        let starts: Vec<_> = sites.iter().map(|site| site.block_start).collect();
        assert_eq!(
            starts,
            [source.find("- a").unwrap(), source.find("- b").unwrap()]
        );
    }
}
