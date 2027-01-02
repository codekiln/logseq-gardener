//! Another page of the garden and its blocks, as a live view plugin reads them with
//! `host.getPage` and `host.getPageBlocksTree`, in the shape Logseq 0.10.15's `getPage` and
//! `getPageBlocksTree` give them.
//! https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L542-L548
//! https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L770-L776
//!
//! Also the pages below a namespace, as `host.getPagesFromNamespace` and
//! `host.getPagesTreeFromNamespace` list them, as Logseq's calls of the same names do.
//! https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L787-L797

use std::path::PathBuf;

use logseq_gardener_sdk::index::{GardenIndex, IndexedDocument, NamespacePage, PageId};
use logseq_gardener_sdk::journals::{JournalDate, parse_journal_reference};
use logseq_gardener_sdk::page_names::{built_in_page_title, has_outer_space, lookup_key};
use serde_json::{Map, Value, json};

use super::blocks;

/// The page a name finds, as Logseq's `get-page` finds the page entity whose `:block/name` is
/// the name in lower case.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Found {
    /// What `host.getPage` returns.
    pub(crate) page: Value,
    /// The page's file, relative to the garden root, when the page has one.
    pub(crate) file: Option<PathBuf>,
}

/// The page `name` finds, or `None` when Logseq would know no page by that name. A name that
/// parses as a uuid finds nothing, since `lsg` gives pages no uuids, and neither does one with
/// a space at either end, which Logseq keeps in the name. `today` is the date whose journal
/// Logseq creates when it starts, with or without a file.
pub(crate) fn find(index: &GardenIndex, name: &str, today: JournalDate) -> Option<Found> {
    let key = lookup_key(name);
    if key.is_empty() || is_uuid(&key) || has_outer_space(name) {
        return None;
    }
    // Each file whose title or alias is the name. Logseq's `get-page` reads the name alone,
    // so this skips the index's redirects, such as from an empty page to the page that lists
    // its title as an alias.
    let candidates: Vec<_> = index
        .documents()
        .filter(|document| {
            document.aliases.contains(&key)
                || document.title.as_deref().map(lookup_key).as_deref() == Some(&*key)
        })
        .collect();
    // A file whose title is the name is the page itself; the first by path answers when
    // several share the title.
    if let Some(document) = candidates
        .iter()
        .filter(|document| document.title.as_deref().map(lookup_key).as_deref() == Some(&*key))
        .min_by(|a, b| a.path().cmp(b.path()))
    {
        return Some(document_page(document, &key, name));
    }
    // An alias is a page of its own, which lists the page that names it and that page's
    // other aliases, as Logseq's graph parser writes it.
    // https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L65-L94
    let mut sources: Vec<_> = candidates
        .iter()
        .filter(|document| document.aliases.contains(&key))
        .collect();
    sources.sort_by(|a, b| a.path().cmp(b.path()));
    sources.dedup_by(|a, b| a.path() == b.path());
    if !sources.is_empty() {
        let mut names: Vec<String> = Vec::new();
        for source in &sources {
            let title = source.title.as_deref().map(lookup_key);
            for alias in title.into_iter().chain(source.aliases.iter().cloned()) {
                if alias != key && !names.contains(&alias) {
                    names.push(alias);
                }
            }
        }
        let spelling = sources
            .iter()
            .find_map(|source| source.page_spellings.get(&key))
            .unwrap_or(name.trim());
        let aliases = names
            .into_iter()
            .map(|name| json!({ "name": name }))
            .collect();
        return Some(Found {
            page: page_value(&key, spelling, None, Map::new(), aliases, None),
            file: None,
        });
    }
    // Logseq names a journal by the title the garden's date format gives it, so a name that
    // spells the date another way, such as `Dec 31st, 2026` in a garden that titles journals
    // `2026-12-31 Thu`, names no page, although a link written that way leads to the journal.
    let date = parse_journal_reference(name.trim(), index.journal_formats());
    if date.is_some_and(|date| lookup_key(&index.journal_title(date)) != key) {
        return None;
    }
    if date != Some(today) && !index.knows_page(name) {
        return None;
    }
    // A page with no file: a link, tag or property value names it, or it is a namespace
    // parent, a property key's page or a page Logseq creates in every graph.
    let journal = date;
    let spelling = match journal {
        Some(date) => index.journal_title(date),
        None => index
            .kept_page_name(name)
            .or_else(|| built_in_page_title(name).map(str::to_owned))
            .unwrap_or_else(|| name.trim().to_owned()),
    };
    Some(Found {
        page: page_value(&key, &spelling, journal, Map::new(), Vec::new(), None),
        file: None,
    })
}

/// The page of a file whose title has the lookup key `key`.
fn document_page(document: &IndexedDocument, key: &str, name: &str) -> Found {
    let properties = tree(document.source())
        .first()
        .filter(|block| block.pre_block)
        .map(|block| block.properties.clone())
        .unwrap_or_default();
    let aliases = document
        .aliases
        .iter()
        .map(|alias| json!({ "name": alias }))
        .collect::<Vec<_>>();
    Found {
        page: page_value(
            key,
            document.title.as_deref().unwrap_or(name),
            document.journal,
            properties,
            aliases,
            Some(document.path().to_string_lossy().as_ref()),
        ),
        file: Some(document.path().to_path_buf()),
    }
}

/// The pages below the namespace `name`, at every level, as Logseq 0.10.15's
/// `get-namespace-pages` follows its recursive `namespace` rule: the pages the `{{namespace}}`
/// hover lists, each as `host.getPage` returns it, with `namespace` naming the page directly
/// above it. With `tree`, the pages directly below `name`, each with its `children`, as
/// `get-namespace-hierarchy` nests them. A name that no page has, or that has a space at
/// either end, which Logseq keeps in the name, has nothing below it.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1579
pub(crate) fn namespace(index: &GardenIndex, name: &str, today: JournalDate, tree: bool) -> Value {
    if lookup_key(name).is_empty() || has_outer_space(name) {
        return json!([]);
    }
    let pages: Vec<(usize, Value)> = index
        .namespace_tree(name)
        .pages
        .iter()
        .map(|row| (row.depth, namespace_page(index, row, today)))
        .collect();
    if tree {
        Value::Array(nest(pages))
    } else {
        Value::Array(pages.into_iter().map(|(_, page)| page).collect())
    }
}

/// One page below a namespace, as `host.getPage` returns it, plus `namespace`. `find` searches
/// every file for a name, which makes a namespace of thousands of pages take seconds, so a
/// page whose file has its name as the title is read from that file, and a page with no file
/// takes the spelling the namespace's row gives it. Only an alias, or a title several files
/// share, goes through `find`.
fn namespace_page(index: &GardenIndex, row: &NamespacePage, today: JournalDate) -> Value {
    let key = lookup_key(&row.name);
    let document = row.path.as_deref().and_then(|path| index.document(path));
    let titled = document
        .filter(|document| document.title.as_deref().map(lookup_key).as_deref() == Some(&*key));
    let shared = matches!(index.page_id(&row.name), PageId::Ambiguous(_));
    let mut page = match (titled, document) {
        (Some(document), _) => document_page(document, &key, &row.name).page,
        (None, None) if !shared => {
            let journal = parse_journal_reference(&row.name, index.journal_formats())
                .filter(|date| lookup_key(&index.journal_title(*date)) == key);
            page_value(&key, &row.name, journal, Map::new(), Vec::new(), None)
        }
        _ => find(index, &row.name, today)
            .map(|found| found.page)
            .unwrap_or_else(|| unwritten(index, &row.name)),
    };
    let parent = key.rsplit_once('/').map(|(parent, _)| parent.to_owned());
    page["namespace"] = json!(parent.map(|name| json!({ "name": name })));
    page
}

/// Pages in tree order, each with its depth below the namespace, nested: each page takes the
/// pages one level deeper that follow it as its `children`.
fn nest(pages: Vec<(usize, Value)>) -> Vec<Value> {
    let mut roots: Vec<Value> = Vec::new();
    // The path of open pages, each with its depth.
    let mut open: Vec<(usize, Value)> = Vec::new();
    let close = |open: &mut Vec<(usize, Value)>, roots: &mut Vec<Value>| {
        let (_, page) = open.pop().expect("an open page");
        match open.last_mut() {
            Some((_, parent)) => parent["children"]
                .as_array_mut()
                .expect("children")
                .push(page),
            None => roots.push(page),
        }
    };
    for (depth, mut page) in pages {
        while open
            .last()
            .is_some_and(|(open_depth, _)| *open_depth >= depth)
        {
            close(&mut open, &mut roots);
        }
        page["children"] = json!([]);
        open.push((depth, page));
    }
    while !open.is_empty() {
        close(&mut open, &mut roots);
    }
    roots
}

/// The title Logseq 0.10.15's `page-handler/create!` makes a page under for `name`: trimmed,
/// without `[[ ]]` around it or `#` before it, and without one slash at either end.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L125-L145
pub(crate) fn created_title(name: &str) -> String {
    let mut title = name.trim();
    if let Some(inner) = title
        .strip_prefix("[[")
        .and_then(|rest| rest.strip_suffix("]]"))
    {
        title = inner;
    }
    let title = title.trim_start_matches('#');
    let title = title.strip_prefix('/').unwrap_or(title);
    title.strip_suffix('/').unwrap_or(title).to_owned()
}

/// The property lines Logseq 0.10.15's `insert-properties` writes for a plugin's
/// `properties`, in their order: each key in lower case with spaces as `-`, and a list as its
/// distinct items in `[[ ]]`, joined with `, `. A key or value that would write a line that
/// doesn't read back as the property, and a `null`, are left out.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L318-L334
pub(crate) fn property_lines(properties: &[(String, Value)]) -> Vec<String> {
    let text = |value: &Value| match value {
        Value::String(text) => Some(text.trim().to_owned()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    };
    properties
        .iter()
        .filter_map(|(key, value)| {
            let key = key.trim().to_lowercase().replace(' ', "-");
            if key.is_empty() || key.contains(':') || key.contains(['\n', '\r']) {
                return None;
            }
            let value = match value {
                Value::Array(items) => {
                    let mut names: Vec<String> = Vec::new();
                    for item in items {
                        let item = text(item)?;
                        let item = item
                            .strip_prefix("[[")
                            .and_then(|rest| rest.strip_suffix("]]"))
                            .unwrap_or(&item)
                            .to_owned();
                        if !names.contains(&item) {
                            names.push(item);
                        }
                    }
                    names
                        .iter()
                        .map(|name| format!("[[{name}]]"))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
                other => text(other)?,
            };
            (!value.contains(['\n', '\r'])).then(|| format!("{key}:: {value}"))
        })
        .collect()
}

/// The text Logseq 0.10.15 writes in a new page's file: the property lines, each ending in a
/// line break. Logseq adds no empty block after them, since the properties block already
/// makes the page non-empty when `create!` asks whether to add one. `None` when there are no
/// properties, since Logseq writes no file for a page whose only block is empty.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L170-L174
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/file.cljs#L45-L70
pub(crate) fn new_page_text(lines: &[String]) -> Option<String> {
    (!lines.is_empty()).then(|| lines.iter().map(|line| format!("{line}\n")).collect())
}

/// What `host.getPage` would return for a page titled `title` that no file holds yet, as
/// Logseq answers a page its `createPage` made in the database alone.
pub(crate) fn unwritten(index: &GardenIndex, title: &str) -> Value {
    let journal = parse_journal_reference(title, index.journal_formats())
        .filter(|date| lookup_key(&index.journal_title(*date)) == lookup_key(title));
    page_value(
        &lookup_key(title),
        title,
        journal,
        Map::new(),
        Vec::new(),
        None,
    )
}

fn page_value(
    name: &str,
    original: &str,
    journal: Option<JournalDate>,
    properties: Map<String, Value>,
    aliases: Vec<Value>,
    file: Option<&str>,
) -> Value {
    json!({
        "name": name,
        "originalName": original,
        "journal?": journal.is_some(),
        "journalDay": journal.map(|date| {
            i64::from(date.year()) * 10_000 + i64::from(date.month()) * 100 + i64::from(date.day())
        }),
        "properties": properties,
        "alias": aliases,
        "file": file.map(|path| json!({ "path": path })),
    })
}

fn is_uuid(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(at, byte)| match at {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        })
}

/// One block of a page's tree.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TreeBlock {
    /// The first line, counted from 1; `None` for text before the first bullet.
    pub(crate) line: Option<usize>,
    /// The block's own text, as `host.text` returns it.
    pub(crate) content: String,
    pub(crate) properties: Map<String, Value>,
    /// The `id::` value in lower case.
    pub(crate) uuid: Option<String>,
    /// Whether the block holds the page's properties: the text before the first bullet, or a
    /// first bullet that holds only properties.
    pub(crate) pre_block: bool,
    pub(crate) children: Vec<TreeBlock>,
}

impl TreeBlock {
    /// What `host.getPageBlocksTree` returns for the block. `version` is the page version the
    /// line belongs to, for the page the live view shows; without it, the name has no line.
    pub(crate) fn value(&self, version: Option<i32>) -> Value {
        let line = version.and(self.line);
        let mut value = json!({
            "content": self.content,
            "properties": self.properties,
            "uuid": self.uuid,
            "children": self.children.iter().map(|child| child.value(version)).collect::<Vec<_>>(),
            "block": {
                "uuid": self.uuid,
                "line": line,
                "version": line.and(version),
            },
        });
        if self.pre_block {
            value["preBlock?"] = json!(true);
        }
        value
    }
}

/// The blocks of a page's text as a tree. Each bullet starts a block, and a `- ` line inside
/// a code fence starts none; a block's parent is the nearest earlier bullet with less
/// indentation, as the live view reads blocks. Text before the first bullet forms a first
/// block of its own, as Logseq's parser makes a pre-block of it.
pub(crate) fn tree(text: &str) -> Vec<TreeBlock> {
    let (lines, _) = blocks::split_lines(text);
    let starts = blocks::outline(&lines);
    let mut roots: Vec<TreeBlock> = Vec::new();
    let first = starts.first().map_or(lines.len(), |(line, _)| *line);
    let before = lines[..first].join("\n");
    let before = before.trim_matches('\n').trim_end();
    if !before.trim().is_empty() {
        let mut block = leaf(None, before.to_owned());
        block.pre_block = true;
        roots.push(block);
    }
    // The path of open blocks, with each one's indentation width.
    let mut open: Vec<(usize, TreeBlock)> = Vec::new();
    let close = |open: &mut Vec<(usize, TreeBlock)>, roots: &mut Vec<TreeBlock>| {
        let (_, block) = open.pop().expect("an open block");
        match open.last_mut() {
            Some((_, parent)) => parent.children.push(block),
            None => roots.push(block),
        }
    };
    for (line, indent) in starts {
        let Some(own) = blocks::own_lines(text, line + 1) else {
            continue;
        };
        while open.last().is_some_and(|(width, _)| *width >= indent) {
            close(&mut open, &mut roots);
        }
        let mut block = leaf(Some(line + 1), own.text);
        // A first bullet with only properties holds the page's, as Logseq reads `- title::`.
        block.pre_block = roots.is_empty()
            && open.is_empty()
            && !block.content.trim().is_empty()
            && block
                .content
                .lines()
                .all(|line| blocks::property(line.trim_start()));
        open.push((indent, block));
    }
    while !open.is_empty() {
        close(&mut open, &mut roots);
    }
    roots
}

/// A block with no children yet, its properties and uuid read from its own text.
fn leaf(line: Option<usize>, content: String) -> TreeBlock {
    let properties = properties(&content);
    let uuid = own_properties(&content)
        .find(|(key, _)| key == "id")
        .map(|(_, value)| value.to_ascii_lowercase())
        .filter(|value| is_uuid(value));
    TreeBlock {
        line,
        content,
        properties,
        uuid,
        pre_block: false,
        children: Vec::new(),
    }
}

/// A block's property lines, as Logseq 0.10.15 reads them and `host.getBlockProperty` does:
/// the lines of the form `key:: value` right after the block's first line when that line is a
/// title, and from the first line otherwise. Each key as Logseq's parser stores it, in lower
/// case with `_` read as `-`.
fn own_properties(content: &str) -> impl Iterator<Item = (String, String)> + '_ {
    let lines: Vec<&str> = content.split('\n').collect();
    let first = lines.first().copied().unwrap_or_default();
    let title = !blocks::property(first.trim_start()) && {
        let first = first.trim_start();
        !["```", "~~~", ">", "|"]
            .iter()
            .any(|opening| first.starts_with(opening))
    };
    lines
        .into_iter()
        .skip(usize::from(title))
        .take_while(|line| blocks::property(line.trim_start()))
        .filter_map(|line| {
            let (key, value) = line.trim_start().split_once("::")?;
            Some((
                key.to_lowercase().replace('_', "-"),
                value.trim().to_owned(),
            ))
        })
}

/// A block's properties, each key in camel case as Logseq's `normalize-keyword-for-json` gives
/// it, such as `dueDate` for `due-date::`; the last value wins when a key repeats.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/sdk/utils.cljs#L6-L18
fn properties(content: &str) -> Map<String, Value> {
    own_properties(content)
        .map(|(key, value)| (camel_case(&key), Value::String(value)))
        .collect()
}

/// `due-date` as `dueDate`, as camel-snake-kebab's `->camelCase` writes a keyword's name.
fn camel_case(key: &str) -> String {
    let mut out = String::new();
    for (at, word) in key.split('-').filter(|word| !word.is_empty()).enumerate() {
        if at == 0 {
            out.push_str(word);
            continue;
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contents(blocks: &[TreeBlock]) -> Vec<String> {
        blocks.iter().map(|block| block.content.clone()).collect()
    }

    #[test]
    fn nest_gives_each_page_the_deeper_pages_after_it() {
        let page = |name: &str| json!({ "name": name });
        let roots = nest(vec![
            (0, page("a/b")),
            (1, page("a/b/c")),
            (2, page("a/b/c/d")),
            (1, page("a/b/e")),
            (0, page("a/f")),
        ]);
        let names = |pages: &Value| {
            pages
                .as_array()
                .unwrap()
                .iter()
                .map(|page| page["name"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        let roots = Value::Array(roots);
        assert_eq!(names(&roots), ["a/b", "a/f"]);
        assert_eq!(names(&roots[0]["children"]), ["a/b/c", "a/b/e"]);
        assert_eq!(names(&roots[0]["children"][0]["children"]), ["a/b/c/d"]);
        assert_eq!(roots[1]["children"], json!([]));
        assert_eq!(nest(Vec::new()), Vec::<Value>::new());
    }

    #[test]
    fn children_follow_indentation() {
        let roots = tree("- Tasks\n\t- TODO Write the plan\n\t- DONE Pick a name\n- Notes\n");
        assert_eq!(contents(&roots), ["Tasks", "Notes"]);
        assert_eq!(
            contents(&roots[0].children),
            ["TODO Write the plan", "DONE Pick a name"]
        );
        assert_eq!(roots[0].line, Some(1));
        assert_eq!(roots[0].children[1].line, Some(3));
        assert_eq!(roots[1].line, Some(4));
    }

    #[test]
    fn a_dash_inside_a_code_fence_starts_no_block() {
        let roots = tree("- code\n  ```\n  - not a block\n  ```\n- after\n");
        assert_eq!(roots.len(), 2);
        assert_eq!(roots[0].content, "code\n```\n- not a block\n```");
    }

    #[test]
    fn text_before_the_first_bullet_is_a_pre_block() {
        let roots = tree("\nstatus:: active\nalias:: PA\n\n- first\n");
        assert!(roots[0].pre_block);
        assert!(
            roots[0].content.starts_with("status::"),
            "{:?}",
            roots[0].content
        );
        assert_eq!(roots[0].line, None);
        assert_eq!(roots[0].properties["status"], "active");
        assert_eq!(roots[1].content, "first");
        assert!(!roots[1].pre_block);
    }

    #[test]
    fn a_first_bullet_of_properties_is_a_pre_block() {
        let roots = tree("- status:: active\n- first\n");
        assert!(roots[0].pre_block);
        assert!(!roots[1].pre_block);
    }

    #[test]
    fn properties_and_uuid() {
        let roots = tree(
            "- Plan\n  Due_Date:: [[Jan 2nd, 2027]]\n  id:: 6512A0F4-0000-4000-8000-000000000009\n  body:: after a title\n",
        );
        let block = &roots[0];
        assert_eq!(block.properties["dueDate"], "[[Jan 2nd, 2027]]");
        assert_eq!(
            block.uuid.as_deref(),
            Some("6512a0f4-0000-4000-8000-000000000009")
        );
        assert_eq!(block.properties["body"], "after a title");
        // A property line after the body text is text, not a property.
        let roots = tree("- Plan\n  more text\n  late:: no\n");
        assert!(roots[0].properties.is_empty());
    }

    #[test]
    fn a_name_carries_a_line_only_with_a_version() {
        let roots = tree("- one\n\t- two\n");
        let other = roots[0].value(None);
        assert_eq!(other["block"]["line"], Value::Null);
        assert_eq!(other["children"][0]["block"]["version"], Value::Null);
        let open = roots[0].value(Some(4));
        assert_eq!(
            open["children"][0]["block"],
            json!({ "uuid": null, "line": 2, "version": 4 })
        );
    }

    #[test]
    fn camel_case_keys() {
        assert_eq!(camel_case("due-date"), "dueDate");
        assert_eq!(
            camel_case("template-including-parent"),
            "templateIncludingParent"
        );
        assert_eq!(camel_case("status"), "status");
    }
}
