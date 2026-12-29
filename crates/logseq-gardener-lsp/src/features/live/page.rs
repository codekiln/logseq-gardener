//! A rendered page's `<main>`, cut into the part before the outline, one part per top-level
//! block and the part after, so an update sends only the blocks that changed.
//!
//! Each block of the outline carries `<span id="source-block-N">`, where `N` is the byte
//! offset of its bullet, so typing in one block changes the anchors of every block after it.
//! The parts are compared with each anchor replaced by a placeholder, and the anchors travel
//! on their own as a list of offsets and lines, which the browser writes back in order.

use serde_json::{Value, json};

const OUTLINE: &str = "<ul class=\"outline\">";
const ANCHOR: &str = "<span id=\"source-block-";
const PLACEHOLDER: &str = "<span data-lsg-source></span>";

/// The inside of a page's `<main>` element, cut at its top-level blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Main {
    /// Everything before the first top-level block, the outline's `<ul>` tag included.
    before: String,
    /// Each top-level `<li>` element with its children, anchors replaced by placeholders.
    blocks: Vec<String>,
    /// Everything after the last top-level block, the outline's `</ul>` included.
    after: String,
    /// Each placeholder's anchor offset and, when the text is known, the line it starts on,
    /// counted from 1, in document order.
    anchors: Vec<(usize, Option<usize>)>,
    /// Whether the cut found the outline. Without it, `before` holds all of `<main>`.
    cut: bool,
}

impl Main {
    /// The inside of `<main>` in a whole page, cut at its blocks. `text` is the text the page
    /// was rendered from, when known, which gives each block its line. `None` when the page has
    /// no `<main>`.
    pub(crate) fn of_page(html: &str, text: Option<&str>) -> Option<Self> {
        let (start, end) = main_range(html)?;
        Some(Self::cut(&html[start..end], text))
    }

    fn cut(main: &str, text: Option<&str>) -> Self {
        let whole = |main: &str| Self {
            before: main.to_owned(),
            blocks: Vec::new(),
            after: String::new(),
            anchors: Vec::new(),
            cut: false,
        };
        let Some(open) = main.find(OUTLINE) else {
            return whole(main);
        };
        let start = open + OUTLINE.len();
        let mut blocks = Vec::new();
        let mut depth = 0usize;
        let mut block_start = start;
        let mut at = start;
        let end = loop {
            let Some(next) = main[at..].find('<') else {
                return whole(main);
            };
            at += next;
            let tag = &main[at..];
            if tag.starts_with("<li") && matches!(tag.as_bytes().get(3), Some(b' ' | b'>')) {
                if depth == 0 {
                    block_start = at;
                }
                depth += 1;
                at += 3;
            } else if tag.starts_with("</li>") {
                if depth == 0 {
                    return whole(main);
                }
                depth -= 1;
                at += 5;
                if depth == 0 {
                    blocks.push(&main[block_start..at]);
                }
            } else if tag.starts_with("</ul>") && depth == 0 {
                break at;
            } else if depth == 0 {
                // Only blocks sit directly inside the outline.
                return whole(main);
            } else {
                at += 1;
            }
        };
        let mut anchors = Vec::new();
        let blocks = blocks
            .into_iter()
            .map(|block| take_anchors(block, text, &mut anchors))
            .collect();
        Self {
            before: main[..start].to_owned(),
            blocks,
            after: main[end..].to_owned(),
            anchors,
            cut: true,
        }
    }

    /// The inside of `<main>` again, each block with its anchor and its `data-lsg-line`.
    pub(crate) fn html(&self) -> String {
        let mut html = self.before.clone();
        let mut anchors = self.anchors.iter();
        for block in &self.blocks {
            let mut rest = block.as_str();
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
        }
        html.push_str(&self.after);
        html
    }

    /// The update that turns `self` into `new`: a splice of the top-level blocks when only
    /// blocks changed, the whole `<main>` when anything else changed, and the anchors when they
    /// moved. Empty when nothing changed.
    pub(crate) fn update(&self, new: &Self) -> serde_json::Map<String, Value> {
        let mut update = serde_json::Map::new();
        if !self.cut || !new.cut || self.before != new.before || self.after != new.after {
            if self != new {
                update.insert("main".to_owned(), json!(new.html()));
            }
            return update;
        }
        if self.blocks != new.blocks {
            let same_start = self
                .blocks
                .iter()
                .zip(&new.blocks)
                .take_while(|(old, new)| old == new)
                .count();
            let room = self.blocks.len().min(new.blocks.len()) - same_start;
            let same_end = self
                .blocks
                .iter()
                .rev()
                .zip(new.blocks.iter().rev())
                .take(room)
                .take_while(|(old, new)| old == new)
                .count();
            update.insert(
                "splice".to_owned(),
                json!({
                    "start": same_start,
                    "remove": self.blocks.len() - same_start - same_end,
                    "insert": new.blocks[same_start..new.blocks.len() - same_end],
                }),
            );
        }
        if self.anchors != new.anchors || update.contains_key("splice") {
            update.insert("anchors".to_owned(), json!(new.anchors));
        }
        update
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

/// `block` with each source anchor replaced by a placeholder, adding each anchor's offset and
/// line to `anchors`.
fn take_anchors(
    block: &str,
    text: Option<&str>,
    anchors: &mut Vec<(usize, Option<usize>)>,
) -> String {
    let mut out = String::with_capacity(block.len());
    let mut rest = block;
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
        let line = text.filter(|text| offset <= text.len()).map(|text| {
            text.as_bytes()[..offset]
                .iter()
                .filter(|&&byte| byte == b'\n')
                .count()
                + 1
        });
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
    fn cuts_the_top_level_blocks() {
        let cut = main(PAGE);
        assert!(cut.cut);
        assert_eq!(cut.blocks.len(), 3);
        assert_eq!(cut.before, "<h1>Fruit</h1><ul class=\"outline\">");
        assert_eq!(cut.after, "</ul><section>refs</section>");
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
    fn a_changed_block_is_one_splice() {
        let old = main(PAGE);
        let new = main(&PAGE.replace(">second<", ">second, edited<"));
        let update = old.update(&new);
        assert_eq!(update["splice"]["start"], 1);
        assert_eq!(update["splice"]["remove"], 1);
        assert_eq!(update["splice"]["insert"].as_array().unwrap().len(), 1);
        assert!(
            update["splice"]["insert"][0]
                .as_str()
                .unwrap()
                .contains("second, edited")
        );
    }

    #[test]
    fn moved_anchors_change_no_block() {
        let old = main(PAGE);
        let moved = PAGE.replace("source-block-38", "source-block-40");
        let update = old.update(&main(&moved));
        assert!(update.get("splice").is_none(), "{update:?}");
        assert_eq!(update["anchors"][3], json!([40, 5]));
    }

    #[test]
    fn an_added_block_removes_nothing() {
        let old = main(PAGE);
        let added = PAGE.replace(
            "<li class=\"lsg-card\">",
            "<li><span id=\"source-block-17\"></span>new</li><li class=\"lsg-card\">",
        );
        let update = old.update(&Main::of_page(&added, None).unwrap());
        assert_eq!(update["splice"]["start"], 1);
        assert_eq!(update["splice"]["remove"], 0);
        assert_eq!(update["splice"]["insert"].as_array().unwrap().len(), 1);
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
        assert_eq!(cut.html(), inside(&broken));
        assert!(main(PAGE).update(&cut).get("main").is_some());
    }
}
