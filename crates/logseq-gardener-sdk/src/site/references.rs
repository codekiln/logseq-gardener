//! The sections below a page's outline: Pages tagged with, Linked References and
//! Unlinked References. The SDK reference index answers every question; this module
//! writes each section's header into the page and its body into fragment files that
//! `lsg-references.js` loads when a reader opens the section.
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::rc::Rc;

use serde_json::json;

use super::config::ReferenceConfig;
use super::render;
use crate::ast::Block;
use crate::garden::GardenDocument;
use crate::journals::JournalDate;
use crate::page_names::{AliasGroups, PageNameIndex};
use crate::references::{BlockId, Contribution, Filter, PageEntry, ReferenceIndex};
use crate::transclusion::{EmbedPage, ReferenceTargets};

/// The shared references script, written once at the site root.
pub(super) const SCRIPT_ROUTE: &str = "lsg-references.js";

/// `references.js` without comments or indentation.
pub(super) fn script() -> String {
    minify(include_str!("references.js"))
}

/// A script without comments or indentation, joining lines after `;`, `{`, `}` and `,`,
/// where no statement can end.
pub(super) fn minify(source: &str) -> String {
    let mut script = String::new();
    for line in source.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if script.ends_with(|c: char| !";{},".contains(c)) {
            script.push('\n');
        }
        script.push_str(line);
    }
    script.push('\n');
    script
}
/// Section headers, groups, breadcrumbs and the filter dialog, added to every page.
pub(super) const STYLES: &str = include_str!("references.css");

/// The directory that holds every page's fragment files.
pub(super) const REFS: &str = "_refs";
/// Groups per fragment file, as Logseq renders about this many before scrolling.
const GROUPS_PER_FILE: usize = 50;
/// A fragment file closes early once its groups reach this many bytes.
const FILE_BYTES: usize = 400_000;
/// Breadcrumbs show this many of the nearest ancestors.
const CRUMBS: usize = 3;

const FUNNEL: &str = "<svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M4 4h16v2.172a2 2 0 0 1-.586 1.414L15 12v7l-6 2v-8.5L4.52 7.572A2 2 0 0 1 4 6.227z\"/></svg>";

/// A page's reference sections: headers for the page and the fragment files.
pub(super) struct Sections {
    pub tagged: String,
    pub linked: String,
    pub unlinked: String,
    pub files: Vec<(String, String)>,
    pub diagnostics: Vec<String>,
}

/// Everything a page's sections need to render.
#[derive(Clone, Copy)]
pub(super) struct Context<'r, 'a> {
    pub config: &'r ReferenceConfig,
    pub names: &'r PageNameIndex<String>,
    pub targets: &'r ReferenceTargets<String>,
    pub documents: &'r BTreeMap<String, EmbedPage<'a>>,
    /// Renders the query boxes and `{{cards}}` decks in copied blocks, as Logseq 0.10.15
    /// shows them wherever their block appears. `None` keeps their literal text, which a
    /// card's own copy needs so that a deck cannot render inside one of its cards.
    pub boxes: Option<&'r dyn render::QueryBoxes>,
    /// Set for the blocks of a query's results, where a query shows as a code line.
    pub results: Option<render::OuterQuery>,
}

type CopyKey = (BlockId, i64, bool, Option<render::OuterQuery>);

pub(super) struct References<'a> {
    index: ReferenceIndex<String>,
    sources: BTreeMap<String, &'a GardenDocument>,
    titles: Rc<BTreeMap<String, String>>,
    dates: Rc<BTreeMap<String, JournalDate>>,
    property_targets: Rc<Option<BTreeMap<String, BTreeSet<String>>>>,
    property_rows: Rc<BTreeMap<String, BTreeMap<String, String>>>,
    show_brackets: bool,
    /// The other selected pages of each page's alias group, whose linked references the
    /// page's Linked References also list.
    alias_pages: Rc<BTreeMap<String, Vec<String>>>,
    /// Each block's rendered copy, by block, open depth, whether it renders queries and
    /// decks, and the kind of query whose results it is in. A block appears in the
    /// sections of every page it refers to and in query results; it renders the first
    /// time and every later listing fills in its own row numbers and bullet links.
    contexts: RefCell<HashMap<CopyKey, Rc<render::ReferenceContext>>>,
    /// Each block's breadcrumb, which is the same wherever the block is listed.
    crumbs: RefCell<HashMap<BlockId, Rc<str>>>,
    /// Pages whose Unlinked References list only the groups of one fragment file: the
    /// reference-only pages, whose names, such as `To` or `)`, can be mentioned everywhere.
    one_unlinked_file: Rc<BTreeSet<String>>,
}

/// The page a name names: a selected page, else a generated namespace page or a
/// reference-only page ([`PageNameIndex::link`]). A name with a space at either end, such as
/// `Release Notes ` for `[[Release Notes ]]` or the namespace parent `MacOS ` for
/// `MacOS /Applications Folder`, names no selected page, as in Logseq; it can name a page with
/// no file spelled the same.
fn resolve(names: &PageNameIndex<String>, name: &str) -> Option<String> {
    names.link(name).target().cloned()
}

/// The blocks of `route` that refer to another page, and their ancestors: the anchors that
/// linked references elsewhere open.
fn source_anchors(index: &ReferenceIndex<String>, route: &str) -> BTreeSet<usize> {
    let route = route.to_owned();
    let mut anchors = BTreeSet::new();
    for id in index.blocks_of(&route) {
        if !index.block(id).refs.iter().any(|page| page != &route) {
            continue;
        }
        anchors.extend(index.block(id).anchor);
        for ancestor in index.ancestors(id) {
            anchors.extend(index.block(ancestor).anchor);
        }
    }
    anchors
}

impl<'a> References<'a> {
    /// The page a written name or alias names: a selected page, else a generated
    /// namespace page; `None` when the name is missing or ambiguous.
    pub fn resolve(&self, names: &PageNameIndex<String>, name: &str) -> Option<String> {
        resolve(names, name)
    }

    pub fn new(
        selected: &[(String, String, &'a GardenDocument)],
        names: &PageNameIndex<String>,
        alias_groups: &AliasGroups<String>,
        property_views: Option<&BTreeMap<String, super::properties::PropertyView>>,
        destinations: BTreeMap<String, String>,
        dates: BTreeMap<String, JournalDate>,
        settings: &crate::garden_settings::GardenSettings,
    ) -> Self {
        let show_brackets = settings.show_brackets;
        let property_key = &|key: &str| settings.property_key_page(key);
        let resolve = |name: &str| resolve(names, name);
        let property_targets: Option<BTreeMap<_, _>> = property_views.map(|views| {
            views
                .iter()
                .map(|(route, view)| (route.clone(), view.targets.clone()))
                .collect()
        });
        let property_rows = property_views
            .map(|views| {
                views
                    .iter()
                    .map(|(route, view)| {
                        let mut rows = BTreeMap::<String, String>::new();
                        for row in &view.rows {
                            for target in &row.targets {
                                rows.entry(target.clone()).or_default().push_str(&row.html);
                            }
                        }
                        (route.clone(), rows)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let contributions = selected
            .iter()
            .map(|(_, route, document)| {
                Contribution::from_document_with_property_keys(
                    route.clone(),
                    document,
                    &resolve,
                    property_targets
                        .as_ref()
                        .map(|targets| targets.get(route).cloned().unwrap_or_default())
                        .as_ref(),
                    &[],
                    property_key,
                )
            })
            .collect();
        // Unlinked References look for every name of the page's alias group, as Logseq's
        // `get-page-alias-names` lists them.
        let aliases: BTreeMap<_, Vec<String>> = selected
            .iter()
            .map(|(_, route, _)| {
                let names = alias_groups
                    .entries(route)
                    .into_iter()
                    .map(|entry| entry.name);
                (route, names.collect())
            })
            .collect();
        let alias_pages = selected
            .iter()
            .map(|(_, route, _)| (route.clone(), alias_groups.group_pages(route)))
            .filter(|(_, pages)| !pages.is_empty())
            .collect();
        let pages = destinations.iter().map(|(route, title)| PageEntry {
            id: route.clone(),
            title: title.clone(),
            aliases: aliases.get(route).cloned().unwrap_or_default(),
        });
        Self {
            alias_pages: Rc::new(alias_pages),
            index: ReferenceIndex::build(pages, contributions),
            sources: selected
                .iter()
                .map(|(_, route, document)| (route.clone(), *document))
                .collect(),
            titles: Rc::new(destinations),
            dates: Rc::new(dates),
            property_targets: Rc::new(property_targets),
            property_rows: Rc::new(property_rows),
            show_brackets,
            contexts: RefCell::default(),
            crumbs: RefCell::default(),
            one_unlinked_file: Rc::default(),
        }
    }

    /// List only the groups of one Unlinked References fragment file on these pages.
    pub fn with_one_unlinked_file(mut self, pages: BTreeSet<String>) -> Self {
        self.one_unlinked_file = Rc::new(pages);
        self
    }

    /// Source anchors a page keeps so that linked references can open its blocks.
    pub fn source_anchors(&self, route: &str) -> BTreeSet<usize> {
        source_anchors(&self.index, route)
    }

    /// The source anchors [`Self::source_anchors`] would give `route` if its document were
    /// `document`, which has the property targets `property_targets` when the garden shows
    /// page properties. Only the document's own references decide them, so the rest of the
    /// index is not read.
    pub fn document_source_anchors(
        names: &PageNameIndex<String>,
        route: &str,
        document: &GardenDocument,
        property_targets: Option<&BTreeSet<String>>,
        settings: &crate::garden_settings::GardenSettings,
    ) -> BTreeSet<usize> {
        let contribution = Contribution::from_document_with_property_keys(
            route.to_owned(),
            document,
            &|name: &str| resolve(names, name),
            property_targets,
            &[],
            &|key: &str| settings.property_key_page(key),
        );
        source_anchors(
            &ReferenceIndex::build(std::iter::empty(), vec![contribution]),
            route,
        )
    }

    /// These references as they would be with `document` as the source of `route`, a
    /// selected page with the same leading properties: the page's own blocks are read again,
    /// and every other page's answers stay as they were. `index` is a copy of
    /// [`Self::index`], in which other text of `route` may have replaced the page's, as
    /// [`Self::into_index`] gives it back.
    pub fn with_page<'b>(
        &self,
        mut index: ReferenceIndex<String>,
        route: &str,
        document: &'b GardenDocument,
        names: &PageNameIndex<String>,
        settings: &crate::garden_settings::GardenSettings,
    ) -> References<'b>
    where
        'a: 'b,
    {
        let shown = self
            .property_targets
            .as_ref()
            .as_ref()
            .map(|targets| targets.get(route).cloned().unwrap_or_default());
        index.replace(Contribution::from_document_with_property_keys(
            route.to_owned(),
            document,
            &|name: &str| resolve(names, name),
            shown.as_ref(),
            &[],
            &|key: &str| settings.property_key_page(key),
        ));
        let mut sources: BTreeMap<String, &'b GardenDocument> = self
            .sources
            .iter()
            .map(|(route, document)| (route.clone(), *document))
            .collect();
        sources.insert(route.to_owned(), document);
        References {
            index,
            sources,
            titles: Rc::clone(&self.titles),
            dates: Rc::clone(&self.dates),
            property_targets: Rc::clone(&self.property_targets),
            property_rows: Rc::clone(&self.property_rows),
            show_brackets: self.show_brackets,
            alias_pages: Rc::clone(&self.alias_pages),
            contexts: RefCell::default(),
            crumbs: RefCell::default(),
            one_unlinked_file: Rc::clone(&self.one_unlinked_file),
        }
    }

    /// These references with the titles of `new`, pages with no file that an edited page's
    /// new text names, by route, and with the unlinked mentions of the one at `route`, which
    /// list one fragment file, as every page with no file's do.
    pub fn with_new_pages<'t>(
        mut self,
        new: impl IntoIterator<Item = (&'t str, &'t str)>,
        route: &str,
    ) -> Self {
        let titles = Rc::make_mut(&mut self.titles);
        for (at, title) in new {
            titles.insert(at.to_owned(), title.to_owned());
            if at == route {
                self.index.add_page(route.to_owned(), title);
            }
        }
        Rc::make_mut(&mut self.one_unlinked_file).insert(route.to_owned());
        self
    }

    /// The reference index, to use again in [`Self::with_page`].
    pub fn into_index(self) -> ReferenceIndex<String> {
        self.index
    }

    /// Each selected page's source, by route.
    pub fn sources(&self) -> &BTreeMap<String, &'a GardenDocument> {
        &self.sources
    }

    /// Journal dates by route.
    pub fn dates(&self) -> &BTreeMap<String, JournalDate> {
        &self.dates
    }

    /// A page's title, or its route when the index does not know it.
    pub fn page_title<'t>(&'t self, route: &'t str) -> &'t str {
        self.title(route)
    }

    /// The shared reference index, keyed by route.
    pub fn index(&self) -> &ReferenceIndex<String> {
        &self.index
    }

    /// Number of distinct pages among the Linked References of `target`.
    pub fn page_count(&self, target: &str) -> usize {
        self.linked_blocks(&target.to_owned())
            .iter()
            .map(|id| id.document)
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// The blocks a page's Linked References list: those that refer to the page or to
    /// another page of its alias group.
    fn linked_blocks(&self, target: &String) -> Vec<BlockId> {
        let aliases = self.alias_pages.get(target).map_or(&[][..], Vec::as_slice);
        self.index.linked_with_aliases(target, aliases)
    }

    /// The pages whose blocks a page's Linked References and Unlinked References list.
    pub fn listed_pages(&self, route: &str) -> BTreeSet<String> {
        let target = route.to_owned();
        self.linked_blocks(&target)
            .iter()
            .chain(self.index.unlinked(&target))
            .map(|&id| self.index.page(id).clone())
            .collect()
    }

    fn title<'t>(&'t self, route: &'t str) -> &'t str {
        self.titles.get(route).map_or(route, String::as_str)
    }

    /// Groups of blocks by page: journals newest first, then pages by lower-cased title;
    /// within a page, top-level blocks first, then document order.
    fn groups(&self, ids: &[BlockId]) -> Vec<(String, Vec<BlockId>)> {
        let mut groups: BTreeMap<&String, Vec<BlockId>> = BTreeMap::new();
        for &id in ids {
            groups.entry(self.index.page(id)).or_default().push(id);
        }
        let mut groups: Vec<_> = groups
            .into_iter()
            .map(|(route, mut blocks)| {
                blocks.sort_by_key(|&id| {
                    let block = self.index.block(id);
                    (block.parent.is_some(), block.start)
                });
                (route.clone(), blocks)
            })
            .collect();
        groups.sort_by_cached_key(|(route, _)| match self.dates.get(route) {
            Some(date) => (0, Some(std::cmp::Reverse(*date)), String::new()),
            None => (1, None, self.title(route).to_lowercase()),
        });
        groups
    }

    pub fn render(
        &self,
        route: &str,
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> Sections {
        let target = route.to_owned();
        // One flat directory: a directory per page would cost a `mkdir` for each.
        let prefix = format!("{REFS}/{}", crate::page_urls::stem(route));
        let mut sections = Sections {
            tagged: self.tagged(&target),
            linked: String::new(),
            unlinked: String::new(),
            files: Vec::new(),
            diagnostics: Vec::new(),
        };
        let linked = self.linked_blocks(&target);
        if !linked.is_empty() {
            self.linked(&target, &prefix, &linked, context, asset, &mut sections);
        }
        self.unlinked(&target, &prefix, context, asset, &mut sections);
        sections
    }

    fn tagged(&self, target: &String) -> String {
        let pages = self.index.tagged_with(target);
        if pages.is_empty() {
            return String::new();
        }
        let mut html = format!(
            "<section class=\"references tagged-pages\"><details class=\"references-section\" open><summary><span class=\"ref-chevron\"></span><h2>Pages tagged with \"{}\"</h2></summary><ul>",
            render::escape(&self.title(target).to_lowercase())
        );
        for page in pages {
            html.push_str(&format!(
                "<li><a class=\"page-ref\" href=\"{}\">{}</a></li>",
                render::escape(page),
                render::escape(self.title(page))
            ));
        }
        html.push_str("</ul></details></section>");
        html
    }

    fn linked(
        &self,
        target: &String,
        prefix: &str,
        ids: &[BlockId],
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
        sections: &mut Sections,
    ) {
        let groups = self.groups(ids);
        // Blocks are numbered in group order; the number is the block's row in the data.
        let mut numbers = BTreeMap::new();
        for (_, blocks) in &groups {
            for &id in blocks {
                let next = numbers.len();
                numbers.insert(id, next);
            }
        }
        let mut pages: Vec<String> = Vec::new();
        let mut page_numbers: BTreeMap<String, usize> = BTreeMap::new();
        let mut number = |page: &String, pages: &mut Vec<String>| {
            *page_numbers.entry(page.clone()).or_insert_with(|| {
                pages.push(page.clone());
                pages.len() - 1
            })
        };
        let filter = self.index.starting_filter(target);
        let mut rows = vec![json!(null); numbers.len()];
        let mut filtered = 0;
        let (files, _) = self.paginate(&groups, usize::MAX, |groups, source, blocks, file| {
            for &id in blocks {
                let path = self.index.path_refs(id);
                if !filter.is_empty() && filter.matches(&path) {
                    filtered += 1;
                }
                let path_numbers: Vec<_> = path
                    .iter()
                    .filter(|page| *page != target)
                    .map(|page| number(page, &mut pages))
                    .collect();
                // A block inside another referring block counts toward no filter option.
                let nested = self.index.block(id).parent.is_some_and(|parent| {
                    numbers.contains_key(&BlockId {
                        document: id.document,
                        block: parent,
                    })
                });
                rows[numbers[&id]] = if nested {
                    json!([file, path_numbers])
                } else {
                    let descendants: Vec<_> = self
                        .index
                        .descendant_refs(id)
                        .iter()
                        .filter(|page| *page != target)
                        .map(|page| number(page, &mut pages))
                        .collect();
                    json!([file, path_numbers, descendants])
                };
            }
            groups.group(
                source,
                blocks,
                Some(target),
                &numbers,
                GroupStyle::References,
                context,
                asset,
                sections,
            )
        });
        let count = ids.len();
        let indexes = |set: &BTreeSet<String>| {
            set.iter()
                .filter_map(|page| page_numbers.get(page).copied())
                .collect::<Vec<_>>()
        };
        let data = json!({
            "count": count,
            "pages": pages.iter().map(|page| json!([self.title(page), page])).collect::<Vec<_>>(),
            "blocks": rows,
            "filter": [indexes(&filter.includes), indexes(&filter.excludes)],
        });
        let first = Self::write_files(prefix, "linked", files, data, sections);
        let open = if (count as i128) < i128::from(context.config.threshold) {
            " open"
        } else {
            ""
        };
        let heading = linked_heading((!filter.is_empty()).then_some(filtered), count);
        sections.linked = format!(
            "<section class=\"references linked-references\" id=\"linked-references\" data-refs=\"linked\" data-src=\"{first}\"><details class=\"references-section\"{open}><summary><span class=\"ref-chevron\"></span><h2>{heading}</h2><button type=\"button\" class=\"filter\" title=\"Filter\" aria-label=\"Filter\" data-state=\"{}\" hidden>{FUNNEL}</button></summary><div class=\"references-body\"><p role=\"status\"></p></div></details></section>",
            filter_state(&filter)
        );
    }

    fn unlinked(
        &self,
        target: &String,
        prefix: &str,
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
        sections: &mut Sections,
    ) {
        let ids = self.index.unlinked(target);
        let groups = self.groups(ids);
        let none = BTreeMap::new();
        let max_files = if self.one_unlinked_file.contains(target) {
            1
        } else {
            usize::MAX
        };
        // The linked copies and the page itself already report these blocks' diagnostics.
        let (mut files, shown) = self.paginate(&groups, max_files, |groups, source, blocks, _| {
            let mut quiet = Sections {
                tagged: String::new(),
                linked: String::new(),
                unlinked: String::new(),
                files: Vec::new(),
                diagnostics: Vec::new(),
            };
            groups.group(
                source,
                blocks,
                None,
                &none,
                GroupStyle::References,
                context,
                asset,
                &mut quiet,
            )
        });
        if shown < groups.len()
            && let Some(last) = files.last_mut()
        {
            last.push_str(&format!(
                "<p class=\"references-more\">Showing the first {shown} of {} pages</p>",
                groups.len()
            ));
        }
        // A page with no mentions has no file; the script shows the zero count.
        let source = if files.is_empty() {
            String::new()
        } else {
            let first = Self::write_files(
                prefix,
                "unlinked",
                files,
                json!({"count": ids.len()}),
                sections,
            );
            format!(" data-src=\"{first}\"")
        };
        sections.unlinked = format!(
            "<section class=\"references linked-references unlinked-references\" data-refs=\"unlinked\"{source}><details class=\"references-section\"><summary><span class=\"ref-chevron\"></span><h2>Unlinked References</h2></summary><div class=\"references-body\"></div></details></section>"
        );
    }

    /// Render groups into at most `max_files` files of about [`GROUPS_PER_FILE`] groups,
    /// and return them with the number of groups they hold. `render` receives each group and
    /// the number of the file it lands in.
    fn paginate(
        &self,
        groups: &[(String, Vec<BlockId>)],
        max_files: usize,
        mut render: impl FnMut(&Self, &str, &[BlockId], usize) -> String,
    ) -> (Vec<String>, usize) {
        let mut files = Vec::new();
        let mut file = String::new();
        let mut in_file = 0;
        let mut shown = 0;
        for (source, blocks) in groups {
            if in_file >= GROUPS_PER_FILE || file.len() > FILE_BYTES {
                files.push(std::mem::take(&mut file));
                in_file = 0;
                if files.len() >= max_files {
                    break;
                }
            }
            file.push_str(&render(self, source, blocks, files.len()));
            in_file += 1;
            shown += 1;
        }
        if !file.is_empty() {
            files.push(file);
        }
        (files, shown)
    }

    /// Add each file's groups as `_refs/<page>-<kind>-<n>.html.gz`, which the publisher stores
    /// gzip-compressed. The first file also carries the section's data. Returns the first
    /// file's route.
    fn write_files(
        prefix: &str,
        kind: &str,
        files: Vec<String>,
        mut data: serde_json::Value,
        sections: &mut Sections,
    ) -> String {
        let total = files.len();
        let stem = prefix.trim_start_matches(&format!("{REFS}/"));
        let name = |position: usize| format!("{stem}-{kind}-{}.html.gz", position + 1);
        data["files"] = json!((0..total).map(name).collect::<Vec<_>>());
        // `<` could end the script element; `\u003c` is the same JSON string.
        let data = data.to_string().replace('<', "\\u003c");
        for (position, body) in files.into_iter().enumerate() {
            let data = if position == 0 {
                format!(
                    "<script type=\"application/json\" class=\"references-data\">{data}</script>"
                )
            } else {
                String::new()
            };
            sections.files.push((
                format!("{REFS}/{}", name(position)),
                format!("{data}<div class=\"references-fragment\">{body}</div>\n"),
            ));
        }
        format!("{REFS}/{}", name(0))
    }

    /// One page's group of a query's results, in Logseq's `.custom-query-page-result` box,
    /// or without the page box when `grouped` is false. Each block shows its breadcrumb.
    pub fn query_group(
        &self,
        source: &str,
        blocks: &[BlockId],
        grouped: bool,
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
        diagnostics: &mut Vec<String>,
    ) -> String {
        let mut sections = Sections {
            tagged: String::new(),
            linked: String::new(),
            unlinked: String::new(),
            files: Vec::new(),
            diagnostics: Vec::new(),
        };
        let style = GroupStyle::Query { grouped };
        let html = self.group(
            source,
            blocks,
            None,
            &BTreeMap::new(),
            style,
            context,
            asset,
            &mut sections,
        );
        diagnostics.extend(sections.diagnostics);
        html
    }

    /// A card's breadcrumb (its page, then its nearest ancestors), its front (the block
    /// without its children) and its back (the children), each as HTML.
    pub fn card_parts(
        &self,
        id: BlockId,
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
        diagnostics: &mut Vec<String>,
    ) -> (String, String, String) {
        let source = self.index.page(id).clone();
        let Some(document) = self.sources.get(&source) else {
            return Default::default();
        };
        let block = self.index.block(id);
        let page = format!(
            "<a class=\"page-ref\" href=\"{}\">{}</a>",
            render::escape(&source),
            render::escape(self.title(&source))
        );
        let crumb = if block.parent.is_some() {
            let ancestors = self.crumbs(id, &source, document, context, asset);
            ancestors.replacen(
                "<div class=\"breadcrumb block-parents\">",
                &format!("<div class=\"breadcrumb block-parents\">{page}<span class=\"crumb-sep\" aria-hidden=\"true\"></span>"),
                1,
            )
        } else {
            format!("<div class=\"breadcrumb block-parents\">{page}</div>")
        };
        let blocks = &document.parsed.blocks;
        let split = (block.start + 1..block.subtree_end)
            .find(|&index| matches!(blocks.get(index), Some(Block::Bullet { .. })))
            .unwrap_or(block.subtree_end);
        let mut slice = |range: std::ops::Range<usize>, base: u32| {
            if range.is_empty() {
                return String::new();
            }
            let mut copy = GardenDocument {
                relative_path: document.relative_path.clone(),
                kind: document.kind,
                source: String::new(),
                parsed: lsdoc::ast::Projection {
                    blocks: blocks[range].to_vec(),
                    refs: lsdoc::ast::Refs {
                        page: Vec::new(),
                        block: Vec::new(),
                    },
                },
                title_spellings: document.title_spellings.clone(),
            };
            for copied in &mut copy.parsed.blocks {
                if let Block::Bullet { level, .. } = copied {
                    *level = level.saturating_sub(base) + 1;
                }
            }
            let rendered = render::render_reference_context(
                &copy,
                document,
                context.names,
                context.targets,
                &source,
                context.documents,
                64,
                self.show_brackets,
                context.boxes,
                context.results,
                asset,
            );
            diagnostics.extend(rendered.diagnostics.iter().cloned());
            rendered.fill(&BTreeMap::new(), &BTreeMap::new())
        };
        let front = slice(block.start..split, block.level);
        let back = slice(split..block.subtree_end, block.level + 1);
        (crumb, front, back)
    }

    /// One page's group. `target` is set for linked references, which number their blocks,
    /// link their bullets to the source and show breadcrumbs.
    #[allow(clippy::too_many_arguments)]
    fn group(
        &self,
        source: &str,
        blocks: &[BlockId],
        target: Option<&String>,
        numbers: &BTreeMap<BlockId, usize>,
        style: GroupStyle,
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
        sections: &mut Sections,
    ) -> String {
        let route = render::escape(source);
        let title = render::escape(self.title(source));
        // Logseq marks a group whose page is in the target's alias group.
        let alias = target
            .and_then(|target| self.alias_pages.get(target))
            .is_some_and(|pages| pages.iter().any(|page| page == source));
        let label = if alias {
            "<span class=\"ref-alias\">Alias</span>"
        } else {
            ""
        };
        let (mut html, close) = match style {
            GroupStyle::References => (
                format!(
                    "<div class=\"references-blocks-item\"><details class=\"references-group\" open><summary class=\"foldable-title\"><span class=\"ref-chevron\"></span><a class=\"page-ref\" href=\"{route}\">{title}</a>{label}</summary>"
                ),
                "</details></div>",
            ),
            GroupStyle::Query { grouped: true } => (
                format!(
                    "<div class=\"custom-query-page-result\"><details class=\"references-group\" open><summary class=\"foldable-title\"><span class=\"ref-chevron\"></span><a class=\"page-ref\" href=\"{route}\">{title}</a></summary>"
                ),
                "</details></div>",
            ),
            GroupStyle::Query { grouped: false } => (String::new(), ""),
        };
        let crumbs = target.is_some() || matches!(style, GroupStyle::Query { .. });
        let Some(document) = self.sources.get(source) else {
            html.push_str(close);
            return html;
        };
        let mut rendered: Vec<(usize, usize)> = Vec::new();
        for &id in blocks {
            let block = self.index.block(id);
            if !block.properties
                && rendered
                    .iter()
                    .any(|(start, end)| block.start >= *start && block.start < *end)
            {
                continue;
            }
            let number = numbers
                .get(&id)
                .map(|n| format!(" data-ref-block=\"{n}\""))
                .unwrap_or_default();
            if block.properties {
                let visible = target.is_some_and(|target| {
                    self.property_targets
                        .as_ref()
                        .as_ref()
                        .and_then(|targets| targets.get(source))
                        .is_some_and(|targets| targets.contains(target))
                });
                let visible = visible || matches!(style, GroupStyle::Query { .. });
                html.push_str(&format!(
                    "<div class=\"references-block\"{number}><div class=\"blocks-container\"><p class=\"backlink-context\"><a href=\"{route}{}\">{}</a></p>",
                    if visible { "#page-properties" } else { "" },
                    if visible { "Page properties" } else { "Page reference" }
                ));
                if let Some(rows) = target.and_then(|target| {
                    self.property_rows
                        .get(source)
                        .and_then(|rows| rows.get(target))
                }) {
                    html.push_str(&format!("<dl class=\"backlink-properties\">{rows}</dl>"));
                }
                html.push_str("</div></div>");
                continue;
            }
            rendered.push((block.start, block.subtree_end));
            html.push_str("<div class=\"references-block\">");
            if crumbs && block.parent.is_some() {
                html.push_str(&self.crumbs(id, source, document, context, asset));
            }
            html.push_str("<div class=\"blocks-container\">");
            // Referring blocks inside this one carry their numbers and link their bullets.
            let mut paths = BTreeMap::new();
            let mut entries = BTreeMap::new();
            if target.is_some() {
                for &inner in blocks {
                    let inner_block = self.index.block(inner);
                    if inner_block.properties
                        || inner_block.start < block.start
                        || inner_block.start >= block.subtree_end
                    {
                        continue;
                    }
                    if let Some(anchor) = inner_block.anchor {
                        paths.insert(anchor, numbers[&inner].to_string());
                        entries.insert(anchor, format!("{source}#source-block-{anchor}"));
                    }
                }
            }
            let copy = self.copy(id, source, document, context, asset);
            html.push_str(&copy.fill(&paths, &entries));
            sections
                .diagnostics
                .extend(copy.diagnostics.iter().cloned());
            html.push_str("</div></div>");
        }
        html.push_str(close);
        html
    }

    /// Block `id` of page `source` and its children, copied to the top level and
    /// rendered once per build; see [`render::ReferenceContext`].
    fn copy(
        &self,
        id: BlockId,
        source: &str,
        document: &GardenDocument,
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> Rc<render::ReferenceContext> {
        let key = (
            id,
            context.config.open_depth,
            context.boxes.is_some(),
            context.results,
        );
        if let Some(rendered) = self.contexts.borrow().get(&key) {
            return Rc::clone(rendered);
        }
        let block = self.index.block(id);
        let mut copy = GardenDocument {
            relative_path: document.relative_path.clone(),
            kind: document.kind,
            source: String::new(),
            parsed: lsdoc::ast::Projection {
                blocks: document.parsed.blocks[block.start..block.subtree_end].to_vec(),
                refs: lsdoc::ast::Refs {
                    page: Vec::new(),
                    block: Vec::new(),
                },
            },
            title_spellings: document.title_spellings.clone(),
        };
        for copied in &mut copy.parsed.blocks {
            if let Block::Bullet { level, .. } = copied {
                *level = level.saturating_sub(block.level) + 1;
            }
        }
        let rendered = Rc::new(render::render_reference_context(
            &copy,
            document,
            context.names,
            context.targets,
            source,
            context.documents,
            context.config.open_depth,
            self.show_brackets,
            context.boxes,
            context.results,
            asset,
        ));
        self.contexts.borrow_mut().insert(key, Rc::clone(&rendered));
        rendered
    }

    /// Block `id`'s breadcrumb, rendered once per build.
    fn crumbs(
        &self,
        id: BlockId,
        source: &str,
        document: &GardenDocument,
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> Rc<str> {
        if let Some(crumbs) = self.crumbs.borrow().get(&id) {
            return Rc::clone(crumbs);
        }
        let crumbs: Rc<str> = self.breadcrumb(id, source, document, context, asset).into();
        self.crumbs.borrow_mut().insert(id, Rc::clone(&crumbs));
        crumbs
    }

    /// The nearest three ancestors, each its first line, with `⋯` for older ones.
    fn breadcrumb(
        &self,
        id: BlockId,
        source: &str,
        document: &GardenDocument,
        context: &Context<'_, '_>,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> String {
        let ancestors = self.index.ancestors(id);
        let mut crumbs = Vec::new();
        if ancestors.len() > CRUMBS {
            crumbs.push("<span class=\"crumb-more\">⋯</span>".to_owned());
        }
        for ancestor in ancestors.iter().take(CRUMBS).rev() {
            let block = self.index.block(*ancestor);
            let Some(Block::Bullet { inline, .. }) = document.parsed.blocks.get(block.start) else {
                continue;
            };
            let label = render::render_crumb(
                inline,
                document,
                context.names,
                context.targets,
                source,
                context.documents,
                self.show_brackets,
                asset,
            );
            crumbs.push(match block.anchor {
                Some(anchor) => format!(
                    "<a href=\"{}#source-block-{anchor}\">{label}</a>",
                    render::escape(source)
                ),
                None => label,
            });
        }
        format!(
            "<div class=\"breadcrumb block-parents\">{}</div>",
            crumbs.join("<span class=\"crumb-sep\" aria-hidden=\"true\"></span>")
        )
    }
}

/// Whether a group belongs to a reference section or to a query's results.
#[derive(Clone, Copy)]
enum GroupStyle {
    References,
    Query { grouped: bool },
}

/// Logseq's count text: `N Linked References`, `1 Linked Reference`, `F of N Linked References`.
pub(super) fn linked_heading(filtered: Option<usize>, count: usize) -> String {
    let noun = if count == 1 {
        "Linked Reference"
    } else {
        "Linked References"
    };
    match filtered {
        Some(filtered) => format!("{filtered} of {count} {noun}"),
        None => format!("{count} {noun}"),
    }
}

fn filter_state(filter: &Filter<String>) -> &'static str {
    match (filter.includes.is_empty(), filter.excludes.is_empty()) {
        (true, true) => "none",
        (false, true) => "include",
        (true, false) => "exclude",
        (false, false) => "mixed",
    }
}
