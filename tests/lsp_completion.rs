//! End-to-end tests of completion in `lsg lsp`: the built binary answers
//! `textDocument/completion` for text typed into a buffer of the fixture garden.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const DRAFT: &str = "pages/Draft.md";
const APPLE_BLOCK: &str = "66f1a2b0-0000-4000-8000-000000000001";

/// One open buffer, and the client that types into it.
struct Buffer {
    client: Client,
    uri: String,
    version: i64,
}

impl Buffer {
    /// Open a buffer the garden has no file for.
    fn open(garden: &Garden, options: Options) -> Self {
        let mut client = Client::start(garden, options);
        let uri = garden.uri(DRAFT);
        client.open(&uri, "");
        Self {
            client,
            uri,
            version: 1,
        }
    }

    /// Set the buffer to `typed` without its `|`, and ask for completion at the `|`.
    /// Returns the answer and the buffer's text.
    fn complete(&mut self, typed: &str) -> (Value, String) {
        let offset = typed.find('|').expect("the text marks the cursor with |");
        let text = typed.replacen('|', "", 1);
        self.version += 1;
        self.client.notify(
            "textDocument/didChange",
            json!({
                "textDocument": {"uri": self.uri, "version": self.version},
                "contentChanges": [{"text": text}],
            }),
        );
        let answer = self.client.request(
            "textDocument/completion",
            json!({
                "textDocument": {"uri": self.uri},
                "position": client::position_at(&text, offset, self.client.utf8),
            }),
        );
        (answer, text)
    }

    /// The buffer's text after the client accepts the item labelled `label`, with its
    /// `additionalTextEdits`.
    fn accept(&mut self, typed: &str, label: &str) -> String {
        let (answer, text) = self.complete(typed);
        let item = item(&answer, label);
        let utf8 = self.client.utf8;
        let mut edits: Vec<(usize, usize, &str)> = std::iter::once(&item["textEdit"])
            .chain(item["additionalTextEdits"].as_array().into_iter().flatten())
            .map(|edit| {
                let start = client::offset_of(&text, &edit["range"]["start"], utf8);
                let end = client::offset_of(&text, &edit["range"]["end"], utf8);
                (start, end, edit["newText"].as_str().unwrap())
            })
            .collect();
        edits.sort_by_key(|&(start, ..)| std::cmp::Reverse(start));
        let mut text = text;
        for (start, end, new_text) in edits {
            text.replace_range(start..end, new_text);
        }
        text
    }
}

fn labels(answer: &Value) -> Vec<&str> {
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["label"].as_str().unwrap())
        .collect()
}

fn item<'a>(answer: &'a Value, label: &str) -> &'a Value {
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["label"] == label)
        .unwrap_or_else(|| panic!("no {label} in {:?}", labels(answer)))
}

#[test]
fn the_server_advertises_completion_and_its_trigger_characters() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    assert_eq!(
        client.initialize_result["capabilities"]["completionProvider"]["triggerCharacters"],
        json!(["[", "#", "(", ":", "/", "<"])
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_page_link_offers_titles_aliases_namespaces_and_journals() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());

    // Right after the trigger nothing is listed, as in Logseq's menu, and the list grows as
    // the person types.
    let (answer, _) = buffer.complete("- [[|");
    assert_eq!(answer["isIncomplete"], true);
    assert!(labels(&answer).is_empty());
    for (typed, name) in [
        ("fru", "Fruit"),
        ("apple", "Fruit/Apple"),
        ("rec", "Recipes"),
        ("multi", "multi word"),
        ("pom", "Pomme"),
    ] {
        item(&buffer.complete(&format!("- [[{typed}|")).0, name);
    }

    let (answer, _) = buffer.complete("- See [[Fru|");
    assert_eq!(
        labels(&answer),
        ["Fruit", "Fruit/Pear", "Fruit/Apple", "Fruit/Quince"]
    );
    let apple = item(&answer, "Fruit/Apple");
    assert_eq!(apple["textEdit"]["newText"], "Fruit/Apple]]");
    assert_eq!(
        apple["textEdit"]["range"],
        json!({"start": {"line": 0, "character": 8}, "end": {"line": 0, "character": 11}})
    );
    // The typed text, so a client that sorts again keeps the server's order.
    assert_eq!(apple["filterText"], "Fru");
    // File.
    assert_eq!(apple["kind"], 17);
    // The items sort in ranked order.
    let sort: Vec<&str> = answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["sortText"].as_str().unwrap())
        .collect();
    assert_eq!(sort, ["0000", "0001", "0002", "0003"]);

    // An alias names its page and inserts the alias.
    let (answer, _) = buffer.complete("- [[Pom|");
    let alias = item(&answer, "Pomme");
    assert_eq!(alias["labelDetails"]["description"], "Fruit/Apple");
    assert_eq!(alias["detail"], "alias of Fruit/Apple");
    assert_eq!(alias["filterText"], "Pom");
    assert_eq!(alias["textEdit"]["newText"], "Pomme]]");

    // A namespace and `/`: that page, then the others shortest first.
    let (answer, _) = buffer.complete("- [[Fruit/|");
    assert_eq!(labels(&answer)[..3], ["Fruit", "Fruit/Pear", "Fruit/Apple"]);
    assert_eq!(
        buffer.accept("- [[Fruit/pe|", "Fruit/Pear"),
        "- [[Fruit/Pear]]"
    );
    // A namespace page that has no file of its own.
    garden.write("pages/Tools___Editor___Neovim.md", "- An editor\n");
    let uri = garden.uri("pages/Tools___Editor___Neovim.md");
    buffer.client.files_changed(&[(&uri, 1)]);
    let (answer, _) = buffer.complete("- [[Tools/|");
    assert_eq!(labels(&answer)[..2], ["Tools", "Tools/Editor"]);
    // Folder.
    assert_eq!(item(&answer, "Tools/Editor")["kind"], 19);

    // A journal by its title, and by a date in another format, with or without a file.
    let (answer, _) = buffer.complete("- [[jan 2|");
    assert_eq!(labels(&answer)[0], "Jan 2nd, 2026");
    assert_eq!(
        buffer.accept("- On [[2026-01-04|", "Jan 4th, 2026"),
        "- On [[Jan 4th, 2026]]"
    );
    let (answer, _) = buffer.complete("- On [[2026-01-04|");
    let journal = item(&answer, "Jan 4th, 2026");
    assert_eq!(journal["filterText"], "2026-01-04");
    assert_eq!(labels(&answer)[0], "Jan 4th, 2026");

    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_closing_pair_after_the_cursor_is_replaced() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    // `mini.pairs` wrote the `]]` when the person typed `[[`.
    assert_eq!(
        buffer.accept("- See [[Fru|]] today", "Fruit/Apple"),
        "- See [[Fruit/Apple]] today"
    );
    assert_eq!(buffer.accept("- [[rec|]]", "Recipes"), "- [[Recipes]]");
    assert_eq!(
        buffer.accept("- ((apple red|))", "An apple is red or green."),
        format!("- (({APPLE_BLOCK}))")
    );
    // Inside an embed, with the closing pair and braces already there.
    assert_eq!(
        buffer.accept("- {{embed [[Fru|]]}}", "Fruit/Pear"),
        "- {{embed [[Fruit/Pear]]}}"
    );
    assert_eq!(
        buffer.accept(
            "- {{embed ((pear tart|))}}",
            "Baked the pear tart from [[Recipes]]."
        ),
        "- {{embed ((66f1a2b0-0000-4000-8000-000000000004))}}"
    );
    // The closing pair of a later link stays.
    assert_eq!(
        buffer.accept("- [[Rec| and [[Fruit]]", "Recipes"),
        "- [[Recipes]] and [[Fruit]]"
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_page_that_only_links_and_tags_name_is_offered() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());

    // `Recipes` links `[[Fruit/Quince]]`, which has no file.
    let (answer, _) = buffer.complete("- [[Quin|");
    assert_eq!(labels(&answer), ["Fruit/Quince"]);
    let quince = item(&answer, "Fruit/Quince");
    assert_eq!(quince["detail"], "linked, no file yet");
    // File.
    assert_eq!(quince["kind"], 17);
    assert_eq!(quince["textEdit"]["newText"], "Fruit/Quince]]");

    // Among the pages one level beneath the typed namespace.
    let (answer, _) = buffer.complete("- [[Fruit/|");
    item(&answer, "Fruit/Quince");

    // `sweet` is only a tag and a `tags::` value.
    let (answer, _) = buffer.complete("- Cake #swe|");
    assert_eq!(labels(&answer), ["sweet"]);
    let (answer, _) = buffer.complete("- item\n  tags:: swe|");
    item(&answer, "sweet");

    // A link the unsaved buffer writes on another line counts at once.
    let (answer, _) = buffer.complete("- [[Brand New Thing]]\n- [[Brand|");
    assert_eq!(labels(&answer), ["Brand New Thing"]);
    // Once the buffer no longer writes it, the name is gone, and the name being typed,
    // with the closing pair an editor adds, is no page either.
    let (answer, _) = buffer.complete("- [[Brand Old Thing]]\n- [[Brand|]]");
    assert_eq!(labels(&answer), ["Brand Old Thing"]);
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_tag_offers_page_names_and_brackets_a_name_with_a_space() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- Cake #fru|");
    // `fru`, the tag being typed, is no page yet.
    assert_eq!(
        labels(&answer),
        ["Fruit", "Fruit/Pear", "Fruit/Apple", "Fruit/Quince"]
    );
    assert_eq!(item(&answer, "Fruit")["textEdit"]["newText"], "Fruit");
    assert_eq!(
        buffer.accept("- Cake #fru|", "Fruit/Apple"),
        "- Cake #Fruit/Apple"
    );
    assert_eq!(
        buffer.accept("- Cake #mul| and tea", "multi word"),
        "- Cake #[[multi word]] and tea"
    );
    // After `#[[` the name is a page link.
    assert_eq!(
        buffer.accept("- Cake #[[mul|]]", "multi word"),
        "- Cake #[[multi word]]"
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_block_reference_offers_blocks_by_their_text() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- ((|");
    // Every id a block writes, each once.
    assert_eq!(answer["items"].as_array().unwrap().len(), 4);
    assert_eq!(answer["isIncomplete"], true);

    let (answer, _) = buffer.complete("- See ((apart PEAR|");
    assert_eq!(labels(&answer), ["Store apart from [[Fruit/Pear]]."]);
    let block = &answer["items"][0];
    assert_eq!(block["labelDetails"]["description"], "Fruit/Apple");
    assert_eq!(block["filterText"], "apart PEAR");
    assert_eq!(
        block["textEdit"]["newText"],
        "66f1a2b0-0000-4000-8000-000000000002))"
    );
    // The block's every line, without its `id::`, for the client to show beside the menu.
    assert_eq!(block["documentation"]["kind"], "markdown");
    assert_eq!(
        block["documentation"]["value"],
        "Store apart from [[Fruit/Pear]]."
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_block_reference_matches_words_past_the_first_line() {
    let garden = Garden::copy();
    garden.write(
        "pages/Roof.md",
        "- Meeting notes\n  We chose the blue roof.\n",
    );
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- See ((blue roof|");
    assert_eq!(labels(&answer), ["Meeting notes"]);
    assert_eq!(
        answer["items"][0]["documentation"]["value"],
        "Meeting notes\nWe chose the blue roof."
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_block_reference_leaves_out_the_block_being_typed_in_and_its_parents() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    // Logseq 0.10.15's `get-matched-blocks` leaves out the block being edited and every
    // block above it, with an id or without one, so a block never refers to itself or to a
    // block that holds it. A sibling and a sibling's child are still offered.
    let outline = "\
- Roof plan outline
  id:: 66f1a2b0-0000-4000-8000-0000000000a1
\t- Roof plan sibling
\t\t- Roof plan nephew
\t- Roof plan parent
\t\tid:: 66f1a2b0-0000-4000-8000-0000000000a2
\t\t- Roof plan here ((roof plan|
";
    let (answer, _) = buffer.complete(outline);
    let mut offered = labels(&answer);
    offered.sort_unstable();
    assert_eq!(
        offered,
        ["Roof plan nephew", "Roof plan sibling"],
        "{answer:#}"
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_property_line_offers_keys_and_values() {
    let garden = Garden::copy();
    garden.write(
        "logseq/config.edn",
        &format!(
            "{}\n",
            garden
                .read("logseq/config.edn")
                .trim_end()
                .trim_end_matches('}')
                .to_owned()
                + "\n :block-hidden-properties #{:secret}}"
        ),
    );
    garden.write(
        "pages/Cards.md",
        "- What is a pear? #card\n  card-last-score:: 5\n  secret:: yes\n  source:: a book\n",
    );
    let mut buffer = Buffer::open(&garden, Options::default());

    let (answer, _) = buffer.complete("- Block\n  |");
    let keys = labels(&answer);
    for key in ["type", "alias", "tags", "id", "colour", "serves", "source"] {
        assert!(keys.contains(&key), "{key} is missing from {keys:?}");
    }
    // Logseq's card scheduling properties and `:block-hidden-properties` stay out.
    assert!(!keys.contains(&"card-last-score"), "{keys:?}");
    assert!(!keys.contains(&"secret"), "{keys:?}");
    // Before anything is typed, the keys come sorted, as Logseq's menu lists them.
    assert!(keys.windows(2).all(|pair| pair[0] <= pair[1]), "{keys:?}");
    assert_eq!(answer["isIncomplete"], true);
    // Property.
    assert_eq!(item(&answer, "type")["kind"], 10);

    assert_eq!(
        buffer.accept("- Block\n  ty|", "type"),
        "- Block\n  type:: "
    );
    assert_eq!(buffer.accept("col|", "colour"), "colour:: ");
    // The rest of the key and its `::` are replaced.
    assert_eq!(
        buffer.accept("- Block\n  se|x:: 8", "serves"),
        "- Block\n  serves:: 8"
    );

    // Values, right after the `:` trigger and after a space.
    let (answer, _) = buffer.complete("- Block\n  type::|");
    // Before anything is typed, the values come sorted.
    assert_eq!(labels(&answer), ["[[Category]]", "recipe"]);
    assert_eq!(
        buffer.accept("- Block\n  type::|", "recipe"),
        "- Block\n  type:: recipe"
    );
    assert_eq!(
        buffer.accept("- Block\n  type:: rec|", "recipe"),
        "- Block\n  type:: recipe"
    );
    // Value.
    let (answer, _) = buffer.complete("- Block\n  type:: |");
    assert_eq!(item(&answer, "recipe")["kind"], 12);

    // `tags::` and `alias::` offer the values already written, one name of a list at a
    // time, as Logseq's menu does.
    let (answer, _) = buffer.complete("tags:: sweet, Fru|");
    assert_eq!(labels(&answer), ["[[Fruit]]"]);
    assert_eq!(item(&answer, "[[Fruit]]")["kind"], 12);
    assert_eq!(
        buffer.accept("tags:: sweet, Fru|", "[[Fruit]]"),
        "tags:: sweet, [[Fruit]]"
    );
    assert_eq!(buffer.accept("alias:: py|", "Pyrus"), "alias:: Pyrus");
    let (answer, _) = buffer.complete("alias:: rec|");
    assert!(labels(&answer).is_empty(), "{:?}", labels(&answer));

    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn prose_and_unknown_documents_get_no_items() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    for prose in [
        "- An apple is red|",
        "- [[Fruit]] and|",
        "- # Heading|",
        "- Block\n  some wor|",
    ] {
        let (answer, _) = buffer.complete(prose);
        assert_eq!(answer["items"], json!([]), "{prose}");
        assert_eq!(answer["isIncomplete"], false, "{prose}");
    }
    // A document the server has no text for.
    let answer = buffer.client.request(
        "textDocument/completion",
        json!({
            "textDocument": {"uri": garden.uri("pages/Nowhere.md")},
            "position": {"line": 3, "character": 9},
        }),
    );
    assert_eq!(answer["items"], json!([]));
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_file_that_is_not_open_completes_from_its_text_on_disk() {
    let garden = Garden::copy();
    garden.write("pages/Half.md", "- Half typed [[Rec\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Half.md");
    let params = client.at(&uri, "- Half typed [[Rec\n", "[[Rec", 5);
    let answer = client.request("textDocument/completion", params);
    assert_eq!(labels(&answer), ["Recipes"]);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_link_to_an_asset_offers_the_files_beneath_assets() {
    let garden = Garden::copy();
    for file in [
        "assets/photo.png",
        "assets/Papers/paper one.pdf",
        "assets/Papers/paper one.pdf.dvc",
        "assets/.gitignore",
    ] {
        garden.write(file, "file");
    }
    let mut buffer = Buffer::open(&garden, Options::default());

    // Right after the folder: every file, without the hidden one and the one DVC writes.
    let (answer, _) = buffer.complete("- ![photo](../assets/|");
    assert_eq!(labels(&answer), ["Papers/paper one.pdf", "photo.png"]);
    assert_eq!(answer["isIncomplete"], true);
    let photo = item(&answer, "photo.png");
    assert_eq!(photo["kind"], 17);
    assert_eq!(photo["detail"], "asset file");
    assert_eq!(photo["filterText"], "");

    // The chosen file closes the link, and replaces a `)` that already follows.
    assert_eq!(
        buffer.accept("- ![photo](../assets/pho|", "photo.png"),
        "- ![photo](../assets/photo.png)"
    );
    assert_eq!(
        buffer.accept(
            "- See [paper](assets/pap|er.pdf) today",
            "Papers/paper one.pdf"
        ),
        "- See [paper](assets/Papers/paper%20one.pdf) today"
    );
    // A page property holds a link too.
    assert_eq!(
        buffer.accept("cover:: ![c](/assets/ph|)", "photo.png"),
        "cover:: ![c](/assets/photo.png)"
    );

    // A file written after the server started is offered on the next request.
    garden.write("assets/chart.svg", "file");
    let (answer, _) = buffer.complete("- ![chart](../assets/ch|");
    assert_eq!(labels(&answer), ["chart.svg"]);

    // Another destination offers nothing.
    for typed in [
        "- [site](https://example.com/assets/|",
        "- [note](../pages/|",
        "- [done](../assets/photo.png) |",
    ] {
        let (answer, _) = buffer.complete(typed);
        assert_eq!(labels(&answer), Vec::<&str>::new(), "{typed}");
    }
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn text_edits_use_the_negotiated_position_encoding() {
    let garden = Garden::copy();
    for utf8 in [true, false] {
        let options = Options {
            utf8,
            ..Options::default()
        };
        let mut buffer = Buffer::open(&garden, options);
        let (answer, _) = buffer.complete("- Café 🍎 [[Fru|]]");
        // `é` is two UTF-8 units and one UTF-16 unit; the apple is four and two.
        let (start, end) = if utf8 { (15, 20) } else { (12, 17) };
        assert_eq!(
            item(&answer, "Fruit")["textEdit"]["range"],
            json!({
                "start": {"line": 0, "character": start},
                "end": {"line": 0, "character": end},
            })
        );
        assert_eq!(
            buffer.accept("- Café 🍎 [[Fru|]] é", "Fruit"),
            "- Café 🍎 [[Fruit]] é"
        );
        assert_eq!(buffer.client.shutdown().code(), Some(0));
    }
}

#[test]
fn a_long_list_is_cut_and_marked_incomplete() {
    let garden = Garden::copy();
    for n in 0..150 {
        garden.write(
            &format!("pages/Note {n:03}.md"),
            &format!("- Note\n  key{n:03}:: value\n"),
        );
    }
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- [[note|");
    assert_eq!(answer["items"].as_array().unwrap().len(), 100);
    assert_eq!(answer["isIncomplete"], true);
    assert_eq!(labels(&answer)[0], "Note 000");
    // More typing reaches a page the cut list left out.
    let (answer, _) = buffer.complete("- [[note 149|");
    assert_eq!(labels(&answer)[0], "Note 149");

    let (answer, _) = buffer.complete("- Block\n  key|");
    assert_eq!(answer["items"].as_array().unwrap().len(), 100);
    assert_eq!(answer["isIncomplete"], true);
    let (answer, _) = buffer.complete("- Block\n  key14|");
    assert_eq!(answer["isIncomplete"], true);
    item(&answer, "key149");
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_planning_line_offers_dates_from_today() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- TODO Sow the beans\n  SCHEDULED: <|");
    let items = answer["items"].as_array().unwrap();
    assert_eq!(items.len(), 14);
    assert_eq!(answer["isIncomplete"], true);
    assert_eq!(items[0]["detail"], "today");
    assert_eq!(items[1]["detail"], "tomorrow");
    assert_eq!(items[0]["kind"], 23);
    let first = items[0]["label"].as_str().unwrap();
    assert_eq!(first.len(), "2026-12-04 Fri".len());
    assert_eq!(items[0]["textEdit"]["newText"], format!("{first}>"));

    // A typed date gets its weekday, and the `>` after the cursor is replaced.
    assert_eq!(
        buffer.accept("- TODO Sow\n\tDEADLINE: <2026-12-25|>", "2026-12-25 Fri"),
        "- TODO Sow\n\tDEADLINE: <2026-12-25 Fri>"
    );
    // A time and a repeater after the date stay.
    assert_eq!(
        buffer.accept(
            "- TODO Sow\n  SCHEDULED: <2026-12-24| Mon 10:00 .+1w>",
            "2026-12-24 Thu"
        ),
        "- TODO Sow\n  SCHEDULED: <2026-12-24 Thu 10:00 .+1w>"
    );
    // A bullet that starts with the keyword is the block's text, not a planning line.
    let (answer, _) = buffer.complete("- SCHEDULED: <|");
    assert!(labels(&answer).is_empty());
}

#[test]
fn an_angle_bracket_where_a_line_starts_offers_logseqs_block_commands() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- <|");
    assert_eq!(labels(&answer)[..3], ["Quote", "Src", "Query"]);
    assert_eq!(answer["isIncomplete"], true);

    let (answer, _) = buffer.complete("- Notes\n\t- <que|");
    let query = item(&answer, "Query");
    assert_eq!(query["kind"], 15);
    assert_eq!(query["detail"], "#+BEGIN_QUERY");
    assert_eq!(query["filterText"], "<que");
    assert_eq!(query["insertTextMode"], 1);
    assert!(query.get("insertTextFormat").is_none());
    // Without snippets the block is plain text at the line's indent.
    assert_eq!(
        buffer.accept("- Notes\n\t- <que|", "Query"),
        "- Notes\n\t- #+BEGIN_QUERY\n\t  \n\t  #+END_QUERY"
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));

    // A client that takes snippets gets the cursor inside the block.
    let options = Options {
        snippets: true,
        ..Options::default()
    };
    let mut buffer = Buffer::open(&garden, options);
    let (answer, _) = buffer.complete("- Block\n  <src|");
    let src = item(&answer, "Src");
    assert_eq!(src["insertTextFormat"], 2);
    assert_eq!(src["textEdit"]["newText"], "```$0\n\n```");
    assert_eq!(src["insertTextMode"], 2);
    let (answer, _) = buffer.complete("- <note|");
    assert_eq!(
        item(&answer, "Note")["textEdit"]["newText"],
        "#+BEGIN_NOTE\n  $0\n  #+END_NOTE"
    );
    // A snippet leaves out the line's own indent, which the client adds to each line.
    let (answer, _) = buffer.complete("- Notes\n\t- <que|");
    assert_eq!(
        item(&answer, "Query")["textEdit"]["newText"],
        "#+BEGIN_QUERY\n  $0\n  #+END_QUERY"
    );
    // A `<` inside a line is text.
    let (answer, _) = buffer.complete("- 3 <q|");
    assert!(labels(&answer).is_empty());
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_parenthesis_in_a_query_offers_its_filters_and_their_values() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- {{query (|}}");
    assert_eq!(labels(&answer)[..3], ["property", "task", "priority"]);
    let task = item(&answer, "task");
    assert_eq!(task["kind"], 14);
    assert_eq!(task["detail"], "(task TODO DOING)");
    assert_eq!(
        task["documentation"]["value"],
        "`(task TODO DOING)`\n\nBlocks whose task marker is one of these."
    );
    assert_eq!(
        buffer.accept("- {{query (and (task TODO) (ta|)}}", "task"),
        "- {{query (and (task TODO) (task )}}"
    );
    let (answer, _) = buffer.complete("- {{query (task TODO d|}}");
    assert_eq!(item(&answer, "DONE")["kind"], 12);
    assert!(!labels(&answer).contains(&"TODO"));
    assert_eq!(buffer.client.shutdown().code(), Some(0));

    // A client that takes snippets gets the cursor before the closing parenthesis.
    let options = Options {
        snippets: true,
        ..Options::default()
    };
    let mut buffer = Buffer::open(&garden, options);
    let (answer, _) = buffer.complete("- {{query (ta|}}");
    let task = item(&answer, "task");
    assert_eq!(task["insertTextFormat"], 2);
    assert_eq!(task["textEdit"]["newText"], "task $0)");
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_slash_after_white_space_offers_logseqs_slash_commands() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- /|");
    assert_eq!(labels(&answer)[..2], ["Page reference", "Page embed"]);
    assert_eq!(answer["isIncomplete"], true);

    let (answer, _) = buffer.complete("- see /under|");
    let underline = item(&answer, "Underline");
    assert_eq!(underline["kind"], 15);
    assert_eq!(underline["detail"], "<ins></ins>");
    assert_eq!(underline["filterText"], "/under");
    assert_eq!(
        buffer.accept("- see /under| more", "Underline"),
        "- see <ins></ins> more"
    );
    assert_eq!(buffer.accept("- see /link|", "Link"), "- see []()");
    // Today's journal and the time, from the local clock.
    let (answer, _) = buffer.complete("- /toda|");
    let today = item(&answer, "Today")["textEdit"]["newText"]
        .as_str()
        .unwrap();
    assert!(today.starts_with("[[") && today.ends_with("]]"), "{today}");
    let (answer, _) = buffer.complete("- /curr|");
    let time = item(&answer, "Current time")["textEdit"]["newText"]
        .as_str()
        .unwrap();
    assert!(time.len() == 5 && time.as_bytes()[2] == b':', "{time}");
    assert_eq!(buffer.client.shutdown().code(), Some(0));

    // A client that takes snippets gets the cursor where Logseq puts it.
    let options = Options {
        snippets: true,
        ..Options::default()
    };
    let mut buffer = Buffer::open(&garden, options);
    let (answer, _) = buffer.complete("- /query|");
    let query = item(&answer, "Query");
    assert_eq!(query["insertTextFormat"], 2);
    assert_eq!(query["textEdit"]["newText"], "{{query $0\\}\\}");
    // A link asks for the URL first and then the label, as Logseq's `/Link` does, and
    // `Tab` moves from one to the other.
    let (answer, _) = buffer.complete("- see /link|");
    let link = item(&answer, "Link");
    assert_eq!(link["detail"], "[]()");
    assert_eq!(link["textEdit"]["newText"], "[$2]($1)$0");
    let (answer, _) = buffer.complete("- /image|");
    assert_eq!(
        item(&answer, "Image link")["textEdit"]["newText"],
        "![$2]($1)$0"
    );
    // A `/` inside a word or a link is text.
    let (answer, _) = buffer.complete("- and/or|");
    assert!(labels(&answer).is_empty());
    let (answer, _) = buffer.complete("- [[Fruit/Pe|");
    assert!(!labels(&answer).contains(&"Page reference"));
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_slash_offers_the_gardens_templates() {
    let garden = Garden::copy();
    garden.write(
        "pages/Templates.md",
        "- Weekly review\n  template:: Weekly\n\t- Notes for <% current page %>\n\t- Plans\n",
    );
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- /|");
    let names = labels(&answer);
    let underline = names.iter().position(|name| *name == "Underline").unwrap();
    assert_eq!(names[underline + 1], "Template: Weekly");
    assert_eq!(
        buffer.accept("- /week|", "Template: Weekly"),
        "- Weekly review\n\t- Notes for [[Draft]]\n\t- Plans"
    );
    assert_eq!(
        buffer.accept("- pears /week|\n\t- pips", "Template: Weekly"),
        "- pears \n\t- Weekly review\n\t\t- Notes for [[Draft]]\n\t\t- Plans\n\t- pips"
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_slash_command_that_changes_the_block_edits_its_first_line() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- buy pears /todo|");
    let todo = item(&answer, "TODO");
    assert_eq!(todo["detail"], "TODO");
    assert_eq!(todo["textEdit"]["newText"], "");
    assert_eq!(
        buffer.accept("- buy pears /todo|", "TODO"),
        "- TODO buy pears "
    );
    assert_eq!(
        buffer.accept("- TODO buy pears /a|", "A"),
        "- TODO [#A] buy pears "
    );
    assert_eq!(
        buffer.accept("- Pears\n  more about pears /h2|", "h2"),
        "- ## Pears\n  more about pears "
    );
    // On an empty block the change takes the command's place.
    assert_eq!(buffer.accept("- /done|", "DONE"), "- DONE ");
    // A first line that is a property holds no text to mark.
    let (answer, _) = buffer.complete("- id:: 1\n  /todo|");
    assert!(!labels(&answer).contains(&"TODO"));
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn a_slash_command_that_starts_or_ends_a_task_writes_the_clock() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- buy pears /doing|");
    assert_eq!(item(&answer, "DOING")["detail"], "DOING");
    let written = buffer.accept("- buy pears /doing|\n- next", "DOING");
    let (first, rest) = written.split_once('\n').unwrap();
    assert_eq!(first, "- DOING buy pears ");
    let clock = rest
        .strip_prefix("  :LOGBOOK:\n  CLOCK: [")
        .and_then(|rest| rest.strip_suffix("]\n  :END:\n- next"))
        .unwrap_or_else(|| panic!("{written}"));
    assert_eq!(clock.len(), "2026-12-05 Sat 04:30:00".len(), "{clock}");
    // `/DONE` closes the open line with its duration.
    let written = buffer.accept(
        "- DOING buy pears /done|\n  :LOGBOOK:\n  CLOCK: [2026-12-01 Tue 08:00:00]\n  :END:",
        "DONE",
    );
    assert!(
        written
            .starts_with("- DONE buy pears \n  :LOGBOOK:\n  CLOCK: [2026-12-01 Tue 08:00:00]--["),
        "{written}"
    );
    assert!(written.contains("] =>  "), "{written}");
    assert!(written.ends_with("\n  :END:"), "{written}");
    assert_eq!(buffer.client.shutdown().code(), Some(0));

    // A client that takes snippets keeps the cursor on the block's first line.
    let options = Options {
        snippets: true,
        ..Options::default()
    };
    let mut buffer = Buffer::open(&garden, options);
    let (answer, _) = buffer.complete("- buy pears /doing|");
    let doing = item(&answer, "DOING");
    let new_text = doing["textEdit"]["newText"].as_str().unwrap();
    assert!(new_text.starts_with("$0\n  :LOGBOOK:\n"), "{new_text}");
    assert_eq!(doing["additionalTextEdits"][0]["newText"], "DOING ");
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn scheduled_and_deadline_write_a_planning_line_with_todays_date() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- buy pears /sched|");
    let scheduled = item(&answer, "Scheduled");
    let detail = scheduled["detail"].as_str().unwrap();
    assert!(
        detail.starts_with("SCHEDULED: <") && detail.ends_with('>'),
        "{detail}"
    );
    assert_eq!(
        buffer.accept("- buy pears /sched|", "Scheduled"),
        format!("- buy pears \n  {detail}")
    );
    // The block's own deadline gets today's date in its place.
    let written = buffer.accept(
        "- buy pears /dead|\n  DEADLINE: <2020-01-01 Wed>\n- next",
        "Deadline",
    );
    assert_eq!(written.matches("DEADLINE: <").count(), 1, "{written}");
    assert!(!written.contains("2020"), "{written}");
    assert!(written.ends_with(">\n- next"), "{written}");
    // An empty block has nothing to schedule.
    let (answer, _) = buffer.complete("- /sched|");
    assert!(!labels(&answer).contains(&"Scheduled"));
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn number_list_toggles_the_blocks_order_list_property() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- step one /num|");
    let number = item(&answer, "Number list");
    assert_eq!(number["detail"], "logseq.order-list-type:: number");
    assert_eq!(
        buffer.accept("- step one /num|\n  id:: 1\n- next", "Number list"),
        "- step one \n  id:: 1\n  logseq.order-list-type:: number\n- next"
    );
    assert_eq!(
        buffer.accept(
            "- step one /num|\n  logseq.order-list-type:: number\n- next",
            "Number list"
        ),
        "- step one \n- next"
    );
    // An empty block has nothing to number.
    let (answer, _) = buffer.complete("- /num|");
    assert!(!labels(&answer).contains(&"Number list"));
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn number_children_toggles_the_property_on_each_child() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- steps /num|\n\t- one\n\t- two");
    let number = item(&answer, "Number children");
    assert_eq!(number["detail"], "logseq.order-list-type:: number");
    assert_eq!(number["additionalTextEdits"].as_array().unwrap().len(), 2);
    assert_eq!(
        buffer.accept("- steps /num|\n\t- one\n\t- two", "Number children"),
        "- steps \n\t- one\n\t  logseq.order-list-type:: number\n\t- two\n\t  logseq.order-list-type:: number"
    );
    assert_eq!(
        buffer.accept(
            "- steps /num|\n\t- one\n\t  logseq.order-list-type:: number\n\t- two",
            "Number children"
        ),
        "- steps \n\t- one\n\t- two"
    );
    // A block without children has none to number.
    let (answer, _) = buffer.complete("- steps /num|\n- next");
    assert!(!labels(&answer).contains(&"Number children"));
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

#[test]
fn code_block_and_calculator_write_a_fenced_block_at_the_blocks_indent() {
    let garden = Garden::copy();
    let mut buffer = Buffer::open(&garden, Options::default());
    let (answer, _) = buffer.complete("- /calc|");
    let calculator = item(&answer, "Calculator");
    assert_eq!(calculator["detail"], "```calc");
    assert_eq!(calculator["insertTextMode"], 1);
    // Without snippets the block is plain text at the block's indent.
    assert_eq!(
        buffer.accept("- Notes\n\t- sum /calc|", "Calculator"),
        "- Notes\n\t- sum \n\t  ```calc\n\t  \n\t  ```"
    );
    // Text after the command goes on the line after the block.
    assert_eq!(
        buffer.accept("- /code| tail\n- next", "Code block"),
        "- ```\n  ```\n  tail\n- next"
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));

    // A client that takes snippets gets the cursor where Logseq puts it, and adds the
    // line's own indent to each later line.
    let options = Options {
        snippets: true,
        ..Options::default()
    };
    let mut buffer = Buffer::open(&garden, options);
    let (answer, _) = buffer.complete("- Notes\n\t- /code|");
    let code = item(&answer, "Code block");
    assert_eq!(code["insertTextFormat"], 2);
    assert_eq!(code["textEdit"]["newText"], "```$0\n  ```");
    let (answer, _) = buffer.complete("- sum /calc|");
    assert_eq!(
        item(&answer, "Calculator")["textEdit"]["newText"],
        "\n  ```calc\n  $0\n  ```"
    );
    assert_eq!(buffer.client.shutdown().code(), Some(0));
}

/// A journal whose blocks open with the same words, as a day's journal does when a person
/// writes several entries that begin "Today the Neovim ...", and one block longer than the
/// menu's label.
const LOOKALIKES: &str = "\
- Today the Neovim plugin learned to complete block references · #1128
- Today lsg became a Neovim plugin that a reader installs with one line
- Today the Neovim guide started from the plugin: a reader installs it with one line, opens a page, types two parentheses and picks a block, then follows the reference to the block and back again with the jump keys that LazyVim already has · #1131
";

#[test]
fn a_long_block_with_no_id_is_offered_while_its_opening_words_are_typed() {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{}\n");
    garden.write("journals/2026_12_15.md", LOOKALIKES);
    let long = LOOKALIKES.lines().nth(2).unwrap().trim_start_matches("- ");
    let words: Vec<&str> = long.split(' ').collect();

    for (page, open_text) in [
        // The block's own journal, where the line being typed is the last bullet.
        ("journals/2026_12_15.md", LOOKALIKES.to_string()),
        // Another page.
        (DRAFT, String::new()),
    ] {
        let mut client = Client::start(&garden, Options::default());
        let uri = garden.uri(page);
        client.open(&uri, &open_text);
        let mut buffer = Buffer {
            client,
            uri,
            version: 1,
        };
        for count in 1..=words.len() {
            let typed = format!("{open_text}- See (({}|", words[..count].join(" "));
            let (answer, _) = buffer.complete(&typed);
            let offered = answer["items"]
                .as_array()
                .unwrap()
                .iter()
                // The label holds the block's text, cut short and marked with "…" when the text is
                // longer than the menu.
                .any(|item| {
                    let label = item["label"].as_str().unwrap();
                    long.starts_with(label.trim_end_matches('…').trim_end())
                });
            // Typing three words or more narrows the menu to the blocks that hold them.
            if count >= 3 {
                assert!(
                    offered,
                    "{page}: after {count} words the menu holds {:?}",
                    labels(&answer)
                );
            }
        }
        assert_eq!(buffer.client.shutdown().code(), Some(0));
    }
}
