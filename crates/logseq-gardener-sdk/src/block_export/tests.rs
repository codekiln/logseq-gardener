use std::collections::HashMap;

use super::*;

#[derive(Default)]
struct Fake {
    blocks: HashMap<&'static str, &'static str>,
    pages: HashMap<&'static str, &'static str>,
}

impl ExportSource for Fake {
    fn block_content(&self, id: &str) -> Option<String> {
        self.blocks.get(id).map(|text| (*text).to_owned())
    }
    fn page_content(&self, name: &str) -> Option<String> {
        self.pages.get(name).map(|text| (*text).to_owned())
    }
}

fn text(content: &str, options: ExportOptions) -> String {
    export_blocks(content, ExportFormat::Text, &options, &NoSource)
}

const OUTLINE: &str = "- TODO [#A] a **b** [[P]] #tag\n  more `c`\n  id:: 6571a0a0-0000-4000-8000-000000000002\n\t- ## child\n\t\t- grand\n- next";

#[test]
fn text_writes_tabs_and_dashes_and_keeps_properties() {
    assert_eq!(
        text(OUTLINE, ExportOptions::default()),
        "- TODO [#A] a **b** [[P]] #tag\n  more `c`  \n  id:: 6571a0a0-0000-4000-8000-000000000002\n\t- ## child\n\t\t- grand\n- next\n"
    );
}

#[test]
fn text_without_indentation() {
    let options = ExportOptions {
        indent_style: IndentStyle::NoIndent,
        ..ExportOptions::default()
    };
    assert_eq!(
        text(OUTLINE, options),
        "TODO [#A] a **b** [[P]] #tag\nmore `c`\nid:: 6571a0a0-0000-4000-8000-000000000002\n## child\ngrand\nnext\n"
    );
}

#[test]
fn text_with_spaces_leaves_out_the_dashes() {
    let options = ExportOptions {
        indent_style: IndentStyle::Spaces,
        ..ExportOptions::default()
    };
    assert_eq!(text("- a\n\t- b", options), "a\n\tb\n");
}

#[test]
fn text_removes_brackets_emphasis_tags_and_properties() {
    let options = ExportOptions {
        remove_page_refs: true,
        remove_emphasis: true,
        remove_tags: true,
        remove_properties: true,
        ..ExportOptions::default()
    };
    assert_eq!(
        text(OUTLINE, options),
        "- TODO [#A] a b P \n  more `c`  \n\t- ## child\n\t\t- grand\n- next\n"
    );
}

#[test]
fn a_labelled_page_link_keeps_its_brackets() {
    let options = ExportOptions {
        remove_page_refs: true,
        ..ExportOptions::default()
    };
    assert_eq!(
        text("- [label]([[P]]) [[Q]]", options),
        "- [label]([[P]]) Q\n"
    );
}

#[test]
fn a_tag_inside_emphasis_stays_as_logseq_leaves_it() {
    let options = ExportOptions {
        remove_emphasis: true,
        remove_tags: true,
        ..ExportOptions::default()
    };
    assert_eq!(text("- **x #t** #u", options), "- x #t \n");
}

#[test]
fn newline_after_block_puts_a_blank_line_between_blocks() {
    let options = ExportOptions {
        newline_after_block: true,
        ..ExportOptions::default()
    };
    assert_eq!(text("- a\n\t- b\n- c", options), "- a\n\n\t- b\n\n- c\n");
}

#[test]
fn keep_only_the_top_level() {
    let options = ExportOptions {
        level: Some(1),
        ..ExportOptions::default()
    };
    assert_eq!(text(OUTLINE, options.clone()).lines().count(), 4);
    assert_eq!(text("- a\n\t- b\n- c", options), "- a\n- c\n");
}

#[test]
fn nested_emphasis_switches_its_marks() {
    assert_eq!(
        text("- **a *b* c**", ExportOptions::default()),
        "- **a _b_ c**\n"
    );
}

#[test]
fn code_blocks_and_timestamps() {
    // Logseq writes a `.+` repeater as `.`, and so does the port.
    assert_eq!(
        text(
            "- x\n  SCHEDULED: <2024-01-02 Tue 09:05 .+1w>\n\t- ```js\n\t  let a;\n\t  ```",
            ExportOptions::default()
        ),
        "- x\n  SCHEDULED: <2024-01-02 Tue 09:05 .1w>  \n\t-\n\t  ```js\n\t  let a;\n\t  ```\n"
    );
}

#[test]
fn a_block_reference_becomes_the_referenced_text() {
    let source = Fake {
        blocks: HashMap::from([(
            "6571a0a0-0000-4000-8000-000000000001",
            "- **target**\n\t- child",
        )]),
        ..Fake::default()
    };
    let content = "- see ((6571a0a0-0000-4000-8000-000000000001)) and ((6571a0a0-0000-4000-8000-00000000ffff))";
    assert_eq!(
        export_blocks(
            content,
            ExportFormat::Text,
            &ExportOptions::default(),
            &source
        ),
        "- see **target** and \n"
    );
}

#[test]
fn an_embed_becomes_the_embedded_blocks() {
    let source = Fake {
        blocks: HashMap::from([(
            "6571a0a0-0000-4000-8000-000000000001",
            "- target\n\t- child",
        )]),
        pages: HashMap::from([("P", "title:: P\n\n- one\n- two")]),
    };
    let content = "- a\n\t- {{embed ((6571a0a0-0000-4000-8000-000000000001))}}\n- {{embed [[P]]}}";
    assert_eq!(
        export_blocks(
            content,
            ExportFormat::Text,
            &ExportOptions::default(),
            &source
        ),
        "- a\n\t- target\n\t\t- child\n- one\n- two\n"
    );
}

#[test]
fn an_embed_of_itself_stops() {
    let source = Fake {
        blocks: HashMap::from([(
            "6571a0a0-0000-4000-8000-000000000001",
            "- {{embed ((6571a0a0-0000-4000-8000-000000000001))}}",
        )]),
        ..Fake::default()
    };
    let content = "- {{embed ((6571a0a0-0000-4000-8000-000000000001))}}";
    let result = export_blocks(
        content,
        ExportFormat::Text,
        &ExportOptions::default(),
        &source,
    );
    assert!(result.len() < 200, "{result}");
}

#[test]
fn opml_writes_an_outline_per_block() {
    assert_eq!(
        export_blocks(
            OUTLINE,
            ExportFormat::Opml,
            &ExportOptions::default(),
            &NoSource
        ),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\">\n  <head>\n    <title>untitled</title>\n  </head>\n  <body>\n    <outline text=\"TODO [#A] a **b** [[P]] #tag  more `c` \">\n      <outline text=\"child\">\n        <outline text=\"grand\"/>\n      </outline>\n    </outline>\n    <outline text=\"next\"/>\n  </body>\n</opml>"
    );
}

#[test]
fn opml_escapes_the_text() {
    let result = export_blocks(
        "- a < b & \"c\"",
        ExportFormat::Opml,
        &ExportOptions::default(),
        &NoSource,
    );
    assert!(
        result.contains("<outline text=\"a &lt; b &amp; &quot;c&quot;\"/>"),
        "{result}"
    );
}

#[test]
fn html_writes_a_list() {
    assert_eq!(
        export_blocks(
            OUTLINE,
            ExportFormat::Html,
            &ExportOptions::default(),
            &NoSource
        ),
        "<ul>\n  <li>TODO [#A] a <b>b</b><a>[[P]]</a><a>#tag</a><p>  more <code>c</code><br/></p></li>\n  <ul>\n    <li>child</li>\n    <ul>\n      <li>grand</li>\n    </ul>\n  </ul>\n  <li>next</li>\n</ul>"
    );
}

#[test]
fn html_links_and_escapes() {
    assert_eq!(
        export_blocks(
            "- [x](https://e.com) a<b",
            ExportFormat::Html,
            &ExportOptions::default(),
            &NoSource
        ),
        "<ul>\n  <li><a href=\"https://e.com\">x</a> a&lt;b</li>\n</ul>"
    );
}

#[test]
fn tree_content_rebuilds_the_selected_blocks_with_tabs() {
    let source = "- a\n  - b\n    more\n    id:: x\n  - c\n- d\n";
    let b = source.find("  - b").unwrap();
    let c = source.find("  - c").unwrap();
    assert_eq!(
        tree_content(source, &[b, c]).unwrap(),
        "- b\n  more\n  id:: x\n- c"
    );
    assert_eq!(
        tree_content(source, &[0, b]).unwrap(),
        "- a\n\t- b\n\t  more\n\t  id:: x\n\t- c"
    );
    assert_eq!(tree_content(source, &[1]), None);
}
