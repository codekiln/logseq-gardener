//! Blocks as text, OPML or HTML, as Logseq 0.10.15's Copy / Export as.. dialog writes them.
//!
//! Logseq builds the selected blocks' text with `tree->file-content`, parses it with mldoc and
//! hands the parse to one of three exporters in `frontend/handler/export/`: `text.cljs`,
//! `opml.cljs` and `html.cljs`, with the steps they share in `common.cljs`
//! (<https://github.com/logseq/logseq/tree/0.10.15/src/main/frontend/handler/export>). This
//! module does the same over lsdoc's parse, which has mldoc's shapes, and keeps the names of
//! Logseq's functions in its comments so a reader can check one against the other.
//!
//! Two differences are on purpose. The OPML and HTML exporters escape `&`, `<` and `>` in
//! text, where Logseq's `hiccups` leaves text as it is and so writes XML that fails to parse
//! when a block holds `<`. And a Markdown list inside a block becomes a nested `<ul>` in HTML,
//! where Logseq's zipper fails on it.

use serde_json::Value;

use crate::ast::{Block, Inline, ListItem, Url};

/// The format the dialog shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Text,
    Opml,
    Html,
}

impl ExportFormat {
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "text" => Some(Self::Text),
            "opml" => Some(Self::Opml),
            "html" => Some(Self::Html),
            _ => None,
        }
    }
}

/// The text exporter's indentation style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IndentStyle {
    /// Tabs and a `-` before each block, Logseq's default.
    #[default]
    Dashes,
    /// Tabs without the `-`.
    Spaces,
    /// No indentation: each block's text on its own lines.
    NoIndent,
}

impl IndentStyle {
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "dashes" => Some(Self::Dashes),
            "spaces" => Some(Self::Spaces),
            "no-indent" => Some(Self::NoIndent),
            _ => None,
        }
    }
}

/// The dialog's options. Text reads them all; OPML and HTML read the remove options other
/// than `remove_properties`, and `level`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportOptions {
    pub indent_style: IndentStyle,
    /// `[[text]] -> text`.
    pub remove_page_refs: bool,
    pub remove_emphasis: bool,
    pub remove_tags: bool,
    pub remove_properties: bool,
    pub newline_after_block: bool,
    /// `level <= N`; `None` for `all`.
    pub level: Option<u32>,
}

/// Where the exporters find what a block reference or an embed shows.
pub trait ExportSource {
    /// The block with the id, in lower case, and its children, as `tree->file-content` writes
    /// them with the block at level 1.
    fn block_content(&self, id: &str) -> Option<String>;
    /// The text of the file of the page a name leads to.
    fn page_content(&self, name: &str) -> Option<String>;
}

/// An [`ExportSource`] that finds nothing, for blocks with no references.
pub struct NoSource;

impl ExportSource for NoSource {
    fn block_content(&self, _id: &str) -> Option<String> {
        None
    }
    fn page_content(&self, _name: &str) -> Option<String> {
        None
    }
}

/// How many embeds deep the exporters replace, as `replace-block&page-reference&embed` stops
/// at an `:embed-depth` of 5.
const EMBED_DEPTH: usize = 5;

/// How many rounds `replace-block-references-until-stable` takes before it stops. Logseq keeps
/// going while a reference is replaced, so a block that refers to itself never ends there.
const REFERENCE_ROUNDS: usize = 16;

/// `content`, the selected blocks as [`tree_content`] writes them, in `format`.
pub fn export_blocks(
    content: &str,
    format: ExportFormat,
    options: &ExportOptions,
    source: &dyn ExportSource,
) -> String {
    let ast = parse(content);
    let mut replace = Replace {
        source,
        current_level: 1,
    };
    let level = options.level.filter(|&n| n > 0);
    let ast = match format {
        // The text exporter replaces first and then keeps the levels; the others keep the
        // levels first.
        ExportFormat::Text => {
            let ast = replace.all(ast);
            match level {
                Some(n) => keep_only_level(ast, n),
                None => ast,
            }
        }
        _ => {
            let ast = match level {
                Some(n) => keep_only_level(ast, n),
                None => ast,
            };
            replace.all(ast)
        }
    };
    let no_indent = format == ExportFormat::Text && options.indent_style == IndentStyle::NoIndent;
    let ast: Vec<B> = if no_indent {
        ast.into_iter().map(heading_to_paragraph).collect()
    } else {
        ast
    };
    let walk = Walk {
        remove_emphasis: options.remove_emphasis,
        remove_page_refs: options.remove_page_refs,
        remove_tags: options.remove_tags,
        remove_prefix_spaces: no_indent,
    };
    let ast: Vec<B> = ast
        .into_iter()
        .map(|block| walk.block(block, true))
        .collect();
    match format {
        ExportFormat::Text => Text::new(options).export(&ast),
        ExportFormat::Opml => opml(&ast),
        ExportFormat::Html => html(&ast),
    }
}

/// The blocks that start at `starts`, byte offsets of their bullets in `source`, with their
/// children, as Logseq's `root-block-uuids->content` writes the selected top-level blocks:
/// each at level 1, children indented with a tab, the text of each block trimmed and its
/// later lines indented two spaces past the dash, and the blocks joined by a newline. A block
/// inside another selected block is left out, since its parent brings it. `None` when an
/// offset starts no block.
pub fn tree_content(source: &str, starts: &[usize]) -> Option<String> {
    let bullets = bullets(source);
    let mut roots = Vec::new();
    for &start in starts {
        roots.push(bullets.iter().position(|bullet| bullet.start == start)?);
    }
    roots.sort_unstable();
    roots.dedup();
    let mut blocks = Vec::new();
    let mut covered_until = 0;
    for root in roots {
        if root < covered_until {
            continue;
        }
        let end = subtree_end(&bullets, root);
        covered_until = end;
        let base = bullets[root].level;
        let text: Vec<String> = bullets[root..end]
            .iter()
            .map(|bullet| transform_content(source, bullet, bullet.level - base + 1))
            .collect();
        blocks.push(text.join("\n").trim_end_matches('\n').to_owned());
    }
    Some(blocks.join("\n"))
}

/// The block at `start` and its children, as [`tree_content`] writes one block.
pub fn block_tree_content(source: &str, start: usize) -> Option<String> {
    tree_content(source, &[start])
}

/// A bullet of a page's source: where it starts and ends, and its level in the outline.
struct Bullet {
    start: usize,
    end: usize,
    level: usize,
}

/// The bullets of `source`, each with its level counted as [`crate::outline::Outline`]
/// counts depth, and its text running to the next bullet or the end.
fn bullets(source: &str) -> Vec<Bullet> {
    let parsed = lsdoc::parse_to_projection(source);
    let mut found: Vec<(usize, u32)> = Vec::new();
    for block in &parsed.blocks {
        if let Block::Bullet {
            level,
            span: Some(span),
            ..
        } = block
        {
            found.push((span.0, *level));
        }
    }
    let mut levels: Vec<u32> = Vec::new();
    let mut bullets = Vec::new();
    for (index, &(start, level)) in found.iter().enumerate() {
        while levels.last().is_some_and(|&previous| previous >= level) {
            levels.pop();
        }
        levels.push(level);
        let end = found.get(index + 1).map_or(source.len(), |next| next.0);
        bullets.push(Bullet {
            start,
            end,
            level: levels.len(),
        });
    }
    bullets
}

fn subtree_end(bullets: &[Bullet], root: usize) -> usize {
    let level = bullets[root].level;
    bullets[root + 1..]
        .iter()
        .position(|bullet| bullet.level <= level)
        .map_or(bullets.len(), |offset| root + 1 + offset)
}

/// One block as `transform-content` writes it at `level`: tabs, a dash, and the block's
/// text with its later lines indented past the dash.
fn transform_content(source: &str, bullet: &Bullet, level: usize) -> String {
    let text = &source[bullet.start..bullet.end];
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("");
    let indent = &first[..first.len() - first.trim_start().len()];
    let first = first.trim_start();
    let first = first.strip_prefix('-').unwrap_or(first);
    let first = first.strip_prefix(' ').unwrap_or(first);
    let rest: Vec<&str> = lines
        .map(|line| match line.strip_prefix(indent) {
            Some(line) => line
                .strip_prefix("  ")
                .unwrap_or(line.trim_start_matches(' ')),
            None => line.trim_start(),
        })
        .collect();
    let content = std::iter::once(first)
        .chain(rest)
        .collect::<Vec<_>>()
        .join("\n");
    let content = content.trim();
    let tabs = "\t".repeat(level - 1);
    if content.is_empty() {
        return format!("{tabs}-");
    }
    let spaces = format!("\n{tabs}  ");
    format!(
        "{tabs}- {}",
        content.lines().collect::<Vec<_>>().join(&spaces)
    )
}

// ---------------------------------------------------------------------------------------
// The parse, in mldoc's shapes

/// A block of mldoc's parse, as the exporters read it.
#[derive(Debug, Clone)]
enum B {
    /// mldoc's `Heading`: a bullet, or a heading line without one.
    Heading {
        level: usize,
        size: Option<u32>,
        marker: Option<String>,
        priority: Option<String>,
        title: Vec<Inline>,
    },
    /// `origin_heading` is the meta `replace-Heading-with-Paragraph` leaves.
    Paragraph {
        inline: Vec<Inline>,
        origin_heading: bool,
    },
    List(Vec<Item>),
    /// A block's properties, mldoc's `Property_Drawer`.
    PropertyDrawer(Vec<(String, String)>),
    Src {
        lang: Option<String>,
        lines: Vec<String>,
    },
    Quote(Vec<B>),
    Example(Vec<String>),
    DisplayedMath(String),
    LatexEnv {
        name: String,
        content: String,
    },
    Drawer {
        name: String,
        lines: Vec<String>,
    },
    FootnoteDef {
        name: String,
        inline: Vec<Inline>,
    },
    Hr,
    Table {
        header: Option<Vec<Vec<Inline>>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    Comment(String),
    RawHtml(String),
    Hiccup(String),
    /// A block the exporters leave out, such as a directive or a callout.
    Skip,
}

#[derive(Debug, Clone)]
struct Item {
    number: Option<u32>,
    checkbox: Option<bool>,
    content: Vec<B>,
    items: Vec<Item>,
}

/// mldoc's parse of `content`, without the page's properties (`Properties-block-ast?`).
fn parse(content: &str) -> Vec<B> {
    let parsed = lsdoc::parse_to_projection(content);
    let mut seen_heading = false;
    let mut blocks = Vec::new();
    for block in parsed.blocks {
        if matches!(block, Block::Bullet { .. } | Block::Heading { .. }) {
            seen_heading = true;
        }
        if let Block::Properties { props, .. } = &block {
            // Properties before any block are the page's, which mldoc calls `Properties` and
            // the exporters leave out; after a block, they are its property drawer.
            if !seen_heading {
                continue;
            }
            blocks.push(B::PropertyDrawer(
                props.iter().map(|p| (p.0.clone(), p.1.clone())).collect(),
            ));
            continue;
        }
        blocks.push(convert(block, content));
    }
    blocks
}

fn convert(block: Block, source: &str) -> B {
    match block {
        Block::Bullet {
            level,
            size,
            inline,
            marker,
            priority,
            ..
        }
        | Block::Heading {
            level,
            size,
            inline,
            marker,
            priority,
            ..
        } => B::Heading {
            level: level as usize,
            size,
            marker,
            priority,
            title: inline,
        },
        // A blank line, which mldoc reads as a `Paragraph_Sep` that adds no text.
        Block::Paragraph { inline, .. }
            if inline.iter().all(|inline| match inline {
                Inline::Plain { text, .. } => text.trim().is_empty(),
                Inline::Break { .. } | Inline::HardBreak { .. } => true,
                _ => false,
            }) =>
        {
            B::Skip
        }
        Block::Paragraph { inline, .. } => B::Paragraph {
            inline,
            origin_heading: false,
        },
        Block::List { items, .. } => B::List(items.into_iter().map(|i| item(i, source)).collect()),
        Block::Src { lang, code, .. } => B::Src {
            lang: (!lang.is_empty()).then_some(lang),
            lines: code.split_inclusive('\n').map(str::to_owned).collect(),
        },
        Block::Quote { children, .. } => {
            B::Quote(children.into_iter().map(|b| convert(b, source)).collect())
        }
        Block::Example { code, .. } => B::Example(code.lines().map(str::to_owned).collect()),
        Block::DisplayedMath { text, .. } => B::DisplayedMath(text),
        Block::LatexEnv { name, content, .. } => B::LatexEnv { name, content },
        Block::Drawer { name, span, .. } => {
            // lsdoc keeps a drawer's name only, so its lines come from the source.
            let lines = span
                .and_then(|span| source.get(span.0..span.1))
                .map(|text| {
                    let lines: Vec<&str> = text.lines().map(str::trim).collect();
                    let inner = lines.len().saturating_sub(1);
                    lines
                        .get(1..inner)
                        .unwrap_or_default()
                        .iter()
                        .map(|line| (*line).to_owned())
                        .collect()
                })
                .unwrap_or_default();
            B::Drawer { name, lines }
        }
        Block::FootnoteDef { name, inline, .. } => B::FootnoteDef { name, inline },
        Block::Hr { .. } => B::Hr,
        Block::Table { header, rows, .. } => B::Table { header, rows },
        Block::Comment { text, .. } => B::Comment(text),
        Block::RawHtml { text, .. } => B::RawHtml(text),
        Block::Hiccup { v, .. } => B::Hiccup(v),
        Block::Properties { props, .. } => {
            B::PropertyDrawer(props.iter().map(|p| (p.0.clone(), p.1.clone())).collect())
        }
        _ => B::Skip,
    }
}

fn item(item: ListItem, source: &str) -> Item {
    Item {
        number: if item.ordered { item.number } else { None },
        checkbox: item.checkbox,
        content: item
            .content
            .into_iter()
            .map(|b| convert(b, source))
            .collect(),
        items: item
            .items
            .into_iter()
            .map(|i| self::item(i, source))
            .collect(),
    }
}

// ---------------------------------------------------------------------------------------
// common.cljs: references, embeds, levels and the inline changes

struct Replace<'a> {
    source: &'a dyn ExportSource,
    /// `[:replace-ref-embed :current-level]`: the level of the last heading seen.
    current_level: usize,
}

impl Replace<'_> {
    /// `replace-block&page-reference&embed`.
    fn all(&mut self, blocks: Vec<B>) -> Vec<B> {
        let mut out = Vec::new();
        for block in blocks {
            self.one(block, 0, &mut out);
        }
        out
    }

    fn one(&mut self, block: B, depth: usize, out: &mut Vec<B>) {
        let block = self.references_until_stable(block);
        if depth >= EMBED_DEPTH {
            out.push(block);
            return;
        }
        let (blocks, replaced) = self.embeds(block);
        if replaced {
            for block in blocks {
                self.one(block, depth + 1, out);
            }
        } else {
            out.extend(blocks);
        }
    }

    /// `replace-block-references-until-stable`.
    fn references_until_stable(&self, mut block: B) -> B {
        for _ in 0..REFERENCE_ROUNDS {
            let mut replaced = false;
            block = self.references(block, &mut replaced);
            if !replaced {
                break;
            }
        }
        block
    }

    /// `replace-block-references`: each block reference in a heading, paragraph, list, quote
    /// or table becomes the title of the block it names, or nothing when no block has the id.
    fn references(&self, block: B, replaced: &mut bool) -> B {
        let mut inlines = |inline: Vec<Inline>| -> Vec<Inline> {
            inline
                .into_iter()
                .flat_map(|inline| match inline {
                    Inline::Link {
                        url: Url::BlockRef { v },
                        ..
                    } => {
                        *replaced = true;
                        self.block_title(&v)
                    }
                    other => vec![other],
                })
                .collect()
        };
        match block {
            B::Heading {
                level,
                size,
                marker,
                priority,
                title,
            } => B::Heading {
                level,
                size,
                marker,
                priority,
                title: inlines(title),
            },
            B::Paragraph {
                inline,
                origin_heading,
            } => B::Paragraph {
                inline: inlines(inline),
                origin_heading,
            },
            B::Table { header, rows } => B::Table {
                header: header.map(|header| header.into_iter().map(&mut inlines).collect()),
                rows: rows
                    .into_iter()
                    .map(|row| row.into_iter().map(&mut inlines).collect())
                    .collect(),
            },
            B::List(items) => B::List(self.references_in_items(items, replaced)),
            B::Quote(blocks) => B::Quote(
                blocks
                    .into_iter()
                    .map(|block| self.references(block, replaced))
                    .collect(),
            ),
            other => other,
        }
    }

    fn references_in_items(&self, items: Vec<Item>, replaced: &mut bool) -> Vec<Item> {
        items
            .into_iter()
            .map(|item| Item {
                content: item
                    .content
                    .into_iter()
                    .map(|block| self.references(block, replaced))
                    .collect(),
                items: self.references_in_items(item.items, replaced),
                ..item
            })
            .collect()
    }

    /// `block-uuid->ast`'s first title: the text of the block's first line.
    fn block_title(&self, id: &str) -> Vec<Inline> {
        let Some(content) = self.source.block_content(&id.trim().to_ascii_lowercase()) else {
            return Vec::new();
        };
        let first = content.lines().next().unwrap_or("");
        match parse(first).into_iter().next() {
            Some(B::Heading { title, .. }) => title,
            _ => Vec::new(),
        }
    }

    /// `replace-block&page-embeds`: the blocks in place of `block` and whether an embed was
    /// replaced.
    fn embeds(&mut self, block: B) -> (Vec<B>, bool) {
        let mut replaced = false;
        let blocks = match block {
            B::Heading {
                level,
                size,
                marker,
                priority,
                title,
            } => self.embeds_in_heading(level, size, marker, priority, title, &mut replaced),
            B::Paragraph {
                inline,
                origin_heading,
            } => self.embeds_in_paragraph(inline, origin_heading, &mut replaced),
            B::List(items) => {
                let saved = self.current_level;
                self.current_level += 1;
                let items = self.embeds_in_items(items, &mut replaced);
                self.current_level = saved;
                vec![B::List(items)]
            }
            B::Quote(blocks) => {
                let mut out = Vec::new();
                for block in blocks {
                    let (blocks, r) = self.embeds(block);
                    replaced |= r;
                    out.extend(blocks);
                }
                vec![B::Quote(out)]
            }
            other => vec![other],
        };
        (blocks, replaced)
    }

    fn embeds_in_items(&mut self, items: Vec<Item>, replaced: &mut bool) -> Vec<Item> {
        items
            .into_iter()
            .map(|item| {
                let mut content = Vec::new();
                for block in item.content {
                    let (blocks, r) = self.embeds(block);
                    *replaced |= r;
                    content.extend(blocks);
                }
                let saved = self.current_level;
                self.current_level += 1;
                let items = self.embeds_in_items(item.items, replaced);
                self.current_level = saved;
                Item {
                    content,
                    items,
                    ..item
                }
            })
            .collect()
    }

    /// What an embed's argument shows, with its headings moved to `level`, or `None` when
    /// the argument names neither a block nor a page.
    fn embedded(&self, argument: &str, level: usize) -> Option<Vec<B>> {
        let argument = argument.trim();
        let content = if let Some(id) = argument
            .strip_prefix("((")
            .and_then(|rest| rest.strip_suffix("))"))
        {
            Some(
                self.source
                    .block_content(&id.trim().to_ascii_lowercase())
                    .unwrap_or_default(),
            )
        } else if let Some(name) = argument
            .strip_prefix("[[")
            .and_then(|rest| rest.strip_suffix("]]"))
        {
            Some(self.source.page_content(name).unwrap_or_default())
        } else {
            None
        }?;
        // `update-level-in-block-ast-coll`.
        Some(
            parse(&content)
                .into_iter()
                .map(|block| match block {
                    B::Heading {
                        level: own,
                        size,
                        marker,
                        priority,
                        title,
                    } => B::Heading {
                        level: own + level - 1,
                        size,
                        marker,
                        priority,
                        title,
                    },
                    other => other,
                })
                .collect(),
        )
    }

    /// `replace-block&page-embeds-in-heading`.
    fn embeds_in_heading(
        &mut self,
        level: usize,
        size: Option<u32>,
        marker: Option<String>,
        priority: Option<String>,
        title: Vec<Inline>,
        replaced: &mut bool,
    ) -> Vec<B> {
        self.current_level = level;
        let heading = |title| B::Heading {
            level,
            size,
            marker: marker.clone(),
            priority: priority.clone(),
            title,
        };
        if title.is_empty() {
            return vec![heading(title)];
        }
        let mut out = Vec::new();
        let mut heading_exists = false;
        let mut current: Vec<Inline> = Vec::new();
        for inline in title {
            if let Some(argument) = embed_argument(&inline) {
                if let Some(blocks) = self.embedded(argument, level) {
                    *replaced = true;
                    if !current.is_empty() {
                        out.push(paragraph(std::mem::take(&mut current)));
                    }
                    out.extend(blocks);
                    heading_exists = true;
                }
                continue;
            }
            if current.is_empty() && heading_exists {
                current.push(plain_indent(level));
            }
            current.push(inline);
        }
        if !current.is_empty() {
            out.push(if heading_exists {
                paragraph(current)
            } else {
                heading(current)
            });
        }
        out
    }

    /// `replace-block&page-embeds-in-paragraph`.
    fn embeds_in_paragraph(
        &mut self,
        inline: Vec<Inline>,
        origin_heading: bool,
        replaced: &mut bool,
    ) -> Vec<B> {
        let level = self.current_level;
        let mut out: Vec<B> = Vec::new();
        let mut current: Vec<Inline> = Vec::new();
        let mut after_embed = false;
        for inline in inline {
            if let Some(argument) = embed_argument(&inline) {
                match self.embedded(argument, level) {
                    Some(blocks) => {
                        *replaced = true;
                        if !current.is_empty() {
                            out.push(paragraph(std::mem::take(&mut current)));
                        }
                        out.extend(blocks);
                        after_embed = true;
                    }
                    None => after_embed = false,
                }
                continue;
            }
            if after_embed {
                current.push(plain_indent(level));
            }
            current.push(inline);
            after_embed = false;
        }
        if !current.is_empty() {
            out.push(paragraph(current));
        }
        // The first block keeps the paragraph's meta.
        if let Some(B::Paragraph {
            origin_heading: first,
            ..
        }) = out.first_mut()
        {
            *first = origin_heading;
        }
        out
    }
}

fn embed_argument(inline: &Inline) -> Option<&str> {
    match inline {
        Inline::Macro { name, args, .. } if name == "embed" && args.len() == 1 => {
            Some(args[0].as_str())
        }
        _ => None,
    }
}

fn paragraph(inline: Vec<Inline>) -> B {
    B::Paragraph {
        inline,
        origin_heading: false,
    }
}

fn plain(text: impl Into<String>) -> Inline {
    Inline::Plain {
        text: text.into(),
        span: None,
        span_map: None,
    }
}

/// `plain-indent-inline-ast`.
fn plain_indent(level: usize) -> Inline {
    plain(format!("{}  ", "\t".repeat(level.saturating_sub(1))))
}

/// `keep-only-level<=n`: the headings at level `n` or above, with the blocks that follow a
/// kept heading.
fn keep_only_level(blocks: Vec<B>, n: u32) -> Vec<B> {
    let mut accepted = false;
    let mut out = Vec::new();
    for block in blocks {
        match &block {
            B::Heading { level, .. } => {
                accepted = *level <= n as usize;
                if accepted {
                    out.push(block);
                }
            }
            _ if accepted => out.push(block),
            _ => {}
        }
    }
    out
}

/// `replace-Heading-with-Paragraph`.
fn heading_to_paragraph(block: B) -> B {
    match block {
        B::Heading {
            size,
            marker,
            priority,
            title,
            ..
        } => {
            let mut inline = Vec::new();
            if let Some(size) = size {
                inline.push(plain(format!("{} ", "#".repeat(size as usize))));
            }
            if let Some(marker) = marker {
                inline.push(plain(format!("{marker} ")));
            }
            if let Some(priority) = priority {
                inline.push(plain(format!("[#{priority}] ")));
            }
            inline.extend(title);
            B::Paragraph {
                inline,
                origin_heading: true,
            }
        }
        other => other,
    }
}

/// `walk-block-ast` with the inline changes the options ask for.
struct Walk {
    remove_emphasis: bool,
    remove_page_refs: bool,
    remove_tags: bool,
    /// `remove-prefix-spaces-in-Plain`, for `no-indent`.
    remove_prefix_spaces: bool,
}

impl Walk {
    fn inlines(&self, inline: Vec<Inline>, whole: bool) -> Vec<Inline> {
        let inline = if whole && self.remove_prefix_spaces {
            remove_prefix_spaces(inline)
        } else {
            inline
        };
        let inline = inline.into_iter().map(|inline| match inline {
            // `remove-page-ref-brackets`.
            Inline::Link {
                url: Url::PageRef { v },
                label,
                ..
            } if self.remove_page_refs && label_is_empty(&label) => plain(v),
            other => other,
        });
        inline
            // Logseq conjoins the changes onto a list, so it removes tags before it unwraps
            // emphasis, and a tag inside an emphasis stays.
            .flat_map(|inline| match inline {
                Inline::Tag { .. } if self.remove_tags => Vec::new(),
                other => vec![other],
            })
            .flat_map(|inline| match inline {
                Inline::Emphasis { children, .. } if self.remove_emphasis => children,
                other => vec![other],
            })
            .collect()
    }

    /// `whole` is false inside a list, where Logseq's walk leaves out the changes made to a
    /// whole line of inline content.
    fn block(&self, block: B, whole: bool) -> B {
        match block {
            B::Paragraph {
                inline,
                origin_heading,
            } => B::Paragraph {
                inline: self.inlines(inline, whole),
                origin_heading,
            },
            B::Heading {
                level,
                size,
                marker,
                priority,
                title,
            } => B::Heading {
                level,
                size,
                marker,
                priority,
                title: self.inlines(title, whole),
            },
            B::List(items) => B::List(self.items(items)),
            B::Quote(blocks) => B::Quote(
                blocks
                    .into_iter()
                    .map(|block| self.block(block, whole))
                    .collect(),
            ),
            B::FootnoteDef { name, inline } => B::FootnoteDef {
                name,
                inline: self.inlines(inline, whole),
            },
            B::Table { header, rows } => B::Table {
                header: header.map(|header| {
                    header
                        .into_iter()
                        .map(|cell| self.inlines(cell, whole))
                        .collect()
                }),
                rows: rows
                    .into_iter()
                    .map(|row| {
                        row.into_iter()
                            .map(|cell| self.inlines(cell, whole))
                            .collect()
                    })
                    .collect(),
            },
            other => other,
        }
    }

    fn items(&self, items: Vec<Item>) -> Vec<Item> {
        items
            .into_iter()
            .map(|item| Item {
                content: item
                    .content
                    .into_iter()
                    .map(|block| self.block(block, false))
                    .collect(),
                items: self.items(item.items),
                ..item
            })
            .collect()
    }
}

fn label_is_empty(label: &[Inline]) -> bool {
    match label {
        [] => true,
        [Inline::Plain { text, .. }] => text.is_empty(),
        _ => false,
    }
}

/// `remove-prefix-spaces-in-Plain`: the spaces at the start of each line.
fn remove_prefix_spaces(inline: Vec<Inline>) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut after_break = true;
    for inline in inline {
        match inline {
            Inline::Plain { text, .. } => {
                let trimmed = text.trim_start();
                if after_break {
                    if !trimmed.is_empty() {
                        out.push(plain(trimmed));
                    }
                } else {
                    out.push(plain(text));
                }
                after_break = false;
            }
            Inline::Break { .. } | Inline::HardBreak { .. } => {
                out.push(inline);
                after_break = true;
            }
            other => {
                out.push(other);
                after_break = false;
            }
        }
    }
    out
}

/// `hashtag-value->string`.
fn hashtag(children: &[Inline]) -> String {
    children
        .iter()
        .map(|inline| match inline {
            Inline::NestedLink { content, .. } => content.as_str(),
            Inline::Link { full, .. } => full.as_str(),
            Inline::Plain { text, .. } => text.as_str(),
            _ => "",
        })
        .collect()
}

/// `timestamp-to-string`, over mldoc's raw timestamp record.
fn timestamp_string(value: &Value) -> String {
    let active = value["active"].as_bool().unwrap_or(false);
    let (open, close) = if active { ("<", ">") } else { ("[", "]") };
    let date = &value["date"];
    let number = |v: &Value| v.as_i64().unwrap_or(0);
    let time = &value["time"];
    let hour = time["hour"].as_i64();
    let minute = time["min"].as_i64();
    let time = match (hour, minute) {
        (Some(h), Some(m)) => format!(" {h:02}:{m:02}"),
        (Some(h), None) => format!(" {h:02}"),
        _ => String::new(),
    };
    let repetition = value["repetition"]
        .as_array()
        .filter(|parts| parts.len() == 3)
        .map(|parts| {
            let word = |v: &Value| {
                v.as_array()
                    .and_then(|a| a.first())
                    .or(Some(v))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned()
            };
            let kind = match word(&parts[0]).as_str() {
                "Dotted" => ".",
                "Plus" => "+",
                "DoublePlus" => "++",
                _ => "",
            };
            let duration = word(&parts[1])
                .chars()
                .next()
                .map_or(String::new(), |c| c.to_lowercase().collect());
            format!(" {kind}{}{duration}", number(&parts[2]))
        })
        .unwrap_or_default();
    format!(
        "{open}{}-{:02}-{:02} {}{time}{repetition}{close}",
        number(&date["year"]),
        number(&date["month"]),
        number(&date["day"]),
        value["wday"].as_str().unwrap_or(""),
    )
}

/// What Logseq writes for a timestamp, such as `SCHEDULED: <2024-01-02 Tue>`.
fn timestamp_text(ts: &str, date: &Value) -> String {
    match ts {
        "Scheduled" => format!("SCHEDULED: {}", timestamp_string(date)),
        "Deadline" => format!("DEADLINE: {}", timestamp_string(date)),
        "Closed" => format!("CLOSED: {}", timestamp_string(date)),
        "Clock" => {
            let inner = date.as_array().and_then(|a| a.get(1)).unwrap_or(date);
            let stamp = if inner.get("start").is_some() {
                format!(
                    "{}--{}",
                    timestamp_string(&inner["start"]),
                    timestamp_string(&inner["stop"])
                )
            } else {
                timestamp_string(inner)
            };
            format!("CLOCK: {stamp}")
        }
        "Range" => format!(
            "{}--{}",
            timestamp_string(&date["start"]),
            timestamp_string(&date["stop"])
        ),
        _ => timestamp_string(date),
    }
}

fn email_text(text: &Value) -> String {
    format!(
        "{}@{}",
        text["local_part"].as_str().unwrap_or(""),
        text["domain"].as_str().unwrap_or("")
    )
}

fn cookie_text(kind: &str, value: i64, total: Option<i64>) -> String {
    if kind == "Percent" {
        format!("[{value}%]")
    } else {
        format!("[{value}/{}]", total.unwrap_or(0))
    }
}

fn macro_text(name: &str, args: &[String]) -> String {
    if name == "cloze" {
        return args.join(",");
    }
    if args.is_empty() {
        format!("{{{{{name}}}}}")
    } else {
        format!("{{{{{name}({})}}}}", args.join(","))
    }
}

fn latex_text(mode: &str, body: &str) -> String {
    let wrapper = if mode == "Displayed" { "$$" } else { "$" };
    format!("{wrapper}{body}{wrapper}")
}

// ---------------------------------------------------------------------------------------
// text.cljs and the simple AST of common.cljs

#[derive(Debug, Clone, PartialEq, Eq)]
enum S {
    Raw(String),
    Space,
    Newline(usize),
    Indent(usize, usize),
}

fn raw(text: impl Into<String>) -> S {
    S::Raw(text.into())
}

/// `merge-adjacent-spaces&newlines`.
fn merge(items: Vec<S>) -> Vec<S> {
    let mut out: Vec<S> = Vec::new();
    let mut last: Option<S> = None;
    let mut space_suffix = false;
    let mut newline_suffix = false;
    let push = |out: &mut Vec<S>, last: Option<S>| {
        if let Some(last) = last {
            out.push(last);
        }
    };
    for item in items {
        match item {
            S::Space => {
                if matches!(last, Some(S::Space | S::Newline(_) | S::Indent(..)))
                    || space_suffix
                    || newline_suffix
                {
                    continue;
                }
                push(&mut out, last.take());
                last = Some(S::Space);
                space_suffix = false;
                newline_suffix = false;
            }
            S::Newline(count) => {
                match &last {
                    Some(S::Space | S::Indent(..)) => last = Some(S::Newline(count)),
                    Some(S::Newline(previous)) => {
                        let kept = (*previous).max(count);
                        last = Some(S::Newline(kept));
                    }
                    Some(S::Raw(_)) => {
                        if newline_suffix {
                            continue;
                        }
                        push(&mut out, last.take());
                        last = Some(S::Newline(count));
                    }
                    None => last = Some(S::Newline(count)),
                }
                space_suffix = false;
                newline_suffix = false;
            }
            S::Indent(level, extra) => {
                match &last {
                    Some(S::Space | S::Indent(..)) => last = Some(S::Indent(level, extra)),
                    Some(S::Newline(_)) => {
                        push(&mut out, last.take());
                        last = Some(S::Indent(level, extra));
                    }
                    Some(S::Raw(_)) => {
                        if space_suffix {
                            continue;
                        }
                        push(&mut out, last.take());
                        last = Some(S::Indent(level, extra));
                    }
                    None => last = Some(S::Indent(level, extra)),
                }
                space_suffix = false;
                newline_suffix = false;
            }
            S::Raw(content) => {
                if content.is_empty() {
                    continue;
                }
                let first = content.chars().next();
                let newline_prefix = matches!(first, Some('\r' | '\n'));
                let space_prefix = first == Some(' ');
                let new_space_suffix = content.ends_with(' ');
                let new_newline_suffix = content.ends_with('\n');
                if newline_prefix {
                    match &last {
                        Some(S::Space | S::Indent(..) | S::Newline(_)) | None => {}
                        Some(S::Raw(_)) => push(&mut out, last.take()),
                    }
                } else if space_prefix {
                    match &last {
                        Some(S::Space | S::Indent(..)) | None => {}
                        Some(S::Newline(_) | S::Raw(_)) => push(&mut out, last.take()),
                    }
                } else {
                    push(&mut out, last.take());
                }
                last = Some(S::Raw(content));
                space_suffix = new_space_suffix;
                newline_suffix = new_newline_suffix;
            }
        }
    }
    push(&mut out, last);
    out
}

/// `simple-asts->string`.
fn simple_string(items: Vec<S>) -> String {
    merge(merge(items))
        .into_iter()
        .map(|item| match item {
            S::Raw(text) => text,
            S::Space => " ".to_owned(),
            S::Newline(count) => "\n".repeat(count),
            S::Indent(level, extra) => "\t".repeat(level) + &" ".repeat(extra),
        })
        .collect()
}

/// The text exporter's `*state*`.
#[derive(Clone)]
struct TextState {
    current_level: usize,
    outside_em: Option<char>,
    indent_after_break_line: bool,
    first_heading: bool,
}

struct Text<'a> {
    options: &'a ExportOptions,
    state: TextState,
}

impl<'a> Text<'a> {
    fn new(options: &'a ExportOptions) -> Self {
        Self {
            options,
            state: TextState {
                current_level: 1,
                outside_em: None,
                indent_after_break_line: false,
                first_heading: true,
            },
        }
    }

    fn export(mut self, blocks: &[B]) -> String {
        let mut items = Vec::new();
        for block in blocks {
            items.extend(self.block(block));
        }
        simple_string(items)
    }

    /// Run `f` with a copy of the state, as Clojure's `binding` does, and put the state
    /// back after.
    fn binding<T>(
        &mut self,
        change: impl FnOnce(&mut TextState),
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let saved = self.state.clone();
        change(&mut self.state);
        let result = f(self);
        self.state = saved;
        result
    }

    fn dashes(&self) -> bool {
        self.options.indent_style == IndentStyle::Dashes
    }

    fn no_indent(&self) -> bool {
        self.options.indent_style == IndentStyle::NoIndent
    }

    /// `indent-with-2-spaces`.
    fn indent2(&self, level: usize) -> S {
        S::Indent(level, if self.dashes() { 2 } else { 0 })
    }

    fn level_below(&self) -> usize {
        self.state.current_level.saturating_sub(1)
    }

    fn inlines(&mut self, inline: &[Inline]) -> Vec<S> {
        inline
            .iter()
            .flat_map(|inline| self.inline(inline))
            .collect()
    }

    fn block(&mut self, block: &B) -> Vec<S> {
        let newline_after_block = self.options.newline_after_block;
        match block {
            B::Paragraph {
                inline,
                origin_heading,
            } => {
                let first = self.state.first_heading;
                self.state.first_heading = false;
                let mut out = Vec::new();
                if *origin_heading && newline_after_block && !first {
                    out.push(S::Newline(2));
                }
                out.extend(self.inlines(inline));
                if newline_after_block && matches!(inline.last(), Some(Inline::Break { .. })) {
                    out.extend(self.break_line());
                }
                out.push(S::Newline(1));
                out
            }
            B::Heading {
                level,
                size,
                marker,
                priority,
                title,
            } => {
                let mut out = Vec::new();
                if newline_after_block && !self.state.first_heading {
                    out.push(S::Newline(2));
                }
                out.push(S::Indent(level - 1, 0));
                if self.dashes() {
                    out.push(raw("-"));
                }
                self.state.current_level = *level;
                if let Some(size) = size {
                    out.push(S::Space);
                    out.push(raw("#".repeat(*size as usize)));
                }
                out.push(S::Space);
                if let Some(marker) = marker {
                    out.push(raw(marker.clone()));
                }
                out.push(S::Space);
                if let Some(priority) = priority {
                    out.push(raw(format!("[#{priority}]")));
                }
                out.push(S::Space);
                out.extend(self.inlines(title));
                out.push(S::Newline(1));
                self.state.first_heading = false;
                out
            }
            B::List(items) => self.list(items, false),
            B::PropertyDrawer(props) => {
                if self.options.remove_properties {
                    return Vec::new();
                }
                let indent = self.indent2(self.level_below());
                props
                    .iter()
                    .flat_map(|(key, value)| {
                        [
                            indent.clone(),
                            raw(format!("{key}::")),
                            S::Space,
                            raw(value.clone()),
                            S::Newline(1),
                        ]
                    })
                    .collect()
            }
            B::Example(lines) => {
                let indent = self.indent2(self.level_below());
                lines
                    .iter()
                    .flat_map(|line| {
                        [
                            indent.clone(),
                            raw("    "),
                            raw(line.clone()),
                            S::Newline(1),
                        ]
                    })
                    .collect()
            }
            B::Src { lang, lines } => {
                let indent = self.indent2(self.level_below());
                let lines = if self.no_indent() {
                    remove_max_prefix_spaces(lines)
                } else {
                    lines.clone()
                };
                let mut out = vec![indent.clone(), raw("```")];
                if let Some(lang) = lang {
                    out.push(raw(lang.clone()));
                }
                out.push(S::Newline(1));
                out.extend(lines.into_iter().map(S::Raw));
                out.extend([indent, raw("```"), S::Newline(1)]);
                out
            }
            B::Quote(blocks) => {
                let level = self.level_below();
                let mut out = self.binding(
                    |state| state.indent_after_break_line = true,
                    |text| {
                        let mut out = Vec::new();
                        for block in blocks {
                            let inner = text.block(block);
                            if !inner.is_empty() {
                                out.extend([text.indent2(level), raw(">"), S::Space]);
                                out.extend(inner);
                            }
                        }
                        out
                    },
                );
                out.push(S::Newline(2));
                out
            }
            B::DisplayedMath(text) => vec![S::Space, raw(format!("$${text}$$")), S::Space],
            B::LatexEnv { name, content } => {
                let indent = self.indent2(self.level_below());
                vec![
                    indent.clone(),
                    raw(format!("\\begin{{{name}}}")),
                    S::Newline(1),
                    indent.clone(),
                    raw(content.clone()),
                    S::Newline(1),
                    indent,
                    raw(format!("\\end{{{name}}}")),
                    S::Newline(1),
                ]
            }
            B::Drawer { name, lines } => {
                let indent = self.indent2(self.level_below());
                let mut out = vec![raw(format!(":{name}:")), S::Newline(1)];
                for line in lines {
                    out.extend([indent.clone(), raw(line.clone())]);
                }
                out.extend([S::Newline(1), raw(":END:"), S::Newline(1)]);
                out
            }
            B::FootnoteDef { name, inline } => {
                let mut out = vec![raw(format!("[^{name}]:")), S::Space];
                out.extend(self.inlines(inline));
                out.push(S::Newline(1));
                out
            }
            B::Hr => vec![S::Newline(1), raw("---"), S::Newline(1)],
            B::Table { header, rows } => self.table(header.as_deref(), rows),
            B::Comment(text) => {
                let indent = self.indent2(self.level_below());
                vec![
                    indent.clone(),
                    raw("<!---"),
                    S::Newline(1),
                    indent.clone(),
                    raw(text.clone()),
                    S::Newline(1),
                    indent,
                    raw("-->"),
                    S::Newline(1),
                ]
            }
            B::RawHtml(text) => vec![
                self.indent2(self.level_below()),
                raw(text.clone()),
                S::Newline(1),
            ],
            B::Hiccup(text) => vec![
                self.indent2(self.level_below()),
                raw(text.clone()),
                S::Space,
            ],
            B::Skip => Vec::new(),
        }
    }

    /// `block-list`.
    fn list(&mut self, items: &[Item], in_list: bool) -> Vec<S> {
        self.binding(
            |state| state.current_level += 1,
            |text| {
                let mut out = Vec::new();
                for item in items {
                    out.extend(text.list_item(item));
                }
                if !items.is_empty() && !in_list {
                    out.push(S::Newline(2));
                }
                out
            },
        )
    }

    /// `block-list-item`.
    fn list_item(&mut self, item: &Item) -> Vec<S> {
        let mut content = Vec::new();
        for block in &item.content {
            content.extend(self.block(block));
        }
        let number = match item.number {
            Some(number) => format!("{number}. "),
            None => "* ".to_owned(),
        };
        let checkbox = match item.checkbox {
            Some(true) => "[X]",
            Some(false) => "[ ]",
            None => "",
        };
        let level = self.state.current_level;
        let mut out = Vec::new();
        if level > 1 {
            out.push(S::Indent(level - 1, 0));
        }
        out.extend([raw(number), raw(checkbox), S::Space]);
        out.extend(content);
        out.push(S::Newline(1));
        out.extend(self.list(&item.items, true));
        out.push(S::Newline(1));
        out
    }

    /// `block-table`.
    fn table(&mut self, header: Option<&[Vec<Inline>]>, rows: &[Vec<Vec<Inline>>]) -> Vec<S> {
        let level = self.level_below();
        let header = header.unwrap_or_default();
        let mut out = vec![S::Newline(1), self.indent2(level)];
        if !header.is_empty() {
            for cell in header {
                out.extend([S::Space, raw("|"), S::Space]);
                out.extend(self.inlines(cell));
            }
            out.extend([S::Space, raw("|")]);
            out.extend([S::Newline(1), self.indent2(level)]);
            out.push(raw(format!("|{}|", vec!["---"; header.len()].join("|"))));
            out.push(S::Newline(1));
        }
        for row in rows {
            out.push(self.indent2(level));
            for cell in row {
                out.extend([raw("|"), S::Space]);
                out.extend(self.inlines(cell));
                out.push(S::Space);
            }
            out.extend([raw("|"), S::Newline(1)]);
        }
        out
    }

    /// `inline-break-line`.
    fn break_line(&self) -> Vec<S> {
        let mut out = vec![raw(if self.no_indent() { "\n" } else { "  \n" })];
        if self.state.indent_after_break_line && self.state.current_level > 1 {
            out.push(self.indent2(self.state.current_level - 1));
        }
        out
    }

    fn wrap(&mut self, children: &[Inline], symbol: &str) -> Vec<S> {
        let first = symbol.chars().next();
        let mut out = vec![raw(symbol)];
        out.extend(self.binding(
            |state| state.outside_em = first,
            |text| text.inlines(children),
        ));
        out.push(raw(symbol));
        out
    }

    fn inline(&mut self, inline: &Inline) -> Vec<S> {
        match inline {
            Inline::Emphasis { emph, children, .. } => {
                let star = self.state.outside_em == Some('*');
                match emph.as_str() {
                    "Bold" => self.wrap(children, if star { "__" } else { "**" }),
                    "Italic" => self.wrap(children, if star { "_" } else { "*" }),
                    "Strike_through" => self.wrap(children, "~~"),
                    "Highlight" => self.wrap(children, "^^"),
                    _ => children
                        .iter()
                        .flat_map(|child| {
                            let mut out = vec![S::Space];
                            out.extend(self.inline(child));
                            out
                        })
                        .collect(),
                }
            }
            Inline::Break { .. } | Inline::HardBreak { .. } => self.break_line(),
            Inline::Verbatim { text, .. } => vec![raw(text.clone())],
            Inline::Code { text, .. } => vec![raw(format!("`{text}`"))],
            Inline::Tag { children, .. } => vec![raw(format!("#{}", hashtag(children)))],
            Inline::Plain { text, .. } => vec![raw(text.clone())],
            Inline::Link { full, .. } => vec![raw(full.clone())],
            Inline::NestedLink { content, .. } => vec![raw(content.clone())],
            Inline::Target { text, .. } => vec![raw(format!("<<{text}>>"))],
            Inline::Subscript { children, .. } => self.script("_{", children),
            Inline::Superscript { children, .. } => self.script("^{", children),
            Inline::Fnref { name, .. } => vec![raw(format!("[{name}]"))],
            Inline::Cookie {
                kind, value, total, ..
            } => vec![raw(cookie_text(kind, *value, *total))],
            Inline::Latex { mode, body, .. } => {
                vec![S::Space, raw(latex_text(mode, body)), S::Space]
            }
            Inline::Macro { name, args, .. } => vec![raw(macro_text(name, args))],
            Inline::Entity { unicode, .. } => vec![raw(unicode.clone())],
            Inline::Timestamp { ts, date, .. } => vec![raw(timestamp_text(ts, date))],
            Inline::Email { text, .. } => vec![raw(format!("<{}>", email_text(text)))],
            Inline::InlineHtml { text, .. } => vec![raw(text.clone())],
            Inline::Hiccup { v, .. } => vec![raw(v.clone())],
            Inline::ExportSnippet { .. } => Vec::new(),
        }
    }

    fn script(&mut self, open: &str, children: &[Inline]) -> Vec<S> {
        let mut out = vec![raw(open)];
        for child in children {
            out.push(S::Space);
            out.extend(self.inline(child));
        }
        out.push(raw("}"));
        out
    }
}

/// `remove-max-prefix-spaces`: the leading whitespace every line shares.
fn remove_max_prefix_spaces(lines: &[String]) -> Vec<String> {
    let mut common: Option<&str> = None;
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let leading = &line[..line.len() - line.trim_start().len()];
        common = Some(match common {
            None => leading,
            Some(previous) if previous.starts_with(leading) => leading,
            Some(previous) => previous,
        });
    }
    let common = common.unwrap_or("");
    lines
        .iter()
        .map(|line| line.strip_prefix(common).unwrap_or(line).to_owned())
        .collect()
}

// ---------------------------------------------------------------------------------------
// Element trees, printed as Logseq's `prettifyXml` prints them

#[derive(Debug, Clone)]
enum Node {
    Element(Element),
    Text(String),
}

#[derive(Debug, Clone, Default)]
struct Element {
    name: &'static str,
    attributes: Vec<(&'static str, String)>,
    children: Vec<Node>,
}

fn element(name: &'static str) -> Element {
    Element {
        name,
        ..Element::default()
    }
}

fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_attribute(text: &str) -> String {
    escape_text(text).replace('"', "&quot;")
}

/// The element as Chromium's XSLT with `indent="yes"` and `strip-space` writes it: text that
/// is only whitespace is dropped; an element whose children are all elements puts each child
/// on its own line, two spaces further in; an element with text keeps its content on one
/// line; an empty element closes itself.
fn pretty(root: &Element) -> String {
    let mut out = String::new();
    write_element(root, 0, true, &mut out);
    out
}

fn write_element(element: &Element, depth: usize, format: bool, out: &mut String) {
    out.push('<');
    out.push_str(element.name);
    for (name, value) in &element.attributes {
        out.push_str(&format!(" {name}=\"{}\"", escape_attribute(value)));
    }
    let children: Vec<&Node> = element
        .children
        .iter()
        .filter(|child| !matches!(child, Node::Text(text) if text.trim().is_empty()))
        .collect();
    if children.is_empty() {
        out.push_str("/>");
        return;
    }
    out.push('>');
    let indent = format
        && children
            .iter()
            .all(|child| matches!(child, Node::Element(_)));
    for child in &children {
        if indent {
            out.push('\n');
            out.push_str(&"  ".repeat(depth + 1));
        }
        match child {
            Node::Element(child) => write_element(child, depth + 1, indent, out),
            Node::Text(text) => out.push_str(&escape_text(text)),
        }
    }
    if indent {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
    }
    out.push_str("</");
    out.push_str(element.name);
    out.push('>');
}

// ---------------------------------------------------------------------------------------
// opml.cljs

/// An `<outline>` of the OPML body while it is built.
#[derive(Default)]
struct Outline {
    /// `None` until text is written, as `{:text nil}`; `empty` for `{}`.
    text: Option<String>,
    empty: bool,
    children: Vec<Outline>,
}

struct OpmlBuilder {
    root: Outline,
    outside_em: Option<char>,
}

impl OpmlBuilder {
    /// The outlines along the last branch, from the root: `goto-last-outline`.
    fn last_path(&self) -> Vec<usize> {
        let mut path = Vec::new();
        let mut node = &self.root;
        while let Some(last) = node.children.last() {
            path.push(node.children.len() - 1);
            node = last;
        }
        path
    }

    fn at(&mut self, path: &[usize]) -> &mut Outline {
        let mut node = &mut self.root;
        for &index in path {
            node = &mut node.children[index];
        }
        node
    }

    /// `append-text-to-current-outline*` on the last outline, making one at the top level
    /// when there is none.
    fn append_text(&mut self, text: &str) {
        let path = self.last_path();
        if path.is_empty() {
            self.root.children.push(Outline::default());
            let outline = self.root.children.last_mut().expect("pushed");
            outline.text = Some(text.to_owned());
            return;
        }
        let outline = self.at(&path);
        outline.empty = false;
        outline.text.get_or_insert_with(String::new).push_str(text);
    }

    /// `block-heading`.
    fn heading(&mut self, level: usize, text: String) {
        let path = self.last_path();
        let current = path.len();
        let parent = if level > current {
            path
        } else {
            path[..level - 1].to_vec()
        };
        self.at(&parent).children.push(Outline {
            text: Some(text),
            ..Outline::default()
        });
    }

    fn simple(&mut self, inline: &[Inline]) -> Vec<S> {
        inline
            .iter()
            .flat_map(|inline| self.inline(inline))
            .collect()
    }

    fn wrap(&mut self, children: &[Inline], symbol: &str) -> Vec<S> {
        let saved = self.outside_em;
        self.outside_em = symbol.chars().next();
        let mut out = vec![raw(symbol)];
        out.extend(self.simple(children));
        out.push(raw(symbol));
        self.outside_em = saved;
        out
    }

    /// The OPML exporter's `inline-ast->simple-ast`, which differs from the text
    /// exporter's in writing a line break as a space.
    fn inline(&mut self, inline: &Inline) -> Vec<S> {
        match inline {
            Inline::Emphasis { emph, children, .. } => {
                let star = self.outside_em == Some('*');
                match emph.as_str() {
                    "Bold" => self.wrap(children, if star { "__" } else { "**" }),
                    "Italic" => self.wrap(children, if star { "_" } else { "*" }),
                    "Strike_through" => self.wrap(children, "~~"),
                    "Highlight" => self.wrap(children, "^^"),
                    _ => children
                        .iter()
                        .flat_map(|child| {
                            let mut out = vec![S::Space];
                            out.extend(self.inline(child));
                            out
                        })
                        .collect(),
                }
            }
            Inline::Break { .. } | Inline::HardBreak { .. } => vec![S::Space],
            Inline::Subscript { children, .. } | Inline::Superscript { children, .. } => {
                let open = if matches!(inline, Inline::Subscript { .. }) {
                    "_{"
                } else {
                    "^{"
                };
                let mut out = vec![raw(open)];
                for child in children {
                    out.push(S::Space);
                    out.extend(self.inline(child));
                }
                out.push(raw("}"));
                out
            }
            other => {
                // The other kinds write what the text exporter writes.
                let options = ExportOptions::default();
                let mut text = Text::new(&options);
                text.inline(other)
            }
        }
    }

    fn block(&mut self, block: &B) {
        match block {
            B::Paragraph { inline, .. } => {
                let mut items = vec![S::Space];
                items.extend(self.simple(inline));
                let text = simple_string(items);
                self.append_text(&text);
            }
            B::Heading {
                level,
                marker,
                priority,
                title,
                ..
            } => {
                let mut items = Vec::new();
                if let Some(marker) = marker {
                    items.push(raw(marker.clone()));
                }
                items.push(S::Space);
                if let Some(priority) = priority {
                    items.push(raw(format!("[#{priority}]")));
                }
                items.push(S::Space);
                let items: Vec<S> = items
                    .into_iter()
                    .skip_while(|item| *item == S::Space)
                    .chain(self.simple(title))
                    .collect();
                let text = simple_string(items);
                self.heading(*level, text);
            }
            B::List(items) => self.list(items),
            B::Example(lines) => self.append_text(&lines.join(" ")),
            B::Src { lines, .. } => self.append_text(&lines.join(" ")),
            B::Quote(blocks) => {
                for block in blocks {
                    self.block(block);
                }
            }
            B::LatexEnv { name, content } => {
                self.append_text(&format!("\\begin{{{name}}}\n{content}\n\\end{{{name}}}"))
            }
            B::DisplayedMath(text) => self.append_text(text),
            B::FootnoteDef { name, inline } => {
                let items = self.simple(inline);
                let text = format!("[^{name}]: {}", simple_string(items));
                self.append_text(&text);
            }
            _ => {}
        }
    }

    /// `block-list`: a new outline under the last one for each item, the first with `{}`.
    fn list(&mut self, items: &[Item]) {
        let path = self.last_path();
        let parent_depth = path.len();
        self.at(&path).children.push(Outline {
            empty: true,
            ..Outline::default()
        });
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                let path = self.last_path();
                self.at(&path[..parent_depth])
                    .children
                    .push(Outline::default());
            }
            for block in &item.content {
                self.block(block);
            }
            if !item.items.is_empty() {
                self.list(&item.items);
            }
        }
    }
}

fn outline_element(outline: &Outline) -> Element {
    let mut element = element("outline");
    if let Some(text) = &outline.text {
        element.attributes.push(("text", text.clone()));
    }
    element.children = outline
        .children
        .iter()
        .map(|child| Node::Element(outline_element(child)))
        .collect();
    element
}

fn opml(blocks: &[B]) -> String {
    let mut builder = OpmlBuilder {
        root: Outline::default(),
        outside_em: None,
    };
    for block in blocks {
        builder.block(block);
    }
    let mut title = element("title");
    title.children.push(Node::Text("untitled".to_owned()));
    let mut head = element("head");
    head.children.push(Node::Element(title));
    let mut body = element("body");
    body.children = builder
        .root
        .children
        .iter()
        .map(|outline| Node::Element(outline_element(outline)))
        .collect();
    let mut root = element("opml");
    root.attributes.push(("version", "2.0".to_owned()));
    root.children = vec![Node::Element(head), Node::Element(body)];
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{}",
        pretty(&root)
    )
}

// ---------------------------------------------------------------------------------------
// html.cljs

/// A node of the HTML `<ul>` tree while it is built: an `<li>` holds nodes; a `<ul>` holds
/// `<li>`s and nested `<ul>`s, as Logseq's zipper puts a child list beside its parent's
/// `<li>`.
enum Html {
    Li(Vec<Node>),
    Ul(Vec<Html>),
}

struct HtmlBuilder {
    root: Vec<Html>,
}

impl HtmlBuilder {
    /// The path to the last node: `goto-last`.
    fn last_path(&self) -> Vec<usize> {
        let mut path = Vec::new();
        let mut nodes = &self.root;
        while let Some(last) = nodes.last() {
            path.push(nodes.len() - 1);
            match last {
                Html::Ul(children) => nodes = children,
                Html::Li(_) => break,
            }
        }
        path
    }

    fn list_at(&mut self, path: &[usize]) -> &mut Vec<Html> {
        let mut nodes = &mut self.root;
        for &index in path {
            match &mut nodes[index] {
                Html::Ul(children) => nodes = children,
                Html::Li(_) => unreachable!("a path to a list ends before an item"),
            }
        }
        nodes
    }

    /// `add-items-in-li` on the last `<li>`; nothing before the first block has one.
    fn add(&mut self, items: Vec<Node>) {
        let path = self.last_path();
        let Some((&last, parents)) = path.split_last() else {
            return;
        };
        if let Html::Li(children) = &mut self.list_at(parents)[last] {
            children.extend(items);
        }
    }

    /// `block-heading`.
    fn heading(&mut self, level: usize, items: Vec<Node>) {
        let path = self.last_path();
        let current = path.len();
        if level > current && current > 0 {
            let (&last, parents) = path.split_last().expect("not empty");
            self.list_at(parents)
                .insert(last + 1, Html::Ul(vec![Html::Li(items)]));
        } else {
            let depth = level.min(current.max(1)) - 1;
            self.list_at(&path[..depth.min(path.len())])
                .push(Html::Li(items));
        }
    }

    fn inlines(&self, inline: &[Inline]) -> Vec<Node> {
        inline
            .iter()
            .filter_map(|inline| self.inline(inline))
            .collect()
    }

    fn with(name: &'static str, children: Vec<Node>) -> Node {
        let mut element = element(name);
        element.children = children;
        Node::Element(element)
    }

    fn text(name: &'static str, text: impl Into<String>) -> Node {
        Self::with(name, vec![Node::Text(text.into())])
    }

    /// `inline-ast->hiccup`.
    fn inline(&self, inline: &Inline) -> Option<Node> {
        Some(match inline {
            Inline::Emphasis { emph, children, .. } => {
                let name = match emph.as_str() {
                    "Italic" => "i",
                    "Underline" => "ins",
                    "Strike_through" => "del",
                    "Highlight" => "mark",
                    _ => "b",
                };
                Self::with(name, self.inlines(children))
            }
            Inline::Break { .. } | Inline::HardBreak { .. } => Node::Element(element("br")),
            Inline::Verbatim { text, .. } | Inline::Code { text, .. } => Self::text("code", text),
            Inline::Tag { children, .. } => Self::text("a", format!("#{}", hashtag(children))),
            Inline::Plain { text, .. } => Node::Text(text.clone()),
            Inline::Link {
                url, label, full, ..
            } => {
                let href = match url {
                    Url::Search { v } => Some(v.clone()),
                    Url::Complex { protocol, link } => Some(format!(
                        "{}://{}",
                        protocol.as_deref().unwrap_or(""),
                        link.as_deref().unwrap_or("")
                    )),
                    _ => None,
                };
                let mut a = element("a");
                match href {
                    Some(href) => {
                        a.attributes.push(("href", href));
                        a.children = self.inlines(label);
                    }
                    None => a.children.push(Node::Text(full.clone())),
                }
                Node::Element(a)
            }
            Inline::NestedLink { content, .. } => Self::text("a", content),
            Inline::Target { text, .. } => Self::text("a", text),
            Inline::Subscript { children, .. } => Self::with("sub", self.inlines(children)),
            Inline::Superscript { children, .. } => Self::with("sup", self.inlines(children)),
            Inline::Fnref { name, .. } => {
                let mut a = element("a");
                a.attributes.push(("href", format!("#fnd.{name}")));
                a.children.push(Node::Text(name.clone()));
                Self::with("sup", vec![Node::Element(a)])
            }
            Inline::Cookie {
                kind, value, total, ..
            } => Self::text("span", cookie_text(kind, *value, *total)),
            Inline::Latex { mode, body, .. } => Self::text("span", latex_text(mode, body)),
            Inline::Macro { name, args, .. } => Self::text("code", macro_text(name, args)),
            Inline::Entity { unicode, .. } => Node::Text(unicode.clone()),
            Inline::Timestamp { ts, date, .. } => Self::text("span", timestamp_text(ts, date)),
            Inline::Email { text, .. } => Node::Text(email_text(text)),
            Inline::Hiccup { v, .. } => Node::Text(v.clone()),
            Inline::InlineHtml { .. } | Inline::ExportSnippet { .. } => return None,
        })
    }

    /// `block-ast->hiccup`.
    fn block(&mut self, block: &B) {
        match block {
            B::Paragraph { inline, .. } => {
                let p = Self::with("p", self.inlines(inline));
                self.add(vec![p]);
            }
            B::Heading {
                level,
                marker,
                priority,
                title,
                ..
            } => {
                let mut items = Vec::new();
                if let Some(marker) = marker {
                    items.push(Node::Text(format!("{marker} ")));
                }
                if let Some(priority) = priority {
                    items.push(Node::Text(format!("[#{priority}] ")));
                }
                items.extend(self.inlines(title));
                self.heading(*level, items);
            }
            B::List(items) => {
                let list = self.list(items);
                let path = self.last_path();
                if let Some((&last, parents)) = path.split_last() {
                    self.list_at(parents).insert(last + 1, list);
                }
            }
            B::Example(lines) => self.add(vec![Self::text("pre", lines.concat())]),
            B::Src { lang, lines } => {
                let mut pre = element("pre");
                if let Some(lang) = lang {
                    pre.attributes.push(("data-lang", lang.clone()));
                }
                pre.children.push(Node::Text(lines.concat()));
                self.add(vec![Node::Element(pre)]);
            }
            B::Quote(blocks) => {
                let paragraphs = blocks
                    .iter()
                    .filter_map(|block| match block {
                        B::Paragraph { inline, .. } => Some(Self::with("p", self.inlines(inline))),
                        _ => None,
                    })
                    .collect();
                self.add(vec![Self::with("blockquote", paragraphs)]);
            }
            B::LatexEnv { name, content } => self.add(vec![Self::with(
                "pre",
                vec![
                    Node::Text(format!("\\begin{{{name}}}")),
                    Node::Element(element("br")),
                    Node::Text(content.clone()),
                    Node::Element(element("br")),
                    Node::Text(format!("\\end{{{name}}}")),
                ],
            )]),
            B::DisplayedMath(text) => self.add(vec![Self::text("span", text.clone())]),
            B::FootnoteDef { name, inline } => {
                let mut children = self.inlines(inline);
                let mut sup = element("sup");
                sup.attributes.push(("id", format!("fnd.{name}")));
                sup.children.push(Node::Text(format!("{name}↩")));
                children.push(Node::Element(sup));
                self.add(vec![Self::with("div", children)]);
            }
            B::Hr => self.add(vec![Node::Element(element("hr"))]),
            B::Table { header, rows } => {
                let mut table = element("table");
                table.attributes.push(("style", "width:100%".to_owned()));
                let row = |name: &'static str, cells: &[Vec<Inline>]| {
                    Self::with(
                        "tr",
                        cells
                            .iter()
                            .map(|cell| Self::with(name, self.inlines(cell)))
                            .collect(),
                    )
                };
                table
                    .children
                    .push(row("th", header.as_deref().unwrap_or_default()));
                for cells in rows {
                    table.children.push(row("td", cells));
                }
                self.add(vec![Node::Element(table)]);
            }
            B::Comment(text) => self.add(vec![Node::Text(format!("<!---\n{text}\n-->\n"))]),
            _ => {}
        }
    }

    fn list(&self, items: &[Item]) -> Html {
        let mut children = Vec::new();
        for item in items {
            let mut builder = HtmlBuilder {
                root: vec![Html::Li(Vec::new())],
            };
            for block in &item.content {
                match block {
                    B::Paragraph { inline, .. } => builder.add(self.inlines(inline)),
                    other => builder.block(other),
                }
            }
            children.extend(builder.root);
            if !item.items.is_empty() {
                children.push(self.list(&item.items));
            }
        }
        Html::Ul(children)
    }
}

fn html_element(node: &Html) -> Element {
    match node {
        Html::Li(children) => {
            let mut li = element("li");
            li.children = children.clone();
            li
        }
        Html::Ul(children) => {
            let mut ul = element("ul");
            ul.children = children
                .iter()
                .map(|child| Node::Element(html_element(child)))
                .collect();
            ul
        }
    }
}

fn html(blocks: &[B]) -> String {
    let mut builder = HtmlBuilder { root: Vec::new() };
    for block in blocks {
        builder.block(block);
    }
    pretty(&html_element(&Html::Ul(builder.root)))
}

#[cfg(test)]
mod tests;
