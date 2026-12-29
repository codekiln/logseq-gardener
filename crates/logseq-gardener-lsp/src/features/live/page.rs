//! A rendered page's `<main>`, held as a tree of its blocks, so an update sends only the
//! deepest blocks that changed.
//!
//! Each `<li>` of the outline is a node: its own HTML, with each `<li>` nested directly inside
//! it replaced by a slot, and those nested items as its children. The root holds the rest of
//! `<main>`. A page whose blocks all sit under one top-level block, as a long podcast note
//! does, still sends one leaf block when one leaf changes.
//!
//! Each block also carries `<span id="source-block-N">`, where `N` is the byte offset of its
//! bullet, so typing in one block changes the anchors of every block after it. Nodes hold a
//! placeholder in place of each anchor, and the anchors travel on their own as a list of
//! offsets and lines, which the browser writes back in order.

use serde_json::{Value, json};

const OUTLINE: &str = "<ul class=\"outline\">";
const ANCHOR: &str = "<span id=\"source-block-";
const PLACEHOLDER: &str = "<span data-lsg-source></span>";
/// Stands for a nested item in its parent's own HTML. It cannot occur in rendered HTML,
/// which escapes `<`.
const SLOT: &str = "<lsg-slot>";

/// One block, or the root.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    own: String,
    children: Vec<Node>,
}

impl Node {
    /// `own` with each run of slots shown as one, so that adding or removing a sibling leaves
    /// the parent's shape alone.
    fn shape(&self) -> String {
        let mut shape = self.own.clone();
        let double = format!("{SLOT}{SLOT}");
        while shape.contains(&double) {
            shape = shape.replace(&double, SLOT);
        }
        shape
    }

    /// The HTML of the node and its children, anchors left as placeholders.
    fn html(&self, out: &mut String) {
        let mut children = self.children.iter();
        let mut rest = self.own.as_str();
        while let Some(found) = rest.find(SLOT) {
            out.push_str(&rest[..found]);
            if let Some(child) = children.next() {
                child.html(out);
            }
            rest = &rest[found + SLOT.len()..];
        }
        out.push_str(rest);
    }

    fn placeholder_html(&self) -> String {
        let mut out = String::new();
        self.html(&mut out);
        out
    }
}

/// The inside of a page's `<main>` element, as a tree of its blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Main {
    root: Node,
    /// Each placeholder's anchor offset and, when the text is known, the line it starts on,
    /// counted from 1, in document order.
    anchors: Vec<(usize, Option<usize>)>,
    /// Whether the outline was found and its `<li>` tags balance. Without it, the root holds
    /// all of `<main>` and updates send it whole.
    cut: bool,
}

impl Main {
    /// The inside of `<main>` in a whole page. `text` is the text the page was rendered from,
    /// when known, which gives each block its line. `None` when the page has no `<main>`.
    pub(crate) fn of_page(html: &str, text: Option<&str>) -> Option<Self> {
        let (start, end) = main_range(html)?;
        Some(Self::cut(&html[start..end], text))
    }

    fn cut(main: &str, text: Option<&str>) -> Self {
        let mut anchors = Vec::new();
        let main = take_anchors(main, text, &mut anchors);
        match tree(&main) {
            Some(root) => Self {
                root,
                anchors,
                cut: true,
            },
            None => Self {
                root: Node {
                    own: main,
                    children: Vec::new(),
                },
                anchors,
                cut: false,
            },
        }
    }

    /// The inside of `<main>` again, each block with its anchor and its `data-lsg-line`.
    pub(crate) fn html(&self) -> String {
        let placeholders = self.root.placeholder_html();
        let mut html = String::with_capacity(placeholders.len() + self.anchors.len() * 48);
        let mut anchors = self.anchors.iter();
        let mut rest = placeholders.as_str();
        while let Some(found) = rest.find(PLACEHOLDER) {
            html.push_str(&rest[..found]);
            if let Some((offset, line)) = anchors.next() {
                if let Some(line) = line
                    && let Some(item) = open_item(&html)
                {
                    html.insert_str(item + 3, &format!(" data-lsg-line=\"{line}\""));
                }
                html.push_str(&format!("{ANCHOR}{offset}\"></span>"));
            }
            rest = &rest[found + PLACEHOLDER.len()..];
        }
        html.push_str(rest);
        html
    }

    /// The update that turns `self` into `new`, as one change at the deepest place where they
    /// differ, plus the anchors when blocks or anchors changed. Empty when nothing changed.
    ///
    /// The change is one of: `main`, the whole `<main>`; `replace`, a block at a path of child
    /// positions with its new HTML; `splice`, items removed and inserted among the children of
    /// the block at a path, the empty path naming the outline.
    pub(crate) fn update(&self, new: &Self) -> serde_json::Map<String, Value> {
        let mut update = serde_json::Map::new();
        if self == new {
            return update;
        }
        if !self.cut || !new.cut {
            update.insert("main".to_owned(), json!(new.html()));
            return update;
        }
        let mut path = Vec::new();
        let (mut old_node, mut new_node) = (&self.root, &new.root);
        let change = loop {
            if old_node == new_node {
                break None;
            }
            if old_node.shape() != new_node.shape() {
                break Some(if path.is_empty() {
                    json!({ "main": new.html() })
                } else {
                    json!({ "replace": { "path": path, "html": new_node.placeholder_html() } })
                });
            }
            let (old, newer) = (&old_node.children, &new_node.children);
            let same_start = old.iter().zip(newer).take_while(|(a, b)| a == b).count();
            let room = old.len().min(newer.len()) - same_start;
            let same_end = old
                .iter()
                .rev()
                .zip(newer.iter().rev())
                .take(room)
                .take_while(|(a, b)| a == b)
                .count();
            let removed = old.len() - same_start - same_end;
            let inserted = &newer[same_start..newer.len() - same_end];
            if removed == 1 && inserted.len() == 1 {
                path.push(same_start);
                old_node = &old[same_start];
                new_node = &newer[same_start];
                continue;
            }
            break Some(json!({ "splice": {
                "path": path,
                "start": same_start,
                "remove": removed,
                "insert": inserted.iter().map(Node::placeholder_html).collect::<Vec<_>>(),
            }}));
        };
        if let Some(Value::Object(change)) = change {
            update.extend(change);
        }
        let structural = update.contains_key("splice") || update.contains_key("replace");
        if structural || (self.anchors != new.anchors && !update.contains_key("main")) {
            update.insert("anchors".to_owned(), json!(new.anchors));
        }
        update
    }
}

/// The outline of `main` as a tree, or `None` when it has no outline or its `<li>` tags do
/// not balance.
fn tree(main: &str) -> Option<Node> {
    let open = main.find(OUTLINE)?;
    let start = open + OUTLINE.len();
    let mut stack = vec![Node {
        own: main[..start].to_owned(),
        children: Vec::new(),
    }];
    let mut at = start;
    let mut copied = start;
    loop {
        at += main[at..].find('<')?;
        let tag = &main[at..];
        if tag.starts_with("<li") && matches!(tag.as_bytes().get(3), Some(b' ' | b'>')) {
            stack.last_mut()?.own.push_str(&main[copied..at]);
            stack.push(Node {
                own: String::new(),
                children: Vec::new(),
            });
            copied = at;
            at += 3;
        } else if tag.starts_with("</li>") {
            if stack.len() < 2 {
                return None;
            }
            at += 5;
            let mut node = stack.pop()?;
            node.own.push_str(&main[copied..at]);
            copied = at;
            let parent = stack.last_mut()?;
            parent.own.push_str(SLOT);
            parent.children.push(node);
        } else if tag.starts_with("</ul>") && stack.len() == 1 {
            let mut root = stack.pop()?;
            root.own.push_str(&main[copied..]);
            return Some(root);
        } else if stack.len() == 1 {
            // Only blocks sit directly inside the outline.
            return None;
        } else {
            at += 1;
        }
    }
}

/// The byte range of the inside of the first `<main …>` element.
fn main_range(html: &str) -> Option<(usize, usize)> {
    let open = html.find("<main")?;
    let start = open + html[open..].find('>')? + 1;
    let end = html.rfind("</main>")?;
    (end >= start).then_some((start, end))
}

/// Where the `<li` start tag that `html` ends with begins, when `html` ends with one.
fn open_item(html: &str) -> Option<usize> {
    let item = html.rfind('<')?;
    (html.ends_with('>')
        && html[item..].starts_with("<li")
        && matches!(html.as_bytes().get(item + 3), Some(b' ' | b'>')))
    .then_some(item)
}

/// `html` with each source anchor replaced by a placeholder, adding each anchor's offset and
/// line to `anchors`.
fn take_anchors(
    html: &str,
    text: Option<&str>,
    anchors: &mut Vec<(usize, Option<usize>)>,
) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    // Where each line after the first starts, to find an offset's line by binary search.
    let newlines: Option<Vec<usize>> = text.map(|text| {
        text.bytes()
            .enumerate()
            .filter_map(|(at, byte)| (byte == b'\n').then_some(at))
            .collect()
    });
    while let Some(found) = rest.find(ANCHOR) {
        let digits_start = found + ANCHOR.len();
        let tail = &rest[digits_start..];
        let parsed = tail.find("\"></span>").and_then(|end| {
            tail[..end]
                .parse::<usize>()
                .ok()
                .map(|offset| (offset, digits_start + end + "\"></span>".len()))
        });
        let Some((offset, anchor_end)) = parsed else {
            out.push_str(&rest[..digits_start]);
            rest = tail;
            continue;
        };
        let line = text
            .zip(newlines.as_ref())
            .filter(|(text, _)| offset <= text.len())
            .map(|(_, newlines)| newlines.partition_point(|&at| at < offset) + 1);
        out.push_str(&rest[..found]);
        out.push_str(PLACEHOLDER);
        anchors.push((offset, line));
        rest = &rest[anchor_end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<html><body><main><h1>Fruit</h1><ul class=\"outline\"><li><span id=\"source-block-0\"></span><a class=\"bullet\" href=\"#\"></a>first<ul><li><span id=\"source-block-8\"></span><a class=\"bullet\" href=\"#\"></a>child</li></ul></li><li class=\"lsg-card\"><span id=\"source-block-17\"></span><a class=\"bullet\" href=\"#\"></a>second<p>  continued<br></p></li><li><span id=\"source-block-38\"></span><a class=\"bullet\" href=\"#\"></a>third</li></ul><section>refs</section></main></body></html>";
    const TEXT: &str = "- first\n\t- child\n- second\n  continued\n- third\n";

    fn main(page: &str) -> Main {
        Main::of_page(page, Some(TEXT)).unwrap()
    }

    fn inside(page: &str) -> &str {
        let (start, end) = main_range(page).unwrap();
        &page[start..end]
    }

    #[test]
    fn holds_the_blocks_as_a_tree() {
        let cut = main(PAGE);
        assert!(cut.cut);
        assert_eq!(cut.root.children.len(), 3);
        assert_eq!(cut.root.children[0].children.len(), 1);
        assert!(
            cut.root
                .own
                .starts_with("<h1>Fruit</h1><ul class=\"outline\">")
        );
        assert!(cut.root.own.ends_with("</ul><section>refs</section>"));
    }

    #[test]
    fn marks_each_block_with_its_line() {
        let html = main(PAGE).html();
        for (line, word) in [(1, "first"), (2, "child"), (3, "second"), (5, "third")] {
            let at = html.find(word).unwrap();
            let item = html[..at].rfind("<li").unwrap();
            assert!(
                html[item..at].contains(&format!("data-lsg-line=\"{line}\"")),
                "{word}: {}",
                &html[item..at]
            );
        }
        assert!(
            html.contains("<li data-lsg-line=\"3\" class=\"lsg-card\">"),
            "{html}"
        );
        let unmarked = html
            .replace(" data-lsg-line=\"1\"", "")
            .replace(" data-lsg-line=\"2\"", "")
            .replace(" data-lsg-line=\"3\"", "")
            .replace(" data-lsg-line=\"5\"", "");
        assert_eq!(unmarked, inside(PAGE), "nothing else changes");
    }

    #[test]
    fn a_changed_block_is_replaced_alone() {
        let update = main(PAGE).update(&main(&PAGE.replace(">second<", ">second, edited<")));
        assert_eq!(update["replace"]["path"], json!([1]));
        assert!(
            update["replace"]["html"]
                .as_str()
                .unwrap()
                .contains("second, edited")
        );
    }

    #[test]
    fn a_changed_child_is_replaced_without_its_parent() {
        let update = main(PAGE).update(&main(&PAGE.replace(">child<", ">kid<")));
        assert_eq!(update["replace"]["path"], json!([0, 0]), "{update:?}");
        let html = update["replace"]["html"].as_str().unwrap();
        assert!(html.contains("kid") && !html.contains("first"), "{html}");
    }

    #[test]
    fn moved_anchors_change_no_block() {
        let moved = PAGE.replace("source-block-38", "source-block-40");
        let update = main(PAGE).update(&main(&moved));
        assert!(update.get("replace").is_none() && update.get("splice").is_none());
        assert_eq!(update["anchors"][3], json!([40, 5]));
    }

    #[test]
    fn an_added_block_removes_nothing() {
        let added = PAGE.replace(
            "<li class=\"lsg-card\">",
            "<li><span id=\"source-block-17\"></span>new</li><li class=\"lsg-card\">",
        );
        let update = main(PAGE).update(&Main::of_page(&added, None).unwrap());
        assert_eq!(update["splice"]["path"], json!([]));
        assert_eq!(update["splice"]["start"], 1);
        assert_eq!(update["splice"]["remove"], 0);
        assert_eq!(update["splice"]["insert"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn an_added_child_is_a_splice_under_its_parent() {
        let added = PAGE.replace("child</li></ul>", "child</li><li>sibling</li></ul>");
        let update = main(PAGE).update(&main(&added));
        assert_eq!(update["splice"]["path"], json!([0]), "{update:?}");
        assert_eq!(update["splice"]["start"], 1);
    }

    #[test]
    fn a_removed_block_inserts_nothing() {
        let removed = PAGE.replace(
            "<li><span id=\"source-block-38\"></span><a class=\"bullet\" href=\"#\"></a>third</li>",
            "",
        );
        let update = main(PAGE).update(&main(&removed));
        assert_eq!(update["splice"]["start"], 2);
        assert_eq!(update["splice"]["remove"], 1);
        assert_eq!(update["splice"]["insert"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn a_changed_title_sends_the_whole_main() {
        let update = main(PAGE).update(&main(&PAGE.replace("<h1>Fruit", "<h1>Fruits")));
        assert!(
            update["main"]
                .as_str()
                .unwrap()
                .starts_with("<h1>Fruits</h1>")
        );
    }

    #[test]
    fn nothing_changed_sends_nothing() {
        assert!(main(PAGE).update(&main(PAGE)).is_empty());
    }

    #[test]
    fn unbalanced_markup_sends_the_whole_main() {
        let broken = PAGE.replace("third</li></ul>", "third</ul>");
        let cut = main(&broken);
        assert!(!cut.cut);
        assert!(cut.html().contains("third</ul>"));
        assert!(cut.html().contains("<li data-lsg-line=\"5\">"));
        assert!(main(PAGE).update(&cut).get("main").is_some());
    }
}
