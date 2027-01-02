//! End-to-end tests of the live web view that `lsg.liveView` starts: the page drawn from the
//! unsaved buffer, an update per change, edits from the browser settled by the next change,
//! and the checks that keep other sites out.

#[path = "lsp/client.rs"]
mod client;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::mpsc;
use std::time::Duration;

use client::{Client, Garden, Options, Runtime};
use serde_json::{Value, json};

const FRUIT: &str = "pages/Fruit.md";
const TEXT: &str = "- first\n\t- child\n- second\n  continued\n- third\n";

/// A garden that holds only `pages/Fruit.md`.
fn garden() -> Garden {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    garden.write(FRUIT, TEXT);
    garden
}

/// One HTTP exchange: the status line, the headers and the body.
struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

fn exchange(host: &str, request: &str) -> Reply {
    let mut stream = TcpStream::connect(host).unwrap();
    // Every read below has a time limit, so a reply that never comes fails the test.
    stream.set_read_timeout(Some(client::TIMEOUT)).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let status = line.split_whitespace().nth(1).unwrap().parse().unwrap();
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        if header.trim().is_empty() {
            break;
        }
        let (name, value) = header.split_once(':').unwrap();
        headers.push((name.trim().to_owned(), value.trim().to_owned()));
    }
    let mut body = String::new();
    reader.read_to_string(&mut body).unwrap();
    Reply {
        status,
        headers,
        body,
    }
}

fn get(host: &str, path: &str) -> Reply {
    exchange(
        host,
        &format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
    )
}

fn post_edit(host: &str, token: Option<&str>, body: &Value) -> Reply {
    post(host, "edit", token, body)
}

fn post(host: &str, route: &str, token: Option<&str>, body: &Value) -> Reply {
    let body = body.to_string();
    let token = token.map_or_else(String::new, |token| {
        format!("X-Lsg-Live-Token: {token}\r\n")
    });
    exchange(
        host,
        &format!(
            "POST /_lsg/live/{route} HTTP/1.1\r\nHost: {host}\r\n{token}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    )
}

/// The live view's settings that a page carries.
fn settings(page: &str) -> Value {
    let start = page
        .find("<script data-lsg-live type=\"application/json\">")
        .unwrap();
    let rest = &page[start..];
    let json = &rest[rest.find('>').unwrap() + 1..rest.find("</script>").unwrap()];
    serde_json::from_str(&json.replace("<\\/", "</")).unwrap()
}

/// Start the view for the open page and fetch the page: the host, the page and its settings.
fn open_view(client: &mut Client, uri: &str) -> (String, String, Value) {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri]}),
    );
    let url = answer["url"].as_str().unwrap();
    let rest = url.strip_prefix("http://").unwrap();
    let (host, path) = rest.split_at(rest.find('/').unwrap());
    assert!(host.starts_with("127.0.0.1:"), "{url}");
    let opened = get(host, path);
    assert_eq!(opened.status, 302, "{}", opened.body);
    let page = get(host, opened.header("Location").unwrap());
    assert_eq!(page.status, 200, "{}", page.body);
    let settings = settings(&page.body);
    (host.to_owned(), page.body, settings)
}

/// Read the updates of the page at `route` on a thread, one JSON value per update. Returns
/// once the stream's headers arrive, which the view sends after it queues the subscription.
/// The view may take that subscription in one batch with the change the test makes next, so
/// a change in the same batch must still reach the browser that subscribed.
fn updates(host: &str, route: &str, serial: u64) -> mpsc::Receiver<Value> {
    let mut stream = TcpStream::connect(host).unwrap();
    write!(
        stream,
        "GET /_lsg/live/events?route={route}&serial={serial} HTTP/1.1\r\nHost: {host}\r\n\r\n"
    )
    .unwrap();
    stream.set_read_timeout(Some(client::TIMEOUT)).unwrap();
    let mut reader = BufReader::new(stream);
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        if header.trim().is_empty() {
            break;
        }
    }
    // The thread below waits on the stream as long as it stays open; `next` gives each
    // update its time limit.
    reader.get_ref().set_read_timeout(None).unwrap();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        for line in reader.lines() {
            let Ok(line) = line else { return };
            if let Some(data) = line.strip_prefix("data: ")
                && sender.send(serde_json::from_str(data).unwrap()).is_err()
            {
                return;
            }
        }
    });
    receiver
}

#[track_caller]
fn next(updates: &mpsc::Receiver<Value>) -> Value {
    updates
        .recv_timeout(Duration::from_secs(30))
        .expect("the view sent no update")
}

#[test]
fn draws_the_unsaved_buffer_and_sends_each_change() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = TEXT.replace("- third", "- pear\n- third");
    client.open(&uri, &text);
    let (host, page, settings) = open_view(&mut client, &uri);
    assert!(
        page.contains(">pear</li>"),
        "the unsaved block shows: {page}"
    );
    for (line, word) in [
        (1, "first"),
        (2, "child"),
        (3, "second"),
        (5, "pear"),
        (6, "third"),
    ] {
        let at = page.find(&format!(">{word}")).unwrap();
        let item = page[..at].rfind("<li").unwrap();
        assert!(
            page[item..at].contains(&format!("data-lsg-line=\"{line}\"")),
            "{word} starts on line {line}: {}",
            &page[item..at]
        );
    }
    assert_eq!(settings["version"], 1);
    assert_eq!(settings["source"], FRUIT);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());
    // A second call reuses the view.
    let again = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri]}),
    );
    assert!(again["url"].as_str().unwrap().contains(&host));

    client.replace(&uri, 2, &text, "second", "second!");
    let update = next(&updates);
    assert_eq!(update["version"], 2);
    assert_eq!(update["replace"]["path"], json!([1]), "{update}");
    let replaced = update["replace"]["html"].as_str().unwrap();
    assert!(replaced.contains("second!"));
    assert!(
        !replaced.contains("first"),
        "only the changed block travels"
    );
    client.shutdown();
}

#[test]
fn an_edit_from_the_browser_lands_in_the_buffer() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // The editor shows the block's own text.
    let block = exchange(
        &host,
        &format!(
            "GET /_lsg/live/block?source={FRUIT}&line=3&version=1 HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(block.status, 200, "{}", block.body);
    let block: Value = serde_json::from_str(&block.body).unwrap();
    assert_eq!(block["text"], "second\ncontinued");

    let edit = json!({"source": FRUIT, "line": 3, "version": 1, "content": "second, edited"});
    let sent = {
        let (host, token, edit) = (host.clone(), token.clone(), edit.clone());
        std::thread::spawn(move || post_edit(&host, Some(&token), &edit))
    };
    let request = client.wait_for_server_request("workspace/applyEdit");
    let change = &request["edit"]["documentChanges"][0];
    assert_eq!(
        change["textDocument"]["version"], 1,
        "the edit names the version"
    );
    let edit_range = &change["edits"][0]["range"];
    let new_text = change["edits"][0]["newText"].as_str().unwrap();
    assert_eq!(new_text, "- second, edited\n");
    // Neovim applies the edit and sends the change.
    let start = client::offset_of(TEXT, &edit_range["start"], client.utf8);
    let end = client::offset_of(TEXT, &edit_range["end"], client.utf8);
    let mut edited = TEXT.to_owned();
    edited.replace_range(start..end, new_text);
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": 2},
            "contentChanges": [{"range": edit_range, "text": new_text}],
        }),
    );
    let reply = sent.join().unwrap();
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(
        result,
        json!({"result": "landed", "line": 3, "version": 2}),
        "a landed edit names the block's line in the page version that holds it"
    );
    assert_eq!(edited, "- first\n\t- child\n- second, edited\n- third\n");
    assert_eq!(garden.read(FRUIT), TEXT, "the file stays unsaved");

    // An edit from the drawing of version 1 no longer lands, and Neovim is not asked.
    let asked = client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .count();
    let stale = post_edit(&host, Some(&token), &edit);
    let stale: Value = serde_json::from_str(&stale.body).unwrap();
    assert_eq!(stale["result"], "stale");
    client.request("workspace/symbol", json!({"query": ""}));
    let asked_after = client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .count();
    assert_eq!(asked, asked_after);
    client.shutdown();
}

#[test]
fn an_edit_that_neovim_drops_is_stale_and_one_without_a_change_times_out() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let edit = json!({"source": FRUIT, "line": 5, "version": 1, "content": "end"});
    let sent = {
        let (host, token, edit) = (host.clone(), token.clone(), edit.clone());
        std::thread::spawn(move || post_edit(&host, Some(&token), &edit))
    };
    client.wait_for_server_request("workspace/applyEdit");
    // Neovim answers `applied: true` but its next change is the person's own typing.
    client.replace(&uri, 2, TEXT, "first", "first!");
    let result: Value = serde_json::from_str(&sent.join().unwrap().body).unwrap();
    assert_eq!(result["result"], "stale");

    let text = TEXT.replace("first", "first!");
    let edit = json!({"source": FRUIT, "line": 5, "version": 2, "content": "end"});
    let reply = post_edit(&host, Some(&token), &edit);
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(
        result["result"], "timeout",
        "no change arrived for {text:?}"
    );
    client.shutdown();
}

#[test]
fn other_sites_cannot_edit() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, _) = open_view(&mut client, &uri);
    let edit = json!({"source": FRUIT, "line": 3, "version": 1, "content": "x"});
    assert_eq!(post_edit(&host, None, &edit).status, 403);
    assert_eq!(post_edit(&host, Some("not-the-token"), &edit).status, 403);
    let other = exchange(
        &host,
        "GET / HTTP/1.1\r\nHost: evil.example:80\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(other.status, 403);
    assert!(
        !client
            .server_requests
            .iter()
            .any(|request| request["method"] == "workspace/applyEdit")
    );
    client.shutdown();
}

#[test]
fn a_link_to_a_new_page_draws_before_the_save() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    // Logseq makes the page `Plum` as soon as a block names it (issue #2443).
    client.replace(&uri, 2, TEXT, "third", "third [[Plum]]");
    let update = next(&updates);
    assert!(update.get("wait").is_none_or(Value::is_null), "{update}");
    let drawn = update.to_string();
    assert!(drawn.contains("Plum</a>"), "{drawn}");
    assert!(!drawn.contains("unresolved"), "{drawn}");
    client.shutdown();
}

#[test]
fn a_new_links_page_opens_before_the_save() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    // Logseq opens the page `Plum` as soon as a block names it (issue #2452).
    let text = client.replace(&uri, 2, TEXT, "third", "third [[Plum]]");
    let drawn = next(&updates).to_string();
    let link = &drawn[..drawn.find(">Plum</a>").unwrap()];
    let href = link.rsplit_once("href=\\\"").unwrap().1;
    let plum = format!(
        "/{}",
        href[..href.find('\\').unwrap()].trim_start_matches("../")
    );
    let page = get(&host, &plum);
    assert_eq!(page.status, 200, "{plum}: {}", page.body);
    assert!(page.body.contains("<h1>Plum</h1>"), "{}", page.body);
    assert!(page.body.contains("1 Linked Reference<"), "{}", page.body);
    assert!(page.body.contains("data-lsg-live"), "{}", page.body);

    // A click opens the file Logseq would create, unwritten.
    assert_eq!(visit(&host, Some(&token), &plum).status, 204);
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client), [garden.uri("pages/Plum.md")]);
    assert!(!garden.path("pages/Plum.md").exists());

    // The page's references follow the buffer's text.
    let serial = self::settings(&page.body)["serial"].as_u64().unwrap();
    let plum_updates = self::updates(&host, plum.trim_start_matches('/'), serial);
    let text = client.replace(&uri, 3, &text, "second", "second [[Plum]]");
    let update = next(&plum_updates).to_string();
    assert!(update.contains("2 Linked References"), "{update}");

    // Once no buffer links to the page, the browser keeps it and says why.
    let text = client.replace(&uri, 4, &text, "[[Plum]]", "plum");
    let text = client.replace(&uri, 5, &text, "[[Plum]]", "plum");
    assert!(!text.contains("[[Plum]]"));
    let update = loop {
        let update = next(&plum_updates);
        if update.get("wait").is_some_and(Value::is_string) {
            break update;
        }
    };
    assert!(
        update["wait"].as_str().unwrap().contains("until you save"),
        "{update}"
    );

    // A route no buffer names stays missing.
    assert_eq!(get(&host, "/Quince/").status, 404);
    client.shutdown();
}

#[test]
fn a_change_that_needs_a_new_preparation_waits_for_the_save() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    // A new page under the page's own title joins the page's hierarchy, which the prepared
    // site drew from the saved file.
    let text = client.replace(&uri, 2, TEXT, "third", "third [[Fruit/Plum]]");
    let update = next(&updates);
    assert!(
        update["wait"].as_str().unwrap().contains("after you save"),
        "{update}"
    );
    assert!(update.get("splice").is_none() && update.get("main").is_none());

    // Another keystroke that still waits keeps the drawing of the buffer, rather than
    // drawing the saved file in its place.
    let text = client.replace(&uri, 3, &text, "[[Fruit/Plum]]", "[[Fruit/Plum]]!");
    if let Ok(update) = updates.recv_timeout(Duration::from_millis(500)) {
        panic!("a second change that waits sent {update}");
    }

    // The person saves; the view prepares the garden again and draws the change.
    garden.write(FRUIT, &text);
    client.files_changed(&[(&uri, 2)]);
    let update = loop {
        let update = next(&updates);
        if update.get("wait").is_some_and(Value::is_null) {
            break update;
        }
    };
    let drawn = update.to_string();
    assert!(drawn.contains("Plum"), "{drawn}");
    assert_eq!(update["version"], 3);
    client.shutdown();
}

#[test]
fn an_emptied_buffer_draws_one_empty_block_to_write_in() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    // As Neovim's `ggdG` empties the buffer.
    let text = client.replace(&uri, 2, TEXT, TEXT, "");
    let update = next(&updates);
    assert!(update["wait"].is_null(), "no save is asked for: {update}");
    assert_eq!(update["version"], 2);
    assert!(
        update.to_string().contains("lsg-empty-page"),
        "one empty block with the hint: {update}"
    );
    let page = get(&host, &format!("/{route}")).body;
    assert!(
        page.contains("<li data-lsg-line=\"1\" class=\"lsg-empty-page\">"),
        "the block is on line 1: {page}"
    );

    let block = exchange(
        &host,
        &format!(
            "GET /_lsg/live/block?source={FRUIT}&line=1&version=2 HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(block.status, 200, "{}", block.body);
    let block: Value = serde_json::from_str(&block.body).unwrap();
    assert_eq!(block["text"], "");

    let edit = json!({"source": FRUIT, "line": 1, "version": 2, "content": "pear"});
    let sent = {
        let host = host.clone();
        std::thread::spawn(move || post_edit(&host, Some(&token), &edit))
    };
    let request = client.wait_for_server_request("workspace/applyEdit");
    let change = &request["edit"]["documentChanges"][0]["edits"][0];
    let start = client::offset_of(&text, &change["range"]["start"], client.utf8);
    let end = client::offset_of(&text, &change["range"]["end"], client.utf8);
    let new_text = change["newText"].as_str().unwrap();
    let mut edited = text.clone();
    edited.replace_range(start..end, new_text);
    assert_eq!(edited, "- pear", "the first block is written");
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": 3},
            "contentChanges": [{"range": change["range"], "text": new_text}],
        }),
    );
    let result: Value = serde_json::from_str(&sent.join().unwrap().body).unwrap();
    assert_eq!(result["result"], "landed", "{result}");
    assert_eq!(garden.read(FRUIT), TEXT, "the file stays unsaved");
    client.shutdown();
}

#[test]
fn a_saved_custom_css_restyles_the_page() {
    let garden = garden();
    garden.write("logseq/custom.css", ".done { text-decoration: none }\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, page, settings) = open_view(&mut client, &uri);
    let link = page
        .split("href=\"")
        .find(|part| part.starts_with("custom.css?v="))
        .and_then(|part| part.split('"').next())
        .expect("the page links the garden's custom.css")
        .to_owned();
    assert_eq!(
        get(&host, &format!("/{link}")).body,
        ".done { text-decoration: none }\n"
    );
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    garden.write("logseq/custom.css", ".done { opacity: 1 }\n");
    client.files_changed(&[(&garden.uri("logseq/custom.css"), 2)]);
    let update = loop {
        let update = next(&updates);
        if update.get("styles").is_some() {
            break update;
        }
    };
    let styles = update["styles"].as_str().unwrap();
    assert!(
        styles.starts_with("custom.css?v=") && styles != link,
        "{update}"
    );
    assert!(
        update.get("main").is_none(),
        "the page keeps its place: {update}"
    );
    assert_eq!(
        get(&host, &format!("/{styles}")).body,
        ".done { opacity: 1 }\n"
    );
    client.shutdown();
}

#[test]
fn a_browser_that_subscribes_after_a_change_hears_of_it() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let serial = settings["serial"].as_u64().unwrap();

    // The change reaches the view before the browser subscribes: the server sends the
    // view each change before it answers a later request.
    let text = client.replace(&uri, 2, TEXT, "third", "third [[Fruit/Plum]]");
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri]}),
    );
    let waiting = updates(&host, &route, serial);
    let update = next(&waiting);
    assert!(
        update["wait"].as_str().unwrap().contains("after you save"),
        "{update}"
    );

    // A change that draws reaches a browser that subscribes late as its page whole.
    client.replace(&uri, 3, &text, "third [[Fruit/Plum]]", "third!");
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri]}),
    );
    drop(waiting);
    let late = updates(&host, &route, serial);
    let update = next(&late);
    assert!(
        update["main"].as_str().unwrap().contains("third!"),
        "{update}"
    );
    client.shutdown();
}

/// The address of the garden's `custom.css` that `page` links.
fn stylesheet(page: &str) -> String {
    page.split("href=\"")
        .find(|part| part.starts_with("custom.css?v="))
        .and_then(|part| part.split('"').next())
        .expect("the page links the garden's custom.css")
        .to_owned()
}

#[test]
fn a_browser_that_subscribes_while_the_page_waits_hears_the_new_stylesheet() {
    let garden = garden();
    garden.write("logseq/custom.css", ".done { text-decoration: none }\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, page, settings) = open_view(&mut client, &uri);
    let link = stylesheet(&page);
    let route = settings["route"].as_str().unwrap().to_owned();
    let serial = settings["serial"].as_u64().unwrap();
    let first = updates(&host, &route, serial);

    // The newest text waits for a save, so the saved stylesheet keeps the page's serial.
    client.replace(&uri, 2, TEXT, "third", "third [[Fruit/Plum]]");
    assert!(next(&first)["wait"].is_string());
    garden.write("logseq/custom.css", ".done { opacity: 1 }\n");
    client.files_changed(&[(&garden.uri("logseq/custom.css"), 2)]);
    let styles = loop {
        let update = next(&first);
        if let Some(styles) = update["styles"].as_str() {
            break styles.to_owned();
        }
    };
    assert_ne!(styles, link);

    // A browser that subscribes with the page's serial hears the new stylesheet too.
    let later = updates(&host, &route, serial);
    let update = next(&later);
    assert!(update["wait"].is_string(), "{update}");
    assert_eq!(update["styles"], styles, "{update}");
    client.shutdown();
}

#[test]
fn a_browser_that_subscribes_after_a_save_hears_of_it() {
    let garden = garden();
    garden.write("logseq/custom.css", ".done { text-decoration: none }\n");
    garden.write("pages/Pear.md", "- ripe\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, page, settings) = open_view(&mut client, &uri);
    let link = stylesheet(&page);
    let route = settings["route"].as_str().unwrap().to_owned();
    let serial = settings["serial"].as_u64().unwrap();

    // The stylesheet is saved before the browser subscribes. Another page links the new
    // stylesheet once the view has prepared the garden again.
    garden.write("logseq/custom.css", ".done { opacity: 1 }\n");
    client.files_changed(&[(&garden.uri("logseq/custom.css"), 2)]);
    let pear = route_of(&host, &garden, "pages/Pear.md");
    let styles = loop {
        let styles = stylesheet(&get(&host, &pear).body);
        if styles != link {
            break styles;
        }
        std::thread::sleep(Duration::from_millis(20));
    };

    let updates = updates(&host, &route, serial);
    let update = loop {
        let update = next(&updates);
        if update.get("styles").is_some() {
            break update;
        }
    };
    assert_eq!(update["styles"], styles, "{update}");
    client.shutdown();
}

#[test]
fn a_browser_that_subscribes_while_the_garden_cannot_be_prepared_hears_why() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let serial = settings["serial"].as_u64().unwrap();
    let first = updates(&host, &route, serial);
    let waits = |updates: &mpsc::Receiver<Value>| loop {
        let update = next(updates);
        if let Some(reason) = update["wait"].as_str() {
            return reason.to_owned();
        }
    };

    // The newest text waits for a save, and Neovim's cursor is on the page.
    client.replace(&uri, 2, TEXT, "third", "third [[Fruit/Plum]]");
    let unsaved = waits(&first);
    assert!(unsaved.contains("after you save"), "{unsaved}");
    cursor(&mut client, &uri, 3);
    assert_eq!(cursor_line(&first), 3);

    let config = garden.uri("logseq/config.edn");
    garden.write(
        "logseq/config.edn",
        "{:lsg/live-plugins [\"../plugins/x/lsg-plugin.json\"]}\n",
    );
    client.files_changed(&[(&config, 2)]);
    let reason = waits(&first);
    assert!(reason.contains(":lsg/live-plugins"), "{reason}");

    // A browser that reconnects while the view waits for a fix hears why.
    let later = updates(&host, &route, serial);
    assert_eq!(waits(&later), reason);

    // Once the fix is saved, each browser hears again why the newest text waits, and the
    // browser that reconnected hears the cursor line.
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    client.files_changed(&[(&config, 3)]);
    assert_eq!(waits(&first), unsaved);
    assert_eq!(waits(&later), unsaved);
    assert_eq!(cursor_line(&later), 3);
    client.shutdown();
}

/// Two editors on one shared server, each with `pages/Fruit.md` open with the saved text.
#[cfg(unix)]
fn two_editors(garden: &Garden, runtime: &Runtime) -> (Client, Client, String) {
    let mut first = Client::start_shared(garden, Options::default(), runtime);
    let mut second = Client::start_shared(garden, Options::default(), runtime);
    let uri = garden.uri(FRUIT);
    first.open(&uri, TEXT);
    first.request("lsg/status", Value::Null);
    second.open(&uri, TEXT);
    second.request("lsg/status", Value::Null);
    (first, second, uri)
}

#[cfg(unix)]
fn applied_edits(client: &Client) -> usize {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .count()
}

#[cfg(unix)]
#[test]
fn each_change_from_either_editor_makes_the_next_page_version() {
    let garden = garden();
    let runtime = Runtime::new();
    let (mut first, mut second, uri) = two_editors(&garden, &runtime);
    let (host, _, settings) = open_view(&mut first, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());
    let shown = settings["version"].as_u64().unwrap();
    first.replace(&uri, 2, TEXT, "second", "second!");
    let one = next(&updates);
    second.replace(&uri, 2, TEXT, "third", "third?");
    let two = next(&updates);
    assert!(one["version"].as_u64().unwrap() > shown, "{one}");
    assert!(
        two["version"].as_u64().unwrap() > one["version"].as_u64().unwrap(),
        "{two}"
    );
    assert!(two.to_string().contains("third?"), "{two}");
}

#[cfg(unix)]
#[test]
fn a_browser_edit_goes_to_the_editor_that_changed_the_page_last() {
    let garden = garden();
    let runtime = Runtime::new();
    let (mut first, mut second, uri) = two_editors(&garden, &runtime);
    let changed = second.replace(&uri, 2, TEXT, "- third", "- third, again");
    second.request("lsg/status", Value::Null);
    let (host, page, settings) = open_view(&mut first, &uri);
    assert!(
        page.contains("third, again"),
        "the page shows the latest change"
    );
    let token = settings["token"].as_str().unwrap().to_owned();
    let version = settings["version"].clone();
    let edit = json!({"source": FRUIT, "line": 3, "version": version, "content": "second, edited"});
    let sent = std::thread::spawn(move || post_edit(&host, Some(&token), &edit));
    let request = second.wait_for_server_request("workspace/applyEdit");
    let change = &request["edit"]["documentChanges"][0];
    assert_eq!(
        change["textDocument"]["version"], 2,
        "the second editor's own version"
    );
    let range = &change["edits"][0]["range"];
    let new_text = change["edits"][0]["newText"].as_str().unwrap().to_owned();
    second.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": 3},
            "contentChanges": [{"range": range, "text": new_text}],
        }),
    );
    let reply: Value = serde_json::from_str(&sent.join().unwrap().body).unwrap();
    assert_eq!(reply["result"], "landed", "{reply}");
    first.request("lsg/status", Value::Null);
    assert_eq!(
        applied_edits(&first),
        0,
        "only the editor behind the version is asked"
    );
    assert!(changed.contains("third, again"));
}

#[cfg(unix)]
#[test]
fn an_edit_whose_editor_closed_the_page_is_stale() {
    let garden = garden();
    let runtime = Runtime::new();
    let (mut first, mut second, uri) = two_editors(&garden, &runtime);
    let kept = first.replace(&uri, 2, TEXT, "- first", "- first, kept");
    first.request("lsg/status", Value::Null);
    second.replace(&uri, 2, TEXT, "- third", "- third, closed");
    second.request("lsg/status", Value::Null);
    let (host, page, settings) = open_view(&mut first, &uri);
    assert!(page.contains("third, closed"), "{page}");
    let token = settings["token"].as_str().unwrap().to_owned();
    let version = settings["version"].clone();
    second.close(&uri);
    second.request("lsg/status", Value::Null);
    // The page now shows the text of the editor that still has it open.
    let route = settings["route"].as_str().unwrap();
    let redrawn = get(&host, route);
    assert!(redrawn.body.contains("first, kept"), "{}", redrawn.body);
    assert!(!redrawn.body.contains("third, closed"));
    let edit = json!({"source": FRUIT, "line": 3, "version": version, "content": "second, edited"});
    let reply: Value = serde_json::from_str(&post_edit(&host, Some(&token), &edit).body).unwrap();
    assert_eq!(reply["result"], "stale", "{reply}");
    first.request("lsg/status", Value::Null);
    second.request("lsg/status", Value::Null);
    assert_eq!(applied_edits(&first) + applied_edits(&second), 0);
    assert!(kept.contains("first, kept"));
}

#[test]
fn a_page_with_a_site_plugin_loads_the_host_and_its_live_module() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :lsg/plugins [:page-maturity]}\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, page, settings) = open_view(&mut client, &uri);

    // The page metadata names the live module and keeps one revision.
    let start = page
        .find("<script type=\"application/json\" data-lsg-page>")
        .expect("the page carries plugin metadata");
    let rest = &page[start..];
    let json = &rest[rest.find('>').unwrap() + 1..rest.find("</script>").unwrap()];
    let metadata: Value = serde_json::from_str(json).unwrap();
    assert_eq!(metadata["live"], "/_lsg/live/host.mjs");
    assert_eq!(metadata["revision"], "live");
    assert_eq!(metadata["url"], settings["route"]);

    // The host, the plugin's module and the live module are served.
    let host_route = page
        .split("import('./")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("the page imports the host");
    let served = get(&host, &format!("/{host_route}"));
    assert_eq!(served.status, 200, "{host_route}");
    assert!(
        served.body.contains("page.live"),
        "the host imports the live module"
    );
    let plugin = get(&host, "/plugins/page-maturity/page-maturity.mjs");
    assert_eq!(plugin.status, 200);
    let live = get(&host, "/_lsg/live/host.mjs");
    assert_eq!(live.status, 200);
    assert!(live.body.contains("logseqGardenerLiveHost"));

    // The view's script runs right after </main>, so it can copy <main> as the server drew it.
    assert!(page.contains("</main><script data-lsg-live-script>"));
    client.shutdown();
}

#[test]
fn a_page_without_site_plugins_carries_no_host() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (_, page, _) = open_view(&mut client, &uri);
    assert!(!page.contains("<script type=\"application/json\" data-lsg-page>"));
    assert!(!page.contains("<script type=\"module\" data-lsg-host>"));
    client.shutdown();
}

/// Copy the Clear-button plugin from `tests/fixtures/plugins/scratch-clear` into the garden's
/// `plugins/scratch-clear` folder.
fn add_scratch_clear(garden: &Garden) {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plugins/scratch-clear");
    for name in ["lsg-plugin.json", "scratch-clear.mjs"] {
        let text = std::fs::read_to_string(fixture.join(name)).unwrap();
        garden.write(&format!("plugins/scratch-clear/{name}"), &text);
    }
}

const LIVE_PLUGINS: &str = "{:file/name-format :triple-lowbar \
     :lsg/live-plugins [\"plugins/scratch-clear/lsg-plugin.json\"]}\n";

#[test]
fn the_garden_s_own_plugin_loads_in_the_live_view() {
    let garden = garden();
    add_scratch_clear(&garden);
    garden.write("logseq/config.edn", LIVE_PLUGINS);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, page, _) = open_view(&mut client, &uri);

    // The host lists the plugin, and the view serves its module.
    let host_route = page
        .split("import('./")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("the page imports the host");
    let served = get(&host, &format!("/{host_route}"));
    assert_eq!(served.status, 200, "{host_route}");
    assert!(served.body.contains("scratch-clear"), "{}", served.body);
    let module = get(&host, "/plugins/scratch-clear/scratch-clear.mjs");
    assert_eq!(module.status, 200);
    assert!(module.body.contains("host.edit"));
    client.shutdown();
}

#[test]
fn a_live_plugin_the_view_cannot_trust_waits_for_a_fix() {
    let garden = garden();
    add_scratch_clear(&garden);
    garden.write("logseq/config.edn", LIVE_PLUGINS);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());
    let config = garden.uri("logseq/config.edn");
    let waits_for = |updates: &mpsc::Receiver<Value>, needle: &str| loop {
        let update = next(updates);
        if let Some(reason) = update["wait"].as_str()
            && reason.contains(needle)
        {
            return reason.to_owned();
        }
    };

    // A path outside the garden.
    garden.write(
        "logseq/config.edn",
        "{:lsg/live-plugins [\"../plugins/x/lsg-plugin.json\"]}\n",
    );
    client.files_changed(&[(&config, 2)]);
    let reason = waits_for(&updates, ":lsg/live-plugins");
    assert!(
        reason.contains("\"../plugins/x/lsg-plugin.json\" must stay inside the garden's folder"),
        "{reason}"
    );

    // A manifest with a build step.
    garden.write(
        "plugins/scratch-clear/lsg-plugin.json",
        r#"{"id": "scratch-clear", "apiVersion": 1, "version": "1.0.0",
            "module": "scratch-clear.mjs", "activation": "after-load",
            "build": {"command": ["node", "build.mjs"]}}"#,
    );
    garden.write("logseq/config.edn", LIVE_PLUGINS);
    client.files_changed(&[(&config, 2)]);
    let reason = waits_for(&updates, "build step");
    assert!(
        reason.contains("plugins/scratch-clear/lsg-plugin.json"),
        "{reason}"
    );

    // The fix shows after a save.
    add_scratch_clear(&garden);
    garden.write("logseq/config.edn", LIVE_PLUGINS);
    client.files_changed(&[(&config, 2)]);
    loop {
        let update = next(&updates);
        if update.get("wait").is_some_and(Value::is_null) {
            break;
        }
    }
    assert_eq!(
        get(&host, "/plugins/scratch-clear/scratch-clear.mjs").status,
        200
    );
    client.shutdown();
}

fn follow(client: &mut Client, uri: &str) {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveFollow", "arguments": [uri]}),
    );
    assert_eq!(answer, Value::Null);
}

/// The route of the next update that names a page to follow.
#[track_caller]
fn followed(updates: &mpsc::Receiver<Value>) -> String {
    loop {
        let update = next(updates);
        if let Some(route) = update["follow"].as_str() {
            return route.to_owned();
        }
    }
}

// The server answers commands in order, and the view sends only the last follow of a batch of
// events, so a follow that should send nothing is checked by the next follow arriving first.

#[test]
fn the_browser_follows_the_page_neovim_enters() {
    let garden = garden();
    garden.write("pages/Pear.md", "- ripe\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    // A file outside the garden leaves the browser where it is, and so does the page the
    // browser already shows.
    let outside = std::env::temp_dir().join("lsg-outside-the-garden.md");
    follow(
        &mut client,
        &format!("file://{}", outside.to_string_lossy()),
    );
    follow(&mut client, &uri);
    follow(&mut client, &garden.uri("pages/Pear.md"));
    let pear = followed(&updates);
    assert!(pear.contains("Pear") || pear.contains("pear"), "{pear}");
    let page = get(&host, &pear);
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(page.body.contains("ripe"), "{}", page.body);
    client.shutdown();
}

#[cfg(unix)]
#[test]
fn the_browser_follows_the_neovim_that_opened_it_last() {
    let garden = garden();
    garden.write("pages/Pear.md", "- ripe\n");
    garden.write("pages/Plum.md", "- sour\n");
    let runtime = Runtime::new();
    let (mut first, mut second, uri) = two_editors(&garden, &runtime);
    let (host, _, settings) = open_view(&mut first, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    // Only the Neovim that opened the view moves the browser.
    follow(&mut second, &garden.uri("pages/Pear.md"));
    follow(&mut first, &garden.uri("pages/Plum.md"));
    let plum = followed(&updates);
    assert!(plum.to_lowercase().contains("plum"), "{plum}");

    // The last \V leads.
    second.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri]}),
    );
    follow(&mut first, &garden.uri("pages/Plum.md"));
    follow(&mut second, &garden.uri("pages/Pear.md"));
    let pear = followed(&updates);
    assert!(pear.to_lowercase().contains("pear"), "{pear}");
}

fn cursor(client: &mut Client, uri: &str, line: u64) {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveCursor", "arguments": [uri, line]}),
    );
    assert_eq!(answer, Value::Null);
}

/// The line of the next update that names the cursor's block.
#[track_caller]
fn cursor_line(updates: &mpsc::Receiver<Value>) -> u64 {
    loop {
        let update = next(updates);
        if let Some(line) = update["cursor"].as_u64() {
            return line;
        }
    }
}

#[test]
fn the_browser_hears_the_line_of_the_cursors_block() {
    let garden = garden();
    garden.write("pages/Pear.md", "- ripe\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let serial = settings["serial"].as_u64().unwrap();
    let updates = updates(&host, &route, serial);

    // A cursor on another page, or outside the garden, says nothing to this browser.
    cursor(&mut client, &garden.uri("pages/Pear.md"), 1);
    let outside = std::env::temp_dir().join("lsg-outside-the-garden.md");
    cursor(
        &mut client,
        &format!("file://{}", outside.to_string_lossy()),
        1,
    );
    cursor(&mut client, &uri, 3);
    assert_eq!(cursor_line(&updates), 3);

    // A browser that opens the page later hears the line too.
    let later = self::updates(&host, &route, serial);
    assert_eq!(cursor_line(&later), 3);

    // Turning following off tells each browser that shows a page to drop its mark, on any page:
    // one on Pear's page shows the mark of the line Neovim sent for Pear.
    let pear = route_of(&host, &garden, "pages/Pear.md");
    let other = self::updates(&host, pear.trim_start_matches('/'), 0);
    assert_eq!(cursor_line(&other), 1);
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveCursor", "arguments": []}),
    );
    assert_eq!(answer, Value::Null);
    for browser in [&updates, &later, &other] {
        loop {
            let update = next(browser);
            if update.get("cursor").is_some() {
                assert_eq!(update["cursor"], Value::Null, "{update}");
                break;
            }
        }
    }

    // Once following is off, a browser that opens the page hears no line. Its first update
    // with a cursor is the one sent after following comes back.
    let after = self::updates(&host, &route, serial);
    cursor(&mut client, &uri, 5);
    assert_eq!(cursor_line(&after), 5);
    client.shutdown();
}

#[cfg(unix)]
#[test]
fn the_browser_hears_the_cursor_of_the_neovim_that_opened_it_last() {
    let garden = garden();
    let runtime = Runtime::new();
    let (mut first, mut second, uri) = two_editors(&garden, &runtime);
    let (host, _, settings) = open_view(&mut first, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    cursor(&mut second, &uri, 2);
    cursor(&mut first, &uri, 5);
    assert_eq!(cursor_line(&updates), 5);

    // When the second Neovim opens the view, the first one's mark goes.
    open_view(&mut second, &uri);
    loop {
        let update = next(&updates);
        if update.get("cursor").is_some() {
            assert_eq!(update["cursor"], Value::Null, "{update}");
            break;
        }
    }
}

/// Post a fold from the browser, let the client apply the edit it receives to `text` as
/// Neovim would at `version`, and return the edited text and the fold's result.
fn fold_and_apply(
    client: &mut Client,
    host: &str,
    token: &str,
    uri: &str,
    text: &str,
    version: i32,
    fold: Value,
) -> (String, Value) {
    let sent = {
        let (host, token) = (host.to_owned(), token.to_owned());
        std::thread::spawn(move || post(&host, "fold", Some(&token), &fold))
    };
    let request = client.wait_for_server_request("workspace/applyEdit");
    // The next fold waits for its own request.
    client
        .server_requests
        .retain(|request| request["method"] != "workspace/applyEdit");
    let edit = &request["edit"]["documentChanges"][0]["edits"][0];
    let new_text = edit["newText"].as_str().unwrap();
    let start = client::offset_of(text, &edit["range"]["start"], client.utf8);
    let end = client::offset_of(text, &edit["range"]["end"], client.utf8);
    let mut edited = text.to_owned();
    edited.replace_range(start..end, new_text);
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": version},
            "contentChanges": [{"range": edit["range"], "text": new_text}],
        }),
    );
    let result = serde_json::from_str(&sent.join().unwrap().body).unwrap();
    (edited, result)
}

#[test]
fn a_fold_from_the_browser_writes_collapsed_in_the_buffer() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    let fold = json!({"source": FRUIT, "line": 1, "version": 1, "collapsed": true});
    let (folded, result) = fold_and_apply(&mut client, &host, &token, &uri, TEXT, 2, fold);
    assert_eq!(
        folded,
        "- first\n  collapsed:: true\n\t- child\n- second\n  continued\n- third\n"
    );
    assert_eq!(result, json!({"result": "landed", "line": 1, "version": 2}));
    assert_eq!(garden.read(FRUIT), TEXT, "the file stays unsaved");

    // A fold the block already has lands without an edit.
    let asked = |client: &Client| {
        client
            .server_requests
            .iter()
            .filter(|request| request["method"] == "workspace/applyEdit")
            .count()
    };
    let before = asked(&client);
    let again = json!({"source": FRUIT, "line": 1, "version": 2, "collapsed": true});
    let reply: Value =
        serde_json::from_str(&post(&host, "fold", Some(&token), &again).body).unwrap();
    assert_eq!(reply, json!({"result": "landed", "line": 1, "version": 2}));

    // A fold from an older drawing is stale, and Neovim is not asked.
    let old = json!({"source": FRUIT, "line": 1, "version": 1, "collapsed": false});
    let reply: Value = serde_json::from_str(&post(&host, "fold", Some(&token), &old).body).unwrap();
    assert_eq!(reply["result"], "stale");
    client.request("workspace/symbol", json!({"query": ""}));
    assert_eq!(asked(&client), before);

    let unfold = json!({"source": FRUIT, "line": 1, "version": 2, "collapsed": false});
    let (unfolded, result) = fold_and_apply(&mut client, &host, &token, &uri, &folded, 3, unfold);
    assert_eq!(unfolded, TEXT);
    assert_eq!(result, json!({"result": "landed", "line": 1, "version": 3}));

    let forbidden = post(&host, "fold", None, &old);
    assert_eq!(forbidden.status, 403);
    client.shutdown();
}

#[test]
fn a_fold_key_writes_every_fold_and_the_typed_text_in_one_edit() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = "- a\n\t- b\n\t\t- c\n- d\n\t- e\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // `t o` folds every block with children in one request, so one edit.
    let fold =
        json!({"source": FRUIT, "line": 1, "lines": [2, 4], "version": 1, "collapsed": true});
    let (folded, result) = fold_and_apply(&mut client, &host, &token, &uri, text, 2, fold);
    assert_eq!(
        folded,
        "- a\n  collapsed:: true\n\t- b\n\t  collapsed:: true\n\t\t- c\n- d\n  collapsed:: true\n\t- e\n"
    );
    assert_eq!(result["result"], "landed");

    // A line that starts no block makes the whole fold stale.
    let wrong = json!({"source": FRUIT, "line": 1, "lines": [2], "version": 2, "collapsed": false});
    let reply: Value =
        serde_json::from_str(&post(&host, "fold", Some(&token), &wrong).body).unwrap();
    assert_eq!(
        reply["result"], "stale",
        "line 2 is a's collapsed:: line now"
    );

    let unfold =
        json!({"source": FRUIT, "line": 1, "lines": [3, 6], "version": 2, "collapsed": false});
    let (unfolded, _) = fold_and_apply(&mut client, &host, &token, &uri, &folded, 3, unfold);
    assert_eq!(unfolded, text);

    // Mod+Up in the block editor sends the typed text with the fold, and the editor opens on
    // the block's line.
    let (result, collapsed) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        4,
        &unfolded,
        json!({"source": FRUIT, "line": 1, "version": 3, "content": "a one", "action": "collapse"}),
    );
    assert_eq!(
        collapsed,
        "- a one\n  collapsed:: true\n\t- b\n\t\t- c\n- d\n\t- e\n"
    );
    assert_eq!(result["result"], "landed");
    assert_eq!(result["line"], 1);

    // Mod+Down removes the fold, with the editor's text that holds the collapsed:: line.
    let (_, expanded) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        5,
        &collapsed,
        json!({"source": FRUIT, "line": 1, "version": 4, "content": "a one\ncollapsed:: true", "action": "expand"}),
    );
    assert_eq!(expanded, "- a one\n\t- b\n\t\t- c\n- d\n\t- e\n");
    client.shutdown();
}

#[test]
fn a_plugin_move_follows_both_names_to_the_latest_version() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = "- a\n- b\n\t- b1\n- c\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let shown = settings["version"].as_u64().unwrap();

    // The person types a block above both after the plugin read their names.
    let typed = client.replace(&uri, 2, text, "- a\n", "- top\n- a\n");
    client.request("lsg/status", Value::Null);

    // moveBlock(b, a, { before: true }): b, named in the new version, goes right before a,
    // named in the shown one, with its child, as one edit.
    let (result, moved) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &typed,
        json!({"source": FRUIT, "line": 3, "version": shown + 1, "follow": true, "content": "",
            "action": "drop", "target": 1, "target_version": shown, "to": "top"}),
    );
    assert_eq!(moved, "- top\n- b\n\t- b1\n- a\n- c\n");
    assert_eq!(result["result"], "landed", "{result}");
    assert_eq!(result["line"], 2, "the moved block's new line");

    // A target whose own lines changed since its name is stale, and nothing moves.
    let edited = client.replace(&uri, 4, &moved, "- a\n", "- a!\n");
    client.request("lsg/status", Value::Null);
    let stale = json!({"source": FRUIT, "line": 5, "version": shown + 3, "follow": true,
        "content": "", "action": "drop", "target": 4, "target_version": shown + 2, "to": "sibling"});
    client
        .server_requests
        .retain(|request| request["method"] != "workspace/applyEdit");
    let reply: Value = serde_json::from_str(&post_edit(&host, Some(&token), &stale).body).unwrap();
    assert_eq!(reply["result"], "stale", "{reply}");
    client.request("lsg/status", Value::Null);
    assert_eq!(applied_edits(&client), 0, "Neovim is not asked");
    assert!(edited.contains("- a!"));
    client.shutdown();
}

/// Post `edit` from the browser, apply the `workspace/applyEdit` it makes to `text` as Neovim
/// would, send the change as buffer version `version`, and return the edit's result and the
/// new text.
fn outline_edit(
    client: &mut Client,
    host: &str,
    token: &str,
    uri: &str,
    version: i64,
    text: &str,
    edit: Value,
) -> (Value, String) {
    // Forget the earlier edits, so the wait below finds this one.
    client
        .server_requests
        .retain(|request| request["method"] != "workspace/applyEdit");
    let sent = {
        let (host, token) = (host.to_owned(), token.to_owned());
        std::thread::spawn(move || post_edit(&host, Some(&token), &edit))
    };
    let request = client.wait_for_server_request("workspace/applyEdit");
    let edits = request["edit"]["documentChanges"][0]["edits"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(edits.len(), 1, "one edit, so one undo step in Neovim");
    let range = &edits[0]["range"];
    let new_text = edits[0]["newText"].as_str().unwrap();
    let start = client::offset_of(text, &range["start"], client.utf8);
    let end = client::offset_of(text, &range["end"], client.utf8);
    let mut edited = text.to_owned();
    edited.replace_range(start..end, new_text);
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": version},
            "contentChanges": [{"range": range, "text": new_text}],
        }),
    );
    let reply = sent.join().unwrap();
    (serde_json::from_str(&reply.body).unwrap(), edited)
}

#[test]
fn enter_and_tab_in_the_browser_write_an_outline_in_the_buffer() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // An edit that leaves the block's first line names that line, not the first line it
    // changed, so a plugin's next edit of the block finds it.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        TEXT,
        json!({"source": FRUIT, "line": 3, "version": 1, "content": "second\ncontinued!"}),
    );
    assert_eq!(
        text,
        "- first\n\t- child\n- second\n  continued!\n- third\n"
    );
    assert_eq!(result, json!({"result": "landed", "line": 3, "version": 2}));
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &text,
        json!({"source": FRUIT, "line": 3, "version": 2, "content": "second\ncontinued"}),
    );
    assert_eq!(text, TEXT);
    assert_eq!(result["line"], 3);

    // Enter in the middle of `second` splits it.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        4,
        TEXT,
        json!({"source": FRUIT, "line": 3, "version": 3, "content": "sec", "action": "split", "rest": "ond\ncontinued"}),
    );
    assert_eq!(
        text,
        "- first\n\t- child\n- sec\n- ond\n  continued\n- third\n"
    );
    assert_eq!(
        result,
        json!({"result": "landed", "line": 4, "version": 4}),
        "the editor opens on the new block"
    );

    // Typing and Tab on the new block land as one edit.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        5,
        &text,
        json!({"source": FRUIT, "line": 4, "version": 4, "content": "ond!\ncontinued", "action": "indent"}),
    );
    assert_eq!(
        text,
        "- first\n\t- child\n- sec\n\t- ond!\n\t  continued\n- third\n"
    );
    assert_eq!(result, json!({"result": "landed", "line": 4, "version": 5}));

    // Shift+Tab moves it back out.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        6,
        &text,
        json!({"source": FRUIT, "line": 4, "version": 5, "content": "ond!\ncontinued", "action": "outdent"}),
    );
    assert_eq!(
        text,
        "- first\n\t- child\n- sec\n- ond!\n  continued\n- third\n"
    );
    assert_eq!(result["result"], "landed");

    // Enter at the end of a block with children adds its first child.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        7,
        &text,
        json!({"source": FRUIT, "line": 1, "version": 6, "content": "first", "action": "split", "rest": ""}),
    );
    assert_eq!(
        text,
        "- first\n\t-\n\t- child\n- sec\n- ond!\n  continued\n- third\n"
    );
    assert_eq!(result, json!({"result": "landed", "line": 2, "version": 7}));

    // Tab on the first block changes nothing, so Neovim is not asked.
    let asked = |client: &Client| {
        client
            .server_requests
            .iter()
            .filter(|request| request["method"] == "workspace/applyEdit")
            .count()
    };
    let before = asked(&client);
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 7, "content": "first", "action": "indent"}),
    );
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(result, json!({"result": "landed", "line": 1, "version": 7}));
    client.request("workspace/symbol", json!({"query": ""}));
    assert_eq!(asked(&client), before);
    assert_eq!(garden.read(FRUIT), TEXT, "the file stays unsaved");

    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 7, "content": "first", "action": "jump"}),
    );
    assert_eq!(reply.status, 400, "an unknown action");
    client.shutdown();
}

#[test]
fn a_paste_in_the_browser_adds_blocks_in_one_edit() {
    let garden = garden();
    let text = "- first\n\t- child\n- third\n";
    garden.write(FRUIT, text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // The pasted outline lands with the text typed before it, and the editor opens on the
    // last pasted block.
    let (result, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 3, "version": 1, "content": "third!", "action": "paste", "rest": "- a\n  - b\n- c"}),
    );
    assert_eq!(edited, "- first\n\t- child\n- third!\n- a\n\t- b\n- c\n");
    assert_eq!(result, json!({"result": "landed", "line": 6, "version": 2}));

    // Paragraphs go in as first children of a block with children.
    let (result, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &edited,
        json!({"source": FRUIT, "line": 1, "version": 2, "content": "first", "action": "paste", "rest": "One.\n\nTwo."}),
    );
    assert_eq!(
        edited,
        "- first\n\t- One.\n\t- Two.\n\t- child\n- third!\n- a\n\t- b\n- c\n"
    );
    assert_eq!(result, json!({"result": "landed", "line": 3, "version": 3}));
    assert_eq!(garden.read(FRUIT), text, "the file stays unsaved");
    client.shutdown();
}

#[test]
fn shift_tab_follows_logical_outdenting() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :editor/logical-outdenting? true}\n",
    );
    let text = "- a\n\t- b\n\t- c\n";
    garden.write(FRUIT, text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let (result, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 2, "version": 1, "content": "b", "action": "outdent"}),
    );
    assert_eq!(edited, "- a\n\t- c\n- b\n");
    assert_eq!(result, json!({"result": "landed", "line": 3, "version": 2}));
    client.shutdown();
}

#[test]
fn mod_shift_up_and_down_in_the_browser_move_a_block() {
    let garden = garden();
    let text = "- a\n- b\n\t- b1\n- c\n";
    garden.write(FRUIT, text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // Typing and the move land as one edit, and the editor follows the block.
    let (result, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 2, "version": 1, "content": "b!", "action": "move-up"}),
    );
    assert_eq!(edited, "- b!\n\t- b1\n- a\n- c\n");
    assert_eq!(result, json!({"result": "landed", "line": 1, "version": 2}));

    let (result, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &edited,
        json!({"source": FRUIT, "line": 1, "version": 2, "content": "b!", "action": "move-down"}),
    );
    assert_eq!(edited, "- a\n- b!\n\t- b1\n- c\n");
    assert_eq!(result, json!({"result": "landed", "line": 2, "version": 3}));

    // The first block has nowhere to go up, so Neovim is not asked.
    let asked = |client: &Client| {
        client
            .server_requests
            .iter()
            .filter(|request| request["method"] == "workspace/applyEdit")
            .count()
    };
    let before = asked(&client);
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 3, "content": "a", "action": "move-up"}),
    );
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(result, json!({"result": "landed", "line": 1, "version": 3}));
    client.request("workspace/symbol", json!({"query": ""}));
    assert_eq!(asked(&client), before);
    assert_eq!(garden.read(FRUIT), text, "the file stays unsaved");
    client.shutdown();
}

/// A view of `text` in `pages/Fruit.md`, in a garden whose `config.edn` holds `config`:
/// the client, the view's host and its token.
fn cycle_view(garden: &Garden, config: &str, text: &str) -> (Client, String, String) {
    garden.write("logseq/config.edn", config);
    garden.write(FRUIT, text);
    let mut client = Client::start(garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    (client, host, token)
}

#[test]
fn mod_enter_in_the_browser_cycles_the_task_with_the_typed_text() {
    let garden = garden();
    let text = "- buy milk\n- \n- ## plans\n";
    let (mut client, host, token) =
        cycle_view(&garden, "{:file/name-format :triple-lowbar}\n", text);
    let uri = garden.uri(FRUIT);

    // The typed text and the garden's first marker land as one edit.
    let (result, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 1, "version": 1, "content": "buy oat milk", "action": "cycle"}),
    );
    assert_eq!(edited, "- LATER buy oat milk\n- \n- ## plans\n");
    assert_eq!(result, json!({"result": "landed", "line": 1, "version": 2}));

    // An empty block gets the marker and a space, and a heading keeps its marks.
    let (_, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &edited,
        json!({"source": FRUIT, "line": 2, "version": 2, "content": "", "action": "cycle"}),
    );
    assert_eq!(edited, "- LATER buy oat milk\n- LATER \n- ## plans\n");
    let (_, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        4,
        &edited,
        json!({"source": FRUIT, "line": 3, "version": 3, "content": "## plans", "action": "cycle"}),
    );
    assert_eq!(edited, "- LATER buy oat milk\n- LATER \n- ## LATER plans\n");
    assert_eq!(garden.read(FRUIT), text, "the file stays unsaved");
    client.shutdown();
}

#[test]
fn mod_enter_follows_the_todo_workflow_and_tracks_time() {
    let garden = garden();
    let text = "- buy milk\n";
    let config = "{:file/name-format :triple-lowbar :preferred-workflow :todo}\n";
    let (mut client, host, token) = cycle_view(&garden, config, text);
    let uri = garden.uri(FRUIT);
    let mut edited = text.to_owned();
    let mut shown = Vec::new();
    for version in 1..=4 {
        // The browser sends the block's text as its editor shows it.
        let content = edited
            .strip_prefix("- ")
            .unwrap()
            .trim_end()
            .replace("\n  ", "\n");
        let (result, next) = outline_edit(
            &mut client,
            &host,
            &token,
            &uri,
            version + 1,
            &edited,
            json!({"source": FRUIT, "line": 1, "version": version, "content": content, "action": "cycle"}),
        );
        assert_eq!(result["result"], "landed", "{result}");
        edited = next;
        shown.push(edited.lines().next().unwrap().to_owned());
    }
    assert_eq!(
        shown,
        [
            "- TODO buy milk",
            "- DOING buy milk",
            "- DONE buy milk",
            "- buy milk"
        ]
    );
    assert!(
        edited.contains(":LOGBOOK:") && edited.contains("CLOCK: [") && edited.contains("] =>  "),
        "DOING opens a clock and DONE closes it: {edited}"
    );
    client.shutdown();
}

#[test]
fn mod_enter_marks_a_block_that_starts_with_a_code_fence_as_logseq_does() {
    let garden = garden();
    let text = "- ```\n  x\n  ```\n";
    let (mut client, host, token) =
        cycle_view(&garden, "{:file/name-format :triple-lowbar}\n", text);
    let uri = garden.uri(FRUIT);
    // Logseq writes the marker before whatever the first line holds, and the typed text lands
    // with it.
    let (result, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 1, "version": 1, "content": "```\nx y\n```", "action": "cycle"}),
    );
    assert_eq!(result["result"], "landed", "{result}");
    assert_eq!(edited, "- LATER ```\n  x y\n  ```\n");
    client.shutdown();
}

#[test]
fn mod_enter_on_selected_blocks_cycles_each_in_one_edit() {
    let garden = garden();
    let text = "- buy milk\n- DONE read\n\t- \n\t- LATER call\n- c\n";
    let (mut client, host, token) =
        cycle_view(&garden, "{:file/name-format :triple-lowbar}\n", text);
    let uri = garden.uri(FRUIT);

    // Each selected block moves from its own marker, the empty block stays as it is, and the
    // block that starts gets its clock, all in one edit.
    let (result, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 1, "lines": [2, 3, 4], "version": 1, "content": "", "action": "cycle"}),
    );
    assert_eq!(result, json!({"result": "landed", "version": 2}));
    let (head, tail) = edited.split_once("\t- NOW call\n").unwrap();
    assert_eq!(head, "- LATER buy milk\n- read\n\t- \n");
    assert!(
        tail.starts_with("\t  :LOGBOOK:\n\t  CLOCK: [") && tail.ends_with(":END:\n- c\n"),
        "NOW opens a clock: {edited}"
    );
    assert_eq!(garden.read(FRUIT), text, "the file stays unsaved");

    // A selection of empty blocks changes nothing, so Neovim is not asked.
    let asked = |client: &Client| {
        client
            .server_requests
            .iter()
            .filter(|request| request["method"] == "workspace/applyEdit")
            .count()
    };
    let before = asked(&client);
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 3, "lines": [], "version": 2, "content": "", "action": "cycle"}),
    );
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(result, json!({"result": "landed", "version": 2}));

    // A line that starts no block makes the edit stale.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "lines": [99], "version": 2, "content": "", "action": "cycle"}),
    );
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(result["result"], "stale", "{result}");
    client.request("workspace/symbol", json!({"query": ""}));
    assert_eq!(asked(&client), before);
    client.shutdown();
}

#[test]
fn backspace_and_delete_in_the_browser_join_blocks_in_the_buffer() {
    let garden = garden();
    let text = "- first\n- second\n\t- s1\n- third\n";
    garden.write(FRUIT, text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // Text typed before Backspace lands with the join, and the children move with it.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 2, "version": 1, "content": "2nd", "action": "backspace"}),
    );
    assert_eq!(text, "- first2nd\n\t- s1\n- third\n");
    assert_eq!(
        result,
        json!({"result": "landed", "line": 1, "version": 2, "caret": 5}),
        "the editor opens at the join"
    );

    // Delete at the end of an expanded block joins its first child.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &text,
        json!({"source": FRUIT, "line": 1, "version": 2, "content": "first2nd", "action": "delete"}),
    );
    assert_eq!(text, "- first2nds1\n- third\n");
    assert_eq!(
        result,
        json!({"result": "landed", "line": 1, "version": 3, "caret": 8})
    );

    // Delete on the last block changes nothing, so Neovim is not asked.
    let asked = |client: &Client| {
        client
            .server_requests
            .iter()
            .filter(|request| request["method"] == "workspace/applyEdit")
            .count()
    };
    let before = asked(&client);
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 2, "version": 3, "content": "third", "action": "delete"}),
    );
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(result, json!({"result": "landed", "line": 2, "version": 3}));
    client.request("workspace/symbol", json!({"query": ""}));
    assert_eq!(asked(&client), before);

    // Backspace in the page's first block, emptied, removes it and names no block to open.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        4,
        &text,
        json!({"source": FRUIT, "line": 1, "version": 3, "content": "", "action": "backspace"}),
    );
    assert_eq!(text, "- third\n");
    assert_eq!(result, json!({"result": "landed", "version": 4}));
    client.shutdown();
}

#[test]
fn a_plugin_inserts_and_removes_blocks_in_the_buffer() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // With neither option, the new block is the last child, as in Logseq's insertBlock.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        TEXT,
        json!({"source": FRUIT, "line": 1, "version": 1, "content": "Water the plants", "action": "insert"}),
    );
    assert_eq!(
        text,
        "- first\n\t- child\n\t- Water the plants\n- second\n  continued\n- third\n"
    );
    assert_eq!(result, json!({"result": "landed", "line": 3, "version": 2}));

    // The previous sibling, with both options.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &text,
        json!({"source": FRUIT, "line": 6, "version": 2, "content": "before third",
               "action": "insert", "sibling": true, "before": true}),
    );
    assert_eq!(
        text,
        "- first\n\t- child\n\t- Water the plants\n- second\n  continued\n- before third\n- third\n"
    );
    assert_eq!(result, json!({"result": "landed", "line": 6, "version": 3}));

    // A name from an older version is stale.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 2, "content": "late", "action": "insert"}),
    );
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(result["result"], "stale");

    // Removing a block takes its children.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        4,
        &text,
        json!({"source": FRUIT, "line": 1, "version": 3, "content": "", "action": "remove"}),
    );
    assert_eq!(text, "- second\n  continued\n- before third\n- third\n");
    assert_eq!(result, json!({"result": "landed", "version": 4}));

    // Removing the last block.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        5,
        &text,
        json!({"source": FRUIT, "line": 4, "version": 4, "content": "", "action": "remove"}),
    );
    assert_eq!(text, "- second\n  continued\n- before third\n");
    assert_eq!(result, json!({"result": "landed", "version": 5}));
    client.shutdown();
}

#[test]
fn a_plugin_inserts_a_tree_of_blocks_in_one_edit() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // `first` has a child, so with `sibling` left out the tree becomes its first children.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        TEXT,
        json!({"source": FRUIT, "line": 1, "version": 1, "content": "", "action": "batch",
               "to": "auto", "keep_ids": true,
               "tree": [{"depth": 0, "content": "x\nid:: 6512a0f4-0000-4000-8000-000000000009"},
                        {"depth": 1, "content": "y"},
                        {"depth": 0, "content": "z"}]}),
    );
    assert_eq!(
        text,
        "- first\n\t- x\n\t  id:: 6512a0f4-0000-4000-8000-000000000009\n\t\t- y\n\t- z\n\t- child\n- second\n  continued\n- third\n"
    );
    assert_eq!(result, json!({"result": "landed", "line": 2, "version": 2}));

    // With keepUUID, an id already on the page refuses the edit before Neovim hears of it.
    client
        .server_requests
        .retain(|request| request["method"] != "workspace/applyEdit");
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 2, "content": "", "action": "batch",
                "to": "after", "keep_ids": true,
                "tree": [{"depth": 0, "content": "again\nid:: 6512A0F4-0000-4000-8000-000000000009"}]}),
    );
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(result["result"], "refused");
    assert!(
        client
            .server_requests
            .iter()
            .all(|request| request["method"] != "workspace/applyEdit"),
        "Neovim receives no edit"
    );

    // An empty tree is a bad edit.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 2, "content": "", "action": "batch",
                "to": "after", "tree": []}),
    );
    assert_eq!(reply.status, 400);

    // So is a tree whose depths make no outline.
    for tree in [
        json!([{"depth": 1, "content": "x"}]),
        json!([{"depth": 0, "content": "x"}, {"depth": 2, "content": "y"}]),
    ] {
        let reply = post_edit(
            &host,
            Some(&token),
            &json!({"source": FRUIT, "line": 1, "version": 2, "content": "", "action": "batch",
                    "to": "after", "tree": tree}),
        );
        assert_eq!(reply.status, 400, "{tree}");
    }
    client.shutdown();
}

#[test]
fn backspace_on_selected_blocks_removes_them_in_one_edit() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // `first` with its child and `third`, apart from each other, in one workspace/applyEdit.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        TEXT,
        json!({"source": FRUIT, "line": 1, "version": 1, "content": "", "action": "remove",
               "lines": [2, 5]}),
    );
    assert_eq!(text, "- second\n  continued\n");
    assert_eq!(result, json!({"result": "landed", "version": 2}));

    // A line that starts no block makes the whole removal stale.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 2, "content": "", "action": "remove",
                "lines": [2]}),
    );
    let result: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(result["result"], "stale");
    client.shutdown();
}

#[test]
fn a_removal_that_neovim_drops_is_stale() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let edit = json!({"source": FRUIT, "line": 3, "version": 1, "content": "", "action": "remove"});
    let sent = {
        let (host, token) = (host.clone(), token.clone());
        std::thread::spawn(move || post_edit(&host, Some(&token), &edit))
    };
    client.wait_for_server_request("workspace/applyEdit");
    // Neovim answers `applied: true` but its next change is the person's own typing.
    client.replace(&uri, 2, TEXT, "first", "first!");
    let result: Value = serde_json::from_str(&sent.join().unwrap().body).unwrap();
    assert_eq!(result["result"], "stale");
    client.shutdown();
}

/// The path the view serves the page of `relative` at, such as `/Pear/`.
fn route_of(host: &str, garden: &Garden, relative: &str) -> String {
    let file = garden.path(relative);
    let opened = get(host, &format!("/_lsg/open?file={}", file.to_string_lossy()));
    assert_eq!(opened.status, 302, "{}", opened.body);
    opened.header("Location").unwrap().to_owned()
}

/// Post a click on a link to `route` from the browser.
fn visit(host: &str, token: Option<&str>, route: &str) -> Reply {
    post(host, "visit", token, &json!({ "route": route }))
}

/// Wait until the view's main loop has handled every request a browser sent before: a block's
/// text goes through the same queue, so its answer comes after them. Then read what the
/// server sent `client` meanwhile.
fn settled(host: &str, token: &str, client: &mut Client) {
    exchange(
        host,
        &format!(
            "GET /_lsg/live/block?source=pages/Fruit.md&line=1&version=0 HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    client.request("lsg/status", Value::Null);
}

/// The URIs of the documents the server asked `client` to show, in order.
fn shown(client: &Client) -> Vec<String> {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "window/showDocument")
        .map(|request| request["params"]["uri"].as_str().unwrap().to_owned())
        .collect()
}

/// A garden with `pages/Fruit.md`, `pages/Pear.md` and `pages/Plants___Fern.md`, whose
/// namespace parent `Plants` has no file.
fn garden_with_links() -> Garden {
    let garden = garden();
    garden.write("pages/Pear.md", "- ripe\n");
    garden.write("pages/Plants___Fern.md", "- green\n");
    garden
}

#[test]
fn a_click_in_the_browser_opens_the_page_in_neovim() {
    let garden = garden_with_links();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // Another site can't move Neovim.
    let pear = route_of(&host, &garden, "pages/Pear.md");
    assert_eq!(visit(&host, None, &pear).status, 403);
    assert_eq!(visit(&host, Some("wrong"), &pear).status, 403);

    // A route that is no page moves nothing.
    assert_eq!(visit(&host, Some(&token), "/no-such-page/").status, 204);
    settled(&host, &token, &mut client);
    assert!(shown(&client).is_empty(), "{:?}", shown(&client));

    // A page with a file opens that file, and takes the focus.
    let page = get(&host, &pear);
    let serial = self::settings(&page.body)["serial"].as_u64().unwrap();
    let pear_updates = updates(&host, pear.trim_start_matches('/'), serial);
    assert_eq!(visit(&host, Some(&token), &pear).status, 204);
    let request = client.wait_for_server_request("window/showDocument");
    assert_eq!(request["uri"], garden.uri("pages/Pear.md"));
    assert_eq!(request["takeFocus"], true);

    // Once Neovim opens it, the browser draws it from the buffer and can edit it.
    client.open(&garden.uri("pages/Pear.md"), "- ripe\n");
    let update = next(&pear_updates);
    assert_eq!(update["source"], "pages/Pear.md", "{update}");
    assert!(update["version"].as_u64().is_some(), "{update}");

    // A namespace parent with no file opens the file Logseq would create, unwritten.
    let fern = route_of(&host, &garden, "pages/Plants___Fern.md");
    let parent = format!(
        "{}/",
        fern.trim_end_matches('/').rsplit_once('/').unwrap().0
    );
    assert_eq!(visit(&host, Some(&token), &parent).status, 204);
    settled(&host, &token, &mut client);
    assert_eq!(
        shown(&client),
        [garden.uri("pages/Pear.md"), garden.uri("pages/Plants.md")]
    );
    assert!(!garden.path("pages/Plants.md").exists());
    client.shutdown();
}

#[test]
fn a_click_moves_only_the_browser_while_following_is_off() {
    let garden = garden_with_links();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let pear = route_of(&host, &garden, "pages/Pear.md");

    // The switch turning off sends `lsg.liveCursor` with no arguments.
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveCursor", "arguments": []}),
    );
    visit(&host, Some(&token), &pear);
    settled(&host, &token, &mut client);
    assert!(shown(&client).is_empty(), "{:?}", shown(&client));

    // Turning the switch on sends a follow, which turns following on again.
    follow(&mut client, &uri);
    visit(&host, Some(&token), &pear);
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client), [garden.uri("pages/Pear.md")]);

    // The switch coming on in a buffer that is no page sends no URI, and turns following on.
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveCursor", "arguments": []}),
    );
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveFollow", "arguments": []}),
    );
    visit(&host, Some(&token), &pear);
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client).len(), 2, "{:?}", shown(&client));

    // `\V` with following off.
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri, {"follow": false}]}),
    );
    visit(&host, Some(&token), &pear);
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client).len(), 2, "{:?}", shown(&client));
    client.shutdown();
}

#[cfg(unix)]
#[test]
fn a_click_opens_the_page_in_the_neovim_that_opened_the_view_last() {
    let garden = garden_with_links();
    let runtime = Runtime::new();
    let (mut first, mut second, uri) = two_editors(&garden, &runtime);
    let (host, _, settings) = open_view(&mut first, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    second.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri]}),
    );
    let pear = route_of(&host, &garden, "pages/Pear.md");
    visit(&host, Some(&token), &pear);
    let request = second.wait_for_server_request("window/showDocument");
    assert_eq!(request["uri"], garden.uri("pages/Pear.md"));
    settled(&host, &token, &mut first);
    assert!(shown(&first).is_empty(), "{:?}", shown(&first));
}

const TASKS: &str = "pages/Tasks.md";
const TASK_TEXT: &str = "- TODO buy milk\n\t- a note\n- DONE sell eggs\n";

fn post_check(host: &str, token: Option<&str>, body: &Value) -> Reply {
    let body = body.to_string();
    let token = token.map_or_else(String::new, |token| {
        format!("X-Lsg-Live-Token: {token}\r\n")
    });
    exchange(
        host,
        &format!(
            "POST /_lsg/live/check HTTP/1.1\r\nHost: {host}\r\n{token}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    )
}

/// Click the checkbox of the block on `line` from the drawing of `version`, apply the edit
/// Neovim is asked for as Neovim would, and answer with the new text and the click's result.
fn click_and_apply(
    client: &mut Client,
    host: &str,
    token: &str,
    uri: &str,
    text: &str,
    line: u64,
    version: i64,
) -> (String, Value) {
    client.server_requests.clear();
    let click = json!({"source": TASKS, "line": line, "version": version});
    let sent = {
        let (host, token) = (host.to_owned(), token.to_owned());
        std::thread::spawn(move || post_check(&host, Some(&token), &click))
    };
    let request = client.wait_for_server_request("workspace/applyEdit");
    let change = &request["edit"]["documentChanges"][0];
    assert_eq!(change["textDocument"]["version"], version);
    let mut edits: Vec<(usize, usize, String)> = change["edits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edit| {
            (
                client::offset_of(text, &edit["range"]["start"], client.utf8),
                client::offset_of(text, &edit["range"]["end"], client.utf8),
                edit["newText"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    edits.sort_by_key(|edit| std::cmp::Reverse(edit.0));
    let mut edited = text.to_owned();
    for (start, end, new_text) in edits {
        edited.replace_range(start..end, &new_text);
    }
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": version + 1},
            "contentChanges": [{"text": edited}],
        }),
    );
    let result = serde_json::from_str(&sent.join().unwrap().body).unwrap();
    (edited, result)
}

#[test]
fn a_click_on_a_checkbox_checks_and_unchecks_the_task_in_the_buffer() {
    let garden = garden();
    garden.write(TASKS, TASK_TEXT);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(TASKS);
    client.open(&uri, TASK_TEXT);
    let (host, page, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    assert!(
        page.contains("<input class=\"task-checkbox\" type=\"checkbox\" disabled>"),
        "the browser's script enables the box, so the page is drawn as the site draws it"
    );

    let (text, result) = click_and_apply(&mut client, &host, &token, &uri, TASK_TEXT, 1, 1);
    assert_eq!(text, "- DONE buy milk\n\t- a note\n- DONE sell eggs\n");
    assert_eq!(result, json!({"result": "landed", "line": 1, "version": 2}));

    let (text, result) = click_and_apply(&mut client, &host, &token, &uri, &text, 3, 2);
    assert_eq!(
        text, "- DONE buy milk\n\t- a note\n- LATER sell eggs\n",
        "unchecking writes the garden's first marker, as :Lsg done does"
    );
    assert_eq!(result["result"], "landed");
    assert_eq!(garden.read(TASKS), TASK_TEXT, "the file stays unsaved");
    client.shutdown();
}

#[test]
fn a_click_from_an_older_drawing_or_another_site_does_not_reach_neovim() {
    let garden = garden();
    garden.write(TASKS, TASK_TEXT);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(TASKS);
    client.open(&uri, TASK_TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let click = json!({"source": TASKS, "line": 1, "version": 1});
    assert_eq!(post_check(&host, None, &click).status, 403);
    assert_eq!(post_check(&host, Some("not-the-token"), &click).status, 403);

    client.replace(&uri, 2, TASK_TEXT, "milk", "oat milk");
    // An answer to a request says the server has handled the change before it.
    client.request("workspace/symbol", json!({"query": ""}));
    let stale = post_check(&host, Some(&token), &click);
    let stale: Value = serde_json::from_str(&stale.body).unwrap();
    assert_eq!(stale["result"], "stale");

    let note = json!({"source": TASKS, "line": 2, "version": 2});
    let refused: Value =
        serde_json::from_str(&post_check(&host, Some(&token), &note).body).unwrap();
    assert_eq!(refused["result"], "refused", "a block that is not a task");
    client.request("workspace/symbol", json!({"query": ""}));
    assert!(
        !client
            .server_requests
            .iter()
            .any(|request| request["method"] == "workspace/applyEdit")
    );
    client.shutdown();
}

#[test]
fn a_click_on_a_running_task_closes_its_clock_as_lsg_done_does() {
    let garden = garden();
    let text = "- DOING write it\n  :LOGBOOK:\n  CLOCK: [2020-01-01 Wed 09:00]\n  :END:\n";
    garden.write(TASKS, text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(TASKS);
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let (edited, result) = click_and_apply(&mut client, &host, &token, &uri, text, 1, 1);
    assert_eq!(result["result"], "landed");
    assert!(edited.starts_with("- DONE write it\n"), "{edited}");
    assert!(
        edited.contains("CLOCK: [2020-01-01 Wed 09:00]--["),
        "the open clock closes: {edited}"
    );
    client.shutdown();
}

/// Post a click on the block on `line` of the page at `route`, drawn at `version`.
fn visit_block(host: &str, token: &str, route: &str, line: u64, version: u64) -> Reply {
    post(
        host,
        "visit",
        Some(token),
        &json!({ "route": route, "line": line, "version": version }),
    )
}

/// The selection of each document the server asked `client` to show, in order.
fn selections(client: &Client) -> Vec<Value> {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "window/showDocument")
        .map(|request| request["params"]["selection"].clone())
        .collect()
}

/// An empty selection at `line` and `character`, counted from 0.
fn at(line: u64, character: u64) -> Value {
    let position = json!({ "line": line, "character": character });
    json!({ "start": position, "end": position })
}

#[test]
fn a_click_on_a_block_moves_neovims_cursor_to_its_text() {
    let garden = garden_with_links();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let version = settings["version"].as_u64().unwrap();
    let fruit = format!("/{}", settings["route"].as_str().unwrap());

    // The cursor goes after the block's marker, in the text the browser shows: `\t- child`.
    visit_block(&host, &token, &fruit, 2, version);
    let request = client.wait_for_server_request("window/showDocument");
    assert_eq!(request["uri"], uri);
    assert_eq!(request["takeFocus"], true);
    assert_eq!(request["selection"], at(1, 3));

    // A line drawn from an older version, or past the end of the text, opens the page only.
    visit_block(&host, &token, &fruit, 2, version - 1);
    visit_block(&host, &token, &fruit, 99, version);
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client), [uri.clone(), uri.clone(), uri.clone()]);
    assert_eq!(selections(&client), [at(1, 3), Value::Null, Value::Null]);

    // Following off moves nothing.
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveCursor", "arguments": []}),
    );
    visit_block(&host, &token, &fruit, 3, version);
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client).len(), 3, "{:?}", shown(&client));
    client.shutdown();
}

#[cfg(unix)]
#[test]
fn a_click_on_a_block_another_editor_drew_moves_no_cursor() {
    let garden = garden();
    let runtime = Runtime::new();
    let (mut first, mut second, uri) = two_editors(&garden, &runtime);
    let (host, _, settings) = open_view(&mut first, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let fruit = format!("/{}", settings["route"].as_str().unwrap());
    let updates = updates(
        &host,
        settings["route"].as_str().unwrap(),
        settings["serial"].as_u64().unwrap(),
    );
    // The other editor adds a block, unsaved, so the browser's line 2 is a block the leader's
    // buffer doesn't hold.
    second.replace(&uri, 0, TEXT, "- first", "- first\n    - new");
    let version = next(&updates)["version"].as_u64().unwrap();
    visit_block(&host, &token, &fruit, 2, version);
    let request = first.wait_for_server_request("window/showDocument");
    assert_eq!(request["uri"], uri);
    assert_eq!(request["selection"], Value::Null);

    // Once the leader's buffer holds the same text, the line counts there too.
    first.replace(&uri, 2, TEXT, "- first", "- first\n    - new");
    let version = next(&updates)["version"].as_u64().unwrap();
    visit_block(&host, &token, &fruit, 2, version);
    settled(&host, &token, &mut first);
    assert_eq!(selections(&first).last(), Some(&at(1, 6)));
}

/// Send `Mod+Z`, or `Mod+Shift+Z` with `redo`, from the browser on a thread, answer the
/// `lsg/undo` request it causes with `answer`, and return the request's params and the result.
fn undo_with(
    client: &mut Client,
    host: &str,
    token: &str,
    version: i32,
    redo: bool,
    answer: Value,
) -> (Value, std::thread::JoinHandle<Value>) {
    client.answers.insert("lsg/undo".to_owned(), answer);
    client.server_requests.clear();
    let body = json!({"source": FRUIT, "version": version, "redo": redo});
    let sent = {
        let (host, token) = (host.to_owned(), token.to_owned());
        std::thread::spawn(move || {
            let reply = post(&host, "undo", Some(&token), &body);
            assert_eq!(reply.status, 200, "{}", reply.body);
            serde_json::from_str(&reply.body).unwrap()
        })
    };
    let params = client.wait_for_server_request("lsg/undo");
    (params, sent)
}

#[test]
fn mod_z_in_the_browser_undoes_and_redoes_through_the_editor() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let text = client.replace(&uri, 2, TEXT, "first", "first!");
    // The server answers requests in order, so once this answer arrives it has drawn version
    // 2, which the browser's undo below names.
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri]}),
    );

    // The editor undoes the change and sends it: the undo lands in the page's next version.
    let applied = json!({"result": {"applied": true}});
    let (params, sent) = undo_with(&mut client, &host, &token, 2, false, applied.clone());
    assert_eq!(params, json!({"textDocument": {"uri": uri}, "redo": false}));
    client.replace(&uri, 3, &text, "first!", "first");
    assert_eq!(
        sent.join().unwrap(),
        json!({"result": "landed", "version": 3})
    );

    let (params, sent) = undo_with(&mut client, &host, &token, 3, true, applied);
    assert_eq!(params["redo"], true);
    client.replace(&uri, 4, TEXT, "first", "first!");
    assert_eq!(
        sent.join().unwrap(),
        json!({"result": "landed", "version": 4})
    );

    // An editor with nothing to redo answers `applied: false`.
    let (_, sent) = undo_with(
        &mut client,
        &host,
        &token,
        4,
        true,
        json!({"result": {"applied": false}}),
    );
    assert_eq!(sent.join().unwrap(), json!({"result": "nothing"}));

    // An editor without lsg's plugin doesn't know the request.
    let missing = json!({"error": {"code": -32601, "message": "method not found"}});
    let (_, sent) = undo_with(&mut client, &host, &token, 4, false, missing);
    assert_eq!(sent.join().unwrap(), json!({"result": "unsupported"}));
    let (_, sent) = undo_with(
        &mut client,
        &host,
        &token,
        4,
        false,
        json!({"result": null}),
    );
    assert_eq!(sent.join().unwrap(), json!({"result": "unsupported"}));

    // A browser that shows an older version is told so, and the editor is not asked.
    client.server_requests.clear();
    let reply = post(
        &host,
        "undo",
        Some(&token),
        &json!({"source": FRUIT, "version": 2}),
    );
    assert_eq!(
        serde_json::from_str::<Value>(&reply.body).unwrap(),
        json!({"result": "stale"})
    );
    client.request("workspace/symbol", json!({"query": ""}));
    assert!(
        client
            .server_requests
            .iter()
            .all(|request| request["method"] != "lsg/undo")
    );

    // Another site cannot undo.
    let reply = post(&host, "undo", None, &json!({"source": FRUIT, "version": 4}));
    assert_eq!(reply.status, 403);
    client.shutdown();
}

/// Ask for the block editor's completion items for the block on `line` of `pages/Fruit.md`.
fn complete(host: &str, token: &str, line: u64, version: &Value, content: &str) -> Reply {
    let caret = content.encode_utf16().count();
    let body = json!({"source": FRUIT, "line": line, "version": version, "content": content, "caret": caret});
    post(host, "complete", Some(token), &body)
}

fn labels(reply: &Reply) -> Vec<String> {
    assert_eq!(reply.status, 200, "{}", reply.body);
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["label"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_block_editor_completes_page_names_tags_and_property_values() {
    let garden = garden();
    garden.write("pages/Pear.md", "- ripe\n");
    garden.write("pages/Apple.md", "type:: fruit\n\n- red\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap();
    let version = &settings["version"];

    // A page link in the unsaved text of the block `second`, on line 3.
    let reply = complete(&host, token, 3, version, "see [[Pe");
    assert_eq!(labels(&reply).first().map(String::as_str), Some("Pear"));
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    let pear = &answer["items"][0];
    assert_eq!(pear["from"], 6, "{pear}");
    assert_eq!(pear["to"], 8, "{pear}");
    assert_eq!(pear["text"], "Pear]]", "{pear}");
    // The buffer is unchanged: no edit went to Neovim.
    assert_eq!(applied_edits(&client), 0);

    // A tag, and a property value on a continuation line.
    assert!(labels(&complete(&host, token, 3, version, "see #Pe")).contains(&"Pear".to_owned()));
    assert!(
        labels(&complete(&host, token, 3, version, "second\ntype:: fr"))
            .contains(&"fruit".to_owned())
    );

    // A block reference opens no menu.
    assert!(labels(&complete(&host, token, 3, version, "((ab")).is_empty());

    // An older version is stale.
    let stale = complete(
        &host,
        token,
        3,
        &json!(version.as_i64().unwrap() - 1),
        "[[Pe",
    );
    assert_eq!(stale.status, 409, "{}", stale.body);
    assert!(stale.body.contains("stale"), "{}", stale.body);

    // Another site cannot ask.
    let body = json!({"source": FRUIT, "line": 3, "version": version, "content": "[[", "caret": 2});
    assert_eq!(post(&host, "complete", None, &body).status, 403);
}

/// The item labelled `label` in a completion reply.
fn item<'a>(answer: &'a Value, label: &str) -> &'a Value {
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["label"] == label)
        .unwrap_or_else(|| panic!("no {label} in {answer}"))
}

fn answer(reply: &Reply) -> Value {
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

#[test]
fn the_block_editor_runs_slash_and_block_commands_on_its_text() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap();
    let version = &settings["version"];

    // A task marker goes at the start of the block, with the caret where the `/` was.
    let todo = answer(&complete(&host, token, 3, version, "buy pears /TOD"));
    let todo = item(&todo, "TODO");
    assert_eq!(todo["content"], "TODO buy pears ", "{todo}");
    assert_eq!(todo["stops"], json!(["TODO buy pears ".len()]), "{todo}");
    assert!(todo.get("buffer").is_none(), "{todo}");

    // A heading changes the first line of a block with a continuation line.
    let body = json!({"source": FRUIT, "line": 3, "version": version, "content": "Fruit /h2\nmore", "caret": 9});
    let heading = answer(&post(&host, "complete", Some(token), &body));
    assert_eq!(item(&heading, "h2")["content"], "## Fruit \nmore");

    // A link stops at its URL, then its label, then after it.
    let link = answer(&complete(&host, token, 3, version, "see /Link"));
    let link = item(&link, "Link");
    assert_eq!(link["content"], "see []()", "{link}");
    assert_eq!(link["stops"], json!([7, 5, 8]), "{link}");

    // A block command writes its lines in the block.
    let quote = answer(&complete(&host, token, 3, version, "<quo"));
    let quote = item(&quote, "Quote");
    let content = quote["content"].as_str().unwrap();
    assert!(content.starts_with("#+BEGIN_QUOTE\n"), "{quote}");
    assert!(content.ends_with("#+END_QUOTE"), "{quote}");
    let stop = quote["stops"][0].as_u64().unwrap() as usize;
    assert_eq!(&content[..stop], "#+BEGIN_QUOTE\n", "{quote}");

    // Choosing an item changed nothing in the buffer.
    assert_eq!(applied_edits(&client), 0);
    client.shutdown();
}

#[test]
fn the_slash_menu_lists_matching_plugin_commands_after_its_own() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap();
    let version = &settings["version"];
    let plugins = json!([
        "Insert weather",
        "Add checklist",
        "Zzz plugin command",
        "Quote it"
    ]);
    let ask = |content: &str| {
        let caret = content.encode_utf16().count();
        let body = json!({"source": FRUIT, "line": 3, "version": version, "content": content,
            "caret": caret, "plugins": plugins});
        answer(&post(&host, "complete", Some(token), &body))
    };

    // The plugins' commands follow lsg's own, each with its index and the typed text's span.
    let menu = ask("buy pears /t");
    let items = menu["items"].as_array().unwrap();
    let first = items
        .iter()
        .position(|item| item.get("plugin").is_some())
        .expect("a plugin item");
    assert!(first > 0, "{menu}");
    assert!(
        items[first..]
            .iter()
            .all(|item| item.get("plugin").is_some()),
        "{menu}"
    );
    let weather = item(&menu, "Insert weather");
    assert_eq!(weather["plugin"], 0, "{weather}");
    assert_eq!(weather["from"], 10, "{weather}");
    assert_eq!(weather["to"], 12, "{weather}");

    // The typed text filters the plugin's commands.
    let check = ask("/check");
    assert!(
        check["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["plugin"] == 1),
        "{check}"
    );
    assert!(
        !check["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["plugin"] == 0),
        "{check}"
    );

    // A plugin's command can match alone.
    let alone = ask("/zzz");
    let items = alone["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{alone}");
    assert_eq!(items[0]["plugin"], 2, "{alone}");

    // No menu in a URL, and none of the plugin's commands after `<`.
    assert!(
        ask("https://example.com/zzz")["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    // The span counts UTF-16 code units, as the browser's editor does.
    let wide = ask("café 🍐 /zzz");
    let zzz = item(&wide, "Zzz plugin command");
    assert_eq!(zzz["from"], 8, "{zzz}");
    assert_eq!(zzz["to"], 12, "{zzz}");

    // A label `<quo` would match stays out of the `<` menu, which lists lsg's own commands.
    let quote = ask("<quo");
    assert!(!quote["items"].as_array().unwrap().is_empty(), "{quote}");
    assert!(
        !quote["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item.get("plugin").is_some()),
        "{quote}"
    );
    client.shutdown();
}

#[test]
fn a_command_that_changes_other_blocks_goes_to_the_buffer() {
    let garden = garden();
    garden.write(
        "pages/Templates.md",
        "- Weekly review\n  template:: Weekly\n\t- Wins\n\t- Plans\n",
    );
    let text = "- first\n- \n- third\n";
    garden.write(FRUIT, text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    let reply = complete(&host, &token, 2, &settings["version"], "/week");
    let menu = answer(&reply);
    let weekly = item(&menu, "Template: Weekly");
    assert_eq!(weekly["buffer"], true, "{weekly}");
    assert!(weekly.get("content").is_none(), "{weekly}");

    // A label no command at the caret has is stale, and no edit goes to Neovim.
    let gone = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 2, "version": 1, "content": "/week", "action": "command", "caret": 5, "label": "Template: Gone"}),
    );
    let result: Value = serde_json::from_str(&gone.body).unwrap();
    assert_eq!(result["result"], "stale", "{result}");

    // Picking the template writes its blocks as one edit, and the editor opens at the end of
    // its last block.
    let (result, text) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 2, "version": 1, "content": "/week", "action": "command", "caret": 5, "label": "Template: Weekly"}),
    );
    assert_eq!(
        text,
        "- first\n- Weekly review\n\t- Wins\n\t- Plans\n- third\n"
    );
    assert_eq!(
        result,
        json!({"result": "landed", "line": 4, "version": 2, "caret": 5})
    );
    client.shutdown();
}

const TART_ID: &str = "6578a1b2-0000-4000-8000-000000000001";

/// A garden with `pages/Fruit.md`, a block on `Pie` without an id and a block on `Tart` with
/// one.
fn garden_with_blocks() -> Garden {
    let garden = garden();
    garden.write("pages/Pie.md", "- apple pie recipe\n  with crust\n");
    garden.write(
        "pages/Tart.md",
        &format!("- apple tart\n  id:: {TART_ID}\n"),
    );
    garden
}

/// The block editor's items for `content` on `line` of `pages/Fruit.md`.
fn block_items(host: &str, token: &str, line: u64, version: &Value, content: &str) -> Vec<Value> {
    let reply = complete(host, token, line, version, content);
    assert_eq!(reply.status, 200, "{}", reply.body);
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    answer["items"].as_array().unwrap().clone()
}

fn block<'a>(items: &'a [Value], label: &str) -> &'a Value {
    items
        .iter()
        .find(|item| item["label"] == label)
        .unwrap_or_else(|| panic!("no item {label} in {items:?}"))
}

/// The `workspace/applyEdit` requests the server has sent since the test forgot the others.
fn apply_edits(client: &Client) -> Vec<Value> {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "workspace/applyEdit")
        .map(|request| request["params"].clone())
        .collect()
}

#[test]
fn the_block_editor_offers_blocks_after_double_parentheses() {
    let garden = garden_with_blocks();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap();
    let version = &settings["version"];

    let items = block_items(&host, token, 3, version, "see ((apple");
    // A block without an id carries the write that gives it one, and its whole text.
    let pie = block(&items, "apple pie recipe");
    assert_eq!(pie["from"], 6, "{pie}");
    assert_eq!(pie["to"], 11, "{pie}");
    assert_eq!(pie["detail"], "Pie", "{pie}");
    assert!(
        pie["documentation"]
            .as_str()
            .unwrap()
            .contains("with crust"),
        "{pie}"
    );
    let write = &pie["write"];
    assert_eq!(write["path"], "pages/Pie.md", "{pie}");
    assert_eq!(write["blockStart"], 0, "{pie}");
    assert_eq!(write["firstLine"], "apple pie recipe", "{pie}");
    assert_eq!(
        pie["text"],
        format!("{}))", write["id"].as_str().unwrap()),
        "{pie}"
    );
    // A block with an id is referenced by it, and writes nothing.
    let tart = block(&items, "apple tart");
    assert_eq!(tart["text"], format!("{TART_ID}))"), "{tart}");
    assert!(tart.get("write").is_none(), "{tart}");
    // Nothing went to Neovim.
    assert_eq!(applied_edits(&client), 0);

    // The block being edited and its parents are left out, however long the editor's text
    // has grown past the block's indexed text.
    let long = "a child that has grown much longer than it was ((child";
    let labels: Vec<_> = block_items(&host, token, 2, version, long)
        .iter()
        .map(|item| item["label"].as_str().unwrap().to_owned())
        .collect();
    assert!(!labels.contains(&"child".to_owned()), "{labels:?}");
    let long = "a child that has grown much longer than it was ((first";
    let labels: Vec<_> = block_items(&host, token, 2, version, long)
        .iter()
        .map(|item| item["label"].as_str().unwrap().to_owned())
        .collect();
    assert!(!labels.contains(&"first".to_owned()), "{labels:?}");
    // Another block of the same page is offered.
    let items = block_items(&host, token, 3, version, "see ((third");
    assert!(block(&items, "third").get("write").is_some());
    client.shutdown();
}

#[test]
fn a_chosen_block_on_another_page_gains_an_id_when_the_block_is_saved() {
    let garden = garden_with_blocks();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let version = settings["version"].as_i64().unwrap();

    let items = block_items(&host, &token, 3, &json!(version), "see ((apple pie");
    let pie = block(&items, "apple pie recipe");
    let id = pie["write"]["id"].as_str().unwrap().to_owned();
    let content = format!("see (({id}))");
    let edit = json!({"source": FRUIT, "line": 3, "version": version, "content": content, "ids": [pie["write"]]});
    let (result, edited) = outline_edit(&mut client, &host, &token, &uri, version + 1, TEXT, edit);
    assert_eq!(result["result"], "landed", "{result}");
    assert_eq!(
        edited,
        format!("- first\n\t- child\n- see (({id}))\n- third\n")
    );
    // The block on `Pie` gains its id in a second edit, as `lsg.writeBlockId` writes it.
    client
        .server_requests
        .retain(|request| request["method"] != "workspace/applyEdit");
    let pie_edit = &client.wait_for_server_request("workspace/applyEdit")["edit"];
    let written = pie_edit.to_string();
    assert!(written.contains("Pie.md"), "{written}");
    assert!(written.contains(&format!("id:: {id}")), "{written}");
    client.shutdown();
}

#[test]
fn a_chosen_block_on_the_same_page_gains_an_id_in_the_same_edit() {
    let garden = garden_with_blocks();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let version = settings["version"].as_i64().unwrap();

    // A block below the edited one.
    let items = block_items(&host, &token, 3, &json!(version), "see ((third");
    let write = block(&items, "third")["write"].clone();
    let id = write["id"].as_str().unwrap().to_owned();
    let edit = json!({"source": FRUIT, "line": 3, "version": version, "content": format!("see (({id}))"), "ids": [write]});
    let (result, edited) = outline_edit(&mut client, &host, &token, &uri, version + 1, TEXT, edit);
    assert_eq!(result["result"], "landed", "{result}");
    assert_eq!(
        edited,
        format!("- first\n\t- child\n- see (({id}))\n- third\n  id:: {id}\n")
    );
    assert_eq!(apply_edits(&client).len(), 1, "one edit, so one undo step");

    // A block above the edited one: the edited block moves down a line.
    let version = version + 1;
    let items = block_items(&host, &token, 4, &json!(version), "see ((first");
    let write = block(&items, "first")["write"].clone();
    let first = write["id"].as_str().unwrap().to_owned();
    // The editor shows the block's `id::` line, and keeps it.
    let content = format!("third, see (({first}))\nid:: {id}");
    let edit = json!({"source": FRUIT, "line": 4, "version": version, "content": content, "ids": [write], "action": "split", "rest": ""});
    let (result, again) =
        outline_edit(&mut client, &host, &token, &uri, version + 1, &edited, edit);
    assert_eq!(result["result"], "landed", "{result}");
    assert_eq!(
        again,
        format!(
            "- first\n  id:: {first}\n\t- child\n- see (({id}))\n- third, see (({first}))\n  id:: {id}\n-\n"
        )
    );
    assert_eq!(
        result["line"], 7,
        "the new block after the moved one: {result}"
    );
    client.shutdown();
}

#[test]
fn a_deleted_reference_writes_no_id() {
    let garden = garden_with_blocks();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let version = settings["version"].as_i64().unwrap();

    let items = block_items(&host, &token, 3, &json!(version), "see ((third");
    let write = block(&items, "third")["write"].clone();
    let edit = json!({"source": FRUIT, "line": 3, "version": version, "content": "see nothing", "ids": [write]});
    let (result, edited) = outline_edit(&mut client, &host, &token, &uri, version + 1, TEXT, edit);
    assert_eq!(result["result"], "landed", "{result}");
    assert_eq!(edited, "- first\n\t- child\n- see nothing\n- third\n");
    client.shutdown();
}

const NEW_ID: &str = "6750a1b2-0000-4000-8000-0000000000ee";

#[test]
fn a_new_block_reference_on_the_same_page_draws_without_a_save() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    // As choosing the third block after `((` does: one edit writes the reference and the id.
    let text = TEXT
        .replace("- first\n", &format!("- first (({NEW_ID}))\n"))
        .replace("- third\n", &format!("- third\n  id:: {NEW_ID}\n"));
    let whole = client.replace(&uri, 2, TEXT, TEXT, &text);
    assert_eq!(whole, text);
    let update = next(&updates);
    assert!(update["wait"].is_null(), "{update}");
    assert!(
        !update.to_string().contains(&format!("(({NEW_ID}))")),
        "{update}"
    );
    client.shutdown();
}

#[test]
fn a_reference_to_a_block_another_buffer_gave_an_id_draws_its_text() {
    let garden = garden();
    let pie_text = "- apple pie recipe\n- crust\n";
    garden.write("pages/Pie.md", pie_text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let pie = garden.uri("pages/Pie.md");
    client.open(&uri, TEXT);
    client.open(&pie, pie_text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());

    // Choosing the block on `Pie` writes its id there and the reference here, neither saved.
    let pie_text = client.replace(
        &pie,
        2,
        pie_text,
        "- apple pie recipe\n",
        &format!("- apple pie recipe\n  id:: {NEW_ID}\n"),
    );
    client.replace(&uri, 2, TEXT, "- first", &format!("- first (({NEW_ID}))"));
    let update = loop {
        let update = next(&updates);
        if update.to_string().contains("first") {
            break update;
        }
    };
    assert!(update["wait"].is_null(), "{update}");
    assert!(update.to_string().contains("apple pie recipe"), "{update}");

    // Editing the referenced block on `Pie` redraws the reference on `Fruit`.
    client.replace(&pie, 3, &pie_text, "apple pie recipe", "cherry pie recipe");
    let update = next(&updates);
    assert!(update.to_string().contains("cherry pie recipe"), "{update}");

    // A change on `Pie` that the reference doesn't show sends `Fruit` nothing.
    let pie_text = pie_text.replace("apple pie recipe", "cherry pie recipe");
    client.replace(&pie, 4, &pie_text, "crust", "crumb");
    if let Ok(update) = updates.recv_timeout(Duration::from_millis(500)) {
        panic!("a change the page doesn't show sent {update}");
    }
    client.shutdown();
}

#[test]
fn a_page_that_embeds_another_open_page_redraws_when_it_changes() {
    let garden = garden();
    let pie_text = "- apple pie recipe\n";
    garden.write("pages/Pie.md", pie_text);
    let text = format!("{TEXT}- {{{{embed [[Pie]]}}}}\n");
    garden.write(FRUIT, &text);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let pie = garden.uri("pages/Pie.md");
    client.open(&uri, &text);
    client.open(&pie, pie_text);
    let (host, page, settings) = open_view(&mut client, &uri);
    assert!(page.contains("apple pie recipe"), "{page}");
    let route = settings["route"].as_str().unwrap().to_owned();
    let updates = updates(&host, &route, settings["serial"].as_u64().unwrap());
    client.replace(&pie, 2, pie_text, "apple", "cherry");
    let update = next(&updates);
    assert!(update.to_string().contains("cherry pie recipe"), "{update}");
    client.shutdown();
}

#[test]
fn the_block_menu_copies_references_and_writes_missing_ids_in_one_edit() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = "- a\n\t- b\n\t  id:: 6745a1b2-0000-4000-8000-000000000002\n- c\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // A block with an id answers at once, with no edit.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 2, "version": 1, "content": "", "action": "embeds"}),
    );
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer["result"], "landed");
    assert_eq!(
        answer["text"],
        "{{embed ((6745a1b2-0000-4000-8000-000000000002))}}"
    );

    // The block menu's reference names the one block.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 2, "version": 1, "content": "", "action": "reference"}),
    );
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer["text"], "((6745a1b2-0000-4000-8000-000000000002))");

    // Blocks without one get an id line each, in one edit, and the answer copies
    // the selection's references by level.
    let (answer, edited) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 1, "lines": [2, 4], "version": 1, "content": "", "action": "references"}),
    );
    assert_eq!(answer["result"], "landed", "{answer}");
    let ids: Vec<&str> = edited
        .lines()
        .filter_map(|line| line.trim().strip_prefix("id:: "))
        .collect();
    assert_eq!(ids.len(), 3, "{edited}");
    assert!(
        edited.starts_with(&format!("- a\n  id:: {}\n\t- b\n", ids[0])),
        "{edited}"
    );
    assert!(
        edited.ends_with(&format!("- c\n  id:: {}\n", ids[2])),
        "{edited}"
    );
    assert_eq!(
        answer["text"],
        format!("- (({}))\n\n\t- (({}))\n\n- (({}))", ids[0], ids[1], ids[2])
    );
    client.shutdown();
}

#[test]
fn the_block_menu_makes_cards_and_toggles_a_number_list() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = "- question\n- old #card\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    let (answer, carded) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 1, "lines": [2], "version": 1, "content": "", "action": "card"}),
    );
    assert_eq!(answer["result"], "landed", "{answer}");
    assert_eq!(carded, "- question #card\n- old #card\n");

    let (_, numbered) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &carded,
        json!({"source": FRUIT, "line": 1, "version": 2, "content": "", "action": "number-list"}),
    );
    assert_eq!(
        numbered,
        "- question #card\n  logseq.order-list-type:: number\n- old #card\n"
    );

    // A line that starts no block makes the item stale.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 2, "version": 3, "content": "", "action": "card"}),
    );
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer["result"], "stale", "line 2 is a property line now");
    client.shutdown();
}

#[test]
fn the_block_menu_sets_headings_in_one_edit() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = "- first\n- second\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    let (answer, level) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 2, "version": 1, "content": "", "action": "heading", "heading": "2"}),
    );
    assert_eq!(answer["result"], "landed", "{answer}");
    assert_eq!(level, "- first\n- ## second\n");

    // Auto heading takes the marks away and writes the property.
    let (_, auto) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &level,
        json!({"source": FRUIT, "line": 2, "version": 2, "content": "", "action": "heading", "heading": "auto"}),
    );
    assert_eq!(auto, "- first\n- second\n  heading:: true\n");

    // A heading the block has already changes nothing, and answers at once.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 2, "version": 3, "content": "", "action": "heading", "heading": "auto"}),
    );
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer["result"], "landed", "{answer}");
    assert_eq!(answer["version"], 3, "{answer}");

    // A level on the selection replaces one block's property and marks the other, and
    // Remove heading then takes both away, each in one edit.
    let (_, marked) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        4,
        &auto,
        json!({"source": FRUIT, "line": 1, "lines": [2], "version": 3, "content": "", "action": "heading", "heading": "1"}),
    );
    assert_eq!(marked, "- # first\n- # second\n");
    let (_, removed) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        5,
        &marked,
        json!({"source": FRUIT, "line": 1, "lines": [2], "version": 4, "content": "", "action": "heading", "heading": "none"}),
    );
    assert_eq!(removed, "- first\n- second\n");

    // A heading the menu doesn't offer is a bad request.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 5, "content": "", "action": "heading", "heading": "7"}),
    );
    assert_eq!(reply.status, 400);
    client.shutdown();
}

#[test]
fn the_block_menu_makes_a_template_with_a_name_no_other_template_has() {
    let garden = garden();
    garden.write("pages/Templates.md", "- daily\n  template:: Daily\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = "- first\n- meeting\n\t- agenda\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // A name another template has, in any letter case, is refused with no edit.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 1, "content": "", "action": "template", "template": "DAILY"}),
    );
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer["result"], "exists", "{answer}");

    // A block without children gets `template::`, with the name trimmed.
    let (answer, named) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 1, "version": 1, "content": "", "action": "template", "template": " Start "}),
    );
    assert_eq!(answer["result"], "landed", "{answer}");
    assert_eq!(
        named,
        "- first\n  template:: Start\n- meeting\n\t- agenda\n"
    );

    // The switch turned off also writes `template-including-parent:: false`.
    let (_, parentless) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &named,
        json!({"source": FRUIT, "line": 3, "version": 2, "content": "", "action": "template", "template": "Meeting", "including_parent": false}),
    );
    assert_eq!(
        parentless,
        "- first\n  template:: Start\n- meeting\n  template:: Meeting\n  template-including-parent:: false\n\t- agenda\n"
    );

    // A blank name or one with a line break is a bad request.
    for name in ["  ", "a\nb"] {
        let reply = post_edit(
            &host,
            Some(&token),
            &json!({"source": FRUIT, "line": 1, "version": 3, "content": "", "action": "template", "template": name}),
        );
        assert_eq!(reply.status, 400, "{name:?}");
    }
    client.shutdown();
}

fn zoom(client: &mut Client, uri: &str, line: Value) {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveZoom", "arguments": [uri, line]}),
    );
    assert_eq!(answer, Value::Null);
}

/// The next update that names a zoom.
#[track_caller]
fn zoom_update(updates: &mpsc::Receiver<Value>) -> Value {
    loop {
        let update = next(updates);
        if let Some(zoom) = update.get("zoom") {
            return zoom.clone();
        }
    }
}

#[test]
fn the_browser_zooms_as_neovims_window_does() {
    let garden = garden();
    garden.write("pages/Pear.md", "- ripe\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let route = settings["route"].as_str().unwrap().to_owned();
    let serial = settings["serial"].as_u64().unwrap();
    let updates = updates(&host, &route, serial);

    // A zoom on another page says nothing to this browser.
    zoom(&mut client, &garden.uri("pages/Pear.md"), json!(1));
    zoom(&mut client, &uri, json!(2));
    assert_eq!(zoom_update(&updates), json!(2));
    zoom(&mut client, &uri, Value::Null);
    assert_eq!(zoom_update(&updates), Value::Null);

    // A browser that opens the page later hears the last zoom.
    zoom(&mut client, &uri, json!(3));
    assert_eq!(zoom_update(&updates), json!(3));
    let later = self::updates(&host, &route, serial);
    assert_eq!(zoom_update(&later), json!(3));

    // A line of 0 is no line.
    let answer = client.request_raw(
        "workspace/executeCommand",
        json!({"command": "lsg.liveZoom", "arguments": [uri, 0]}),
    );
    let error = answer.unwrap_err();
    assert!(error.to_string().contains("lsg.liveZoom"), "{error}");

    // Turning following off forgets the zoom, and a zoom sent meanwhile goes nowhere.
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveCursor", "arguments": []}),
    );
    zoom(&mut client, &uri, json!(2));
    let after = self::updates(&host, &route, serial);
    cursor(&mut client, &uri, 5);
    loop {
        let update = next(&after);
        assert!(update.get("zoom").is_none(), "{update}");
        if update.get("cursor").is_some() {
            break;
        }
    }
}

/// Post a zoom the person made in the browser: into the block on `line`, or out to the whole
/// page with `None`.
fn visit_zoom(host: &str, token: &str, route: &str, line: Option<u64>, version: u64) -> Reply {
    let mut body = json!({ "route": route, "version": version, "zoom": true });
    if let Some(line) = line {
        body["line"] = json!(line);
    }
    post(host, "visit", Some(token), &body)
}

/// The zoom requests the server sent `client`, in order.
fn zooms(client: &Client) -> Vec<Value> {
    client
        .server_requests
        .iter()
        .filter(|request| request["method"] == "lsg/zoom")
        .map(|request| request["params"].clone())
        .collect()
}

#[test]
fn a_zoom_in_the_browser_zooms_neovim() {
    let garden = garden_with_links();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let version = settings["version"].as_u64().unwrap();
    let fruit = format!("/{}", settings["route"].as_str().unwrap());

    visit_zoom(&host, &token, &fruit, Some(2), version);
    let request = client.wait_for_server_request("lsg/zoom");
    assert_eq!(
        request,
        json!({ "textDocument": { "uri": uri }, "line": 2 })
    );

    // Out to the whole page names no line. A line from an older version, or past the end,
    // asks nothing, and nothing is shown.
    visit_zoom(&host, &token, &fruit, None, version);
    visit_zoom(&host, &token, &fruit, Some(2), version - 1);
    visit_zoom(&host, &token, &fruit, Some(99), version);
    settled(&host, &token, &mut client);
    assert_eq!(
        zooms(&client),
        [
            json!({ "textDocument": { "uri": uri }, "line": 2 }),
            json!({ "textDocument": { "uri": uri } }),
        ]
    );
    assert!(shown(&client).is_empty(), "{:?}", shown(&client));

    // Following off zooms nothing.
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveCursor", "arguments": []}),
    );
    visit_zoom(&host, &token, &fruit, Some(3), version);
    settled(&host, &token, &mut client);
    assert_eq!(zooms(&client).len(), 2);
    client.shutdown();
}

/// Ask the view for the blocks on `lines` as Copy / Export as.. writes them, with `query`
/// adding the format and options.
fn export(host: &str, token: &str, version: i32, lines: &str, query: &str) -> Reply {
    let (line, rest) = lines.split_once(',').unwrap_or((lines, ""));
    exchange(
        host,
        &format!(
            "GET /_lsg/live/export?source={FRUIT}&line={line}&lines={rest}&version={version}&{query} HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    )
}

#[test]
fn copy_as_writes_the_selected_blocks_as_logseq_exports_them() {
    let garden = garden();
    garden.write(
        "pages/Target.md",
        "- target **text**\n  id:: 6571a0a0-0000-4000-8000-000000000001\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text =
        "- first [[Pear]]\n\t- child\n- see ((6571a0a0-0000-4000-8000-000000000001))\n- third\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let answer = |reply: Reply| -> Value {
        assert_eq!(reply.status, 200, "{}", reply.body);
        serde_json::from_str(&reply.body).unwrap()
    };

    // A block and its child, as text.
    let reply = answer(export(&host, &token, 1, "1", "format=text"));
    assert_eq!(reply["text"], "- first [[Pear]]\n\t- child\n");

    // The options Logseq's dialog offers, and a block inside a selected block left out.
    let reply = answer(export(
        &host,
        &token,
        1,
        "1,2,3",
        "format=text&indent=no-indent&remove=page-ref,emphasis&level=1",
    ));
    assert_eq!(reply["text"], "first Pear\nsee target text\n");

    let reply = answer(export(&host, &token, 1, "3", "format=opml"));
    assert!(
        reply["text"]
            .as_str()
            .unwrap()
            .contains("<outline text=\"see target **text**\"/>"),
        "{reply}"
    );

    let reply = answer(export(&host, &token, 1, "1", "format=html"));
    assert_eq!(
        reply["text"],
        "<ul>\n  <li>first <a>[[Pear]]</a></li>\n  <ul>\n    <li>child</li>\n  </ul>\n</ul>"
    );

    // An old version, and an option the dialog never sends.
    let stale = export(&host, &token, 0, "1", "format=text");
    assert_eq!(stale.status, 409, "{}", stale.body);
    assert_eq!(
        serde_json::from_str::<Value>(&stale.body).unwrap()["result"],
        "stale"
    );
    assert_eq!(export(&host, &token, 1, "5", "format=text").status, 409);
    assert_eq!(export(&host, &token, 1, "1", "format=png").status, 400);
    assert_eq!(
        export(&host, &token, 1, "1", "format=text&remove=all").status,
        400
    );
    client.shutdown();
}

#[test]
fn the_block_menu_sets_background_colors_in_one_edit() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = "- first\n- second\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    let (answer, yellow) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 2, "version": 1, "content": "", "action": "background-color", "color": "yellow"}),
    );
    assert_eq!(answer["result"], "landed", "{answer}");
    assert_eq!(yellow, "- first\n- second\n  background-color:: yellow\n");

    // A color the block has already changes nothing, and answers at once.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 2, "version": 2, "content": "", "action": "background-color", "color": "yellow"}),
    );
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer["result"], "landed", "{answer}");
    assert_eq!(answer["version"], 2, "{answer}");

    // A color on the selection replaces one block's value and adds the other's, and Remove
    // background then takes both away, each in one edit.
    let (_, blue) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        3,
        &yellow,
        json!({"source": FRUIT, "line": 1, "lines": [2], "version": 2, "content": "", "action": "background-color", "color": "blue"}),
    );
    assert_eq!(
        blue,
        "- first\n  background-color:: blue\n- second\n  background-color:: blue\n"
    );
    let (_, removed) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        4,
        &blue,
        json!({"source": FRUIT, "line": 1, "lines": [3], "version": 3, "content": "", "action": "background-color", "color": "none"}),
    );
    assert_eq!(removed, "- first\n- second\n");

    // A color the menu doesn't offer is a bad request.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 1, "version": 4, "content": "", "action": "background-color", "color": "#000"}),
    );
    assert_eq!(reply.status, 400);
    client.shutdown();
}

/// The answer of `GET /_lsg/live/page-menu` for the page at `source`: the state that labels
/// the page items of More.
fn page_menu_state(host: &str, token: &str, source: &str) -> Value {
    let reply = exchange(
        host,
        &format!(
            "GET /_lsg/live/page-menu?source={source} HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

fn page_menu_item(host: &str, token: Option<&str>, item: &str) -> Reply {
    post(
        host,
        "page-menu",
        token,
        &json!({"source": FRUIT, "item": item}),
    )
}

#[test]
fn more_favorites_the_page_and_makes_it_public_or_private() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar\n :favorites [\"fruit\"]}\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    let text = "public:: true\n- a\n";
    client.open(&uri, text);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    let graph = garden.path("");
    let graph = graph.file_name().unwrap().to_string_lossy();
    let state = page_menu_state(&host, &token, FRUIT);
    assert_eq!(
        state,
        json!({"result": "landed", "name": "Fruit", "favorite": true, "public": true, "graph": graph, "journal": false}),
    );

    // Unfavorite asks the editor that holds the page to run `lsg.toggleFavorite` on it, as the
    // plugin's `\F` does, so the plugin saves `logseq/config.edn`.
    client.server_requests.clear();
    let reply = page_menu_item(&host, Some(&token), "favorite");
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer, json!({"result": "landed"}));
    let params = client.wait_for_server_request("lsg/favorite");
    assert_eq!(params, json!({"textDocument": {"uri": uri}}));
    client.server_requests.clear();
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.toggleFavorite", "arguments": [params]}),
    );
    let params = client.wait_for_server_request("workspace/applyEdit");
    client.apply_edit(&params["edit"]);
    assert!(!garden.read("logseq/config.edn").contains("\"fruit\""));
    assert_eq!(page_menu_state(&host, &token, FRUIT)["favorite"], false);

    // Make private writes `public:: false` in one edit through the buffer.
    let (answer, private) = outline_edit(
        &mut client,
        &host,
        &token,
        &uri,
        2,
        text,
        json!({"source": FRUIT, "line": 2, "version": 1, "content": "", "action": "public", "public": false}),
    );
    assert_eq!(answer["result"], "landed", "{answer}");
    assert_eq!(private, "public:: false\n- a\n");
    assert_eq!(page_menu_state(&host, &token, FRUIT)["public"], false);

    // `public` needs its value, and the route needs the token and an item it knows.
    let reply = post_edit(
        &host,
        Some(&token),
        &json!({"source": FRUIT, "line": 2, "version": 2, "content": "", "action": "public"}),
    );
    assert_eq!(reply.status, 400);
    assert_eq!(page_menu_item(&host, None, "favorite").status, 403);
    assert_eq!(page_menu_item(&host, Some(&token), "erase").status, 400);
    client.shutdown();
}

/// Ask the view what renaming `Fruit` to `name` would do, or with `run`, rename it.
fn rename_page(host: &str, token: &str, name: &str, run: bool) -> Value {
    let reply = post(
        host,
        "rename",
        Some(token),
        &json!({"source": FRUIT, "name": name, "run": run}),
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

#[test]
fn the_title_says_what_a_new_name_would_do() {
    let garden = garden();
    garden.write("pages/Apple.md", "- [[Fruit]] and [[Orchard]]\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    let kind = |name: &str| rename_page(&host, &token, name, false);
    assert_eq!(kind("Fruit"), json!({"result": "landed", "kind": "same"}));
    assert_eq!(kind("Pear"), json!({"result": "landed", "kind": "rename"}));
    // Another letter case renames, as Logseq's title asks "change the page name".
    assert_eq!(kind("fruit"), json!({"result": "landed", "kind": "rename"}));
    // Another page's title, or a name only a link names, merges, as Logseq asks "merge to it?".
    assert_eq!(kind("apple"), json!({"result": "landed", "kind": "merge"}));
    assert_eq!(
        kind("Orchard"),
        json!({"result": "landed", "kind": "merge"})
    );
    let refused = kind("2026-12-31");
    assert_eq!(refused["result"], "refused", "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("journal date"),
        "{refused}"
    );

    // Nothing was sent to the editor, and the request needs the token and a body it knows.
    assert!(
        client
            .server_requests
            .iter()
            .all(|request| request["method"] != "workspace/applyEdit")
    );
    let body = json!({"source": FRUIT, "name": "Pear"});
    assert_eq!(post(&host, "rename", None, &body).status, 403);
    assert_eq!(
        post(&host, "rename", Some(&token), &json!({"source": FRUIT})).status,
        400
    );
    client.close(&uri);
    assert_eq!(kind("Pear"), json!({"result": "closed"}));
    client.shutdown();
}

/// Rename `Fruit` to `name` from the view, play Neovim applying the edit, and answer the
/// browser's answer and the edit.
fn rename_through_the_editor(
    client: &mut Client,
    host: &str,
    token: &str,
    uri: &str,
    name: &str,
) -> (Value, Value) {
    client.held.insert("workspace/applyEdit".to_owned());
    client.server_requests.clear();
    let sent = {
        let (host, token, name) = (host.to_owned(), token.to_owned(), name.to_owned());
        std::thread::spawn(move || rename_page(&host, &token, &name, true))
    };
    let edit = client.wait_for_server_request("workspace/applyEdit")["edit"].clone();
    client.apply_edit(&edit);
    client.close(uri);
    client.answer("workspace/applyEdit", json!({"applied": true}));
    (sent.join().unwrap(), edit)
}

#[test]
fn the_title_renames_the_page_through_the_editor() {
    let garden = garden();
    garden.write("pages/Apple.md", "- [[Fruit]]\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let route = settings["route"].as_str().unwrap().to_owned();

    // One edit renames the file and the links, as `textDocument/rename` plans it, and the
    // browser goes to the renamed page once the editor has applied it.
    let (answer, edit) = rename_through_the_editor(&mut client, &host, &token, &uri, "Pear");
    assert_eq!(
        answer,
        json!({"result": "landed", "route": format!("/{}", route.replace("Fruit", "Pear"))}),
        "{edit}"
    );
    assert!(!garden.path(FRUIT).exists());
    assert_eq!(garden.read("pages/Pear.md"), TEXT);
    assert_eq!(garden.read("pages/Apple.md"), "- [[Pear]]\n");
    client.shutdown();
}

#[test]
fn the_title_merges_the_page_into_another() {
    let garden = garden();
    garden.write("pages/Apple.md", "- apple\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let route = settings["route"].as_str().unwrap().to_owned();

    // The browser goes to the page the renamed page merged into.
    let (answer, _) = rename_through_the_editor(&mut client, &host, &token, &uri, "apple");
    assert_eq!(
        answer,
        json!({"result": "landed", "route": format!("/{}", route.replace("Fruit", "Apple"))})
    );
    assert!(!garden.path(FRUIT).exists());
    assert!(garden.read("pages/Apple.md").contains("first"));
    client.shutdown();
}

#[test]
fn the_title_reports_an_edit_the_editor_refused() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    client.answers.insert(
        "workspace/applyEdit".to_owned(),
        json!({"result": {"applied": false}}),
    );
    let sent = {
        let (host, token) = (host.clone(), token.clone());
        std::thread::spawn(move || rename_page(&host, &token, "Pear", true))
    };
    client.wait_for_server_request("workspace/applyEdit");
    assert_eq!(sent.join().unwrap(), json!({"result": "refused"}));
    assert!(garden.path(FRUIT).exists());
    client.shutdown();
}

/// Rename the page `page` to `name` as a plugin's `host.renamePage` does, with `Fruit` shown.
fn plugin_rename(host: &str, token: &str, page: &str, name: &str) -> Value {
    plugin_rename_from(host, token, FRUIT, page, name)
}

/// [`plugin_rename`] with the page at `source` shown.
fn plugin_rename_from(host: &str, token: &str, source: &str, page: &str, name: &str) -> Value {
    let reply = post(
        host,
        "rename",
        Some(token),
        &json!({"source": source, "page": page, "name": name, "run": true}),
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

/// Rename `page` to `name` from a plugin, play Neovim applying the edit, and answer the
/// browser's answer and the edit.
fn plugin_rename_through_the_editor(
    client: &mut Client,
    host: &str,
    token: &str,
    page: &str,
    name: &str,
) -> (Value, Value) {
    client.held.insert("workspace/applyEdit".to_owned());
    client.server_requests.clear();
    let sent = {
        let (host, token, page, name) = (
            host.to_owned(),
            token.to_owned(),
            page.to_owned(),
            name.to_owned(),
        );
        std::thread::spawn(move || plugin_rename(&host, &token, &page, &name))
    };
    let edit = client.wait_for_server_request("workspace/applyEdit")["edit"].clone();
    client.apply_edit(&edit);
    client.answer("workspace/applyEdit", json!({"applied": true}));
    (sent.join().unwrap(), edit)
}

#[test]
fn a_plugin_renames_a_page_no_buffer_holds() {
    let garden = garden();
    garden.write("pages/Apple.md", "- apple\n");
    garden.write("pages/Apple___Red.md", "- red\n");
    garden.write("pages/Orchard.md", "- [[Apple]] and [[Apple/Red]]\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // The view's Neovim renames the page, its namespace child and every link in one edit,
    // with no question, and the browser stays on the page it shows.
    let (answer, edit) =
        plugin_rename_through_the_editor(&mut client, &host, &token, "apple", "Pear");
    assert_eq!(answer, json!({"result": "landed"}), "{edit}");
    assert!(!garden.path("pages/Apple.md").exists());
    assert_eq!(garden.read("pages/Pear.md"), "- apple\n");
    assert_eq!(garden.read("pages/Pear___Red.md"), "- red\n");
    assert_eq!(
        garden.read("pages/Orchard.md"),
        "- [[Pear]] and [[Pear/Red]]\n"
    );
    client.shutdown();
}

#[test]
fn a_plugin_renames_the_page_the_view_shows() {
    let garden = garden();
    garden.write("pages/Apple.md", "- [[Fruit]]\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let route = settings["route"].as_str().unwrap().to_owned();

    // The rename takes the shown page's address away, so the browser goes to the new one.
    let (answer, _) = plugin_rename_through_the_editor(&mut client, &host, &token, "FRUIT", "Pear");
    assert_eq!(
        answer,
        json!({"result": "landed", "route": format!("/{}", route.replace("Fruit", "Pear"))})
    );
    assert_eq!(garden.read("pages/Pear.md"), TEXT);
    assert_eq!(garden.read("pages/Apple.md"), "- [[Pear]]\n");
    client.shutdown();
}

#[test]
fn a_plugin_renaming_a_namespace_parent_follows_the_shown_child() {
    let garden = garden();
    let child = "pages/Tree___Fruit.md";
    garden.write(child, TEXT);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(child);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let route = settings["route"].as_str().unwrap().to_owned();

    // The parent has no file, and its child, which the view shows, gets a new file name, so
    // the browser goes to the child's new address.
    client.held.insert("workspace/applyEdit".to_owned());
    let sent = {
        let (host, token) = (host.clone(), token.clone());
        std::thread::spawn(move || plugin_rename_from(&host, &token, child, "tree", "Plant"))
    };
    let edit = client.wait_for_server_request("workspace/applyEdit")["edit"].clone();
    client.apply_edit(&edit);
    client.answer("workspace/applyEdit", json!({"applied": true}));
    let answer = sent.join().unwrap();
    assert_eq!(garden.read("pages/Plant___Fruit.md"), TEXT);
    let to = answer["route"].as_str().unwrap_or_default();
    assert!(
        to.contains("Plant") && to != format!("/{route}"),
        "{answer} from {route}"
    );
    client.shutdown();
}

#[test]
fn a_plugin_renames_a_page_only_links_name() {
    let garden = garden();
    garden.write("pages/Orchard.md", "- [[Apple]] #apple\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    let (answer, _) = plugin_rename_through_the_editor(&mut client, &host, &token, "Apple", "Pear");
    assert_eq!(answer, json!({"result": "landed"}));
    assert_eq!(garden.read("pages/Orchard.md"), "- [[Pear]] #Pear\n");
    assert!(!garden.path("pages/Pear.md").exists());
    client.shutdown();
}

#[test]
fn a_plugin_renames_a_page_logseq_makes_by_its_references() {
    let garden = garden();
    garden.write("pages/Orchard.md", "- TODO pick [[TODO]]\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let (answer, edit) =
        plugin_rename_through_the_editor(&mut client, &host, &token, "todo", "Chore");
    // The link changes as `textDocument/rename` plans it, and the task marker stays.
    assert_eq!(answer, json!({"result": "landed"}), "{edit}");
    assert_eq!(garden.read("pages/Orchard.md"), "- TODO pick [[Chore]]\n");
    client.shutdown();
}

#[test]
fn a_plugin_merges_a_page_into_another() {
    let garden = garden();
    garden.write("pages/Apple.md", "- apple\n");
    garden.write("pages/Pear.md", "- pear\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // Logseq merges with no question, and so does the plugin's rename.
    let (answer, _) = plugin_rename_through_the_editor(&mut client, &host, &token, "Apple", "pear");
    assert_eq!(answer, json!({"result": "landed"}));
    assert!(!garden.path("pages/Apple.md").exists());
    let pear = garden.read("pages/Pear.md");
    assert!(pear.contains("pear") && pear.contains("apple"), "{pear}");
    client.shutdown();
}

#[test]
fn a_plugin_s_rename_is_refused_without_asking_the_editor() {
    let garden = garden();
    garden.write("pages/Apple.md", "alias:: Pomme\n\n- apple\n");
    garden.write("pages/Secret.md", "- secret\n");
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :hidden [\"pages/Secret.md\"]}\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    client.server_requests.clear();

    let refused = |page: &str, name: &str, reason: &str| {
        let answer = plugin_rename(&host, &token, page, name);
        assert_eq!(answer["result"], "refused", "{answer}");
        let message = answer["message"].as_str().unwrap();
        assert!(message.contains(reason), "{answer}");
    };
    // A name no page has, an alias, an empty name and a journal date.
    refused("Banana", "Pear", "no page");
    refused("Pomme", "Pear", "alias");
    refused("Apple", "  ", "empty");
    refused("Apple", "2026-12-31", "journal date");
    // A page `:hidden` hides finds no page, as `host.getPage` finds none.
    refused("Secret", "Pear", "no page");
    // The same name changes nothing.
    assert_eq!(
        plugin_rename(&host, &token, "apple", "Apple"),
        json!({"result": "same"})
    );
    assert!(apply_edits(&client).is_empty());
    client.shutdown();
}

#[test]
fn more_deletes_the_page_through_the_editor() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // Delete page asks the editor that holds the page to delete it, as the plugin's `\D`
    // does after its question, so the buffer closes with the file.
    client.server_requests.clear();
    let reply = page_menu_item(&host, Some(&token), "delete");
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer, json!({"result": "landed"}));
    let params = client.wait_for_server_request("lsg/deletePage");
    assert_eq!(params, json!({"textDocument": {"uri": uri}}));
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.deletePage", "arguments": [params]}),
    );
    assert!(!garden.path(FRUIT).exists());
    client.close(&uri);

    // With no editor holding the page, the view says so and asks no editor. `didClose`
    // travels on the editor's connection and the menu item on the view's, so the server
    // can see the item before the close; ask again until the close has landed.
    client.wait_until("the server sees the page closed", |client| {
        client.server_requests.clear();
        let reply = page_menu_item(&host, Some(&token), "delete");
        let answer: Value = serde_json::from_str(&reply.body).unwrap();
        (answer["result"] == "closed").then_some(())
    });
    client.shutdown();
}

#[test]
fn more_opens_the_page_s_file_or_folder_through_the_editor() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    for (item, opened) in [
        ("open-file", uri.clone()),
        ("open-folder", garden.uri("pages")),
    ] {
        client.server_requests.clear();
        let reply = page_menu_item(&host, Some(&token), item);
        let answer: Value = serde_json::from_str(&reply.body).unwrap();
        assert_eq!(answer["result"], "landed", "{answer}");
        let params = client.wait_for_server_request("window/showDocument");
        assert_eq!(params["uri"], opened.trim_end_matches('/'), "{params}");
        assert_eq!(params["external"], true, "{params}");
    }
    client.shutdown();

    // An editor that shows no documents gets no request, and the view says why.
    let mut client = Client::start(
        &garden,
        Options {
            show_document: false,
            ..Options::default()
        },
    );
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let reply = page_menu_item(&host, Some(&token), "open-file");
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(answer["result"], "no-open", "{answer}");
    client.shutdown();
}

/// The answer of `/_lsg/live/page` for `name`, with the blocks when `blocks`, as the page at
/// `source` asks for it.
fn page_answer(host: &str, token: &str, name: &str, blocks: bool, source: &str) -> Value {
    let name: String = name
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    let blocks = if blocks { "&blocks=1" } else { "" };
    let reply = exchange(
        host,
        &format!(
            "GET /_lsg/live/page?name={name}{blocks}&source={source} HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

#[test]
fn a_plugin_reads_another_page_as_logseq_finds_it() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :hidden [\"pages/drafts\"]}\n",
    );
    let alpha = "status:: active\nalias:: PA\n\n- Tasks\n\t- TODO Write the plan\n\t  id:: 6512A0F4-0000-4000-8000-000000000009\n\t- DONE Pick a name\n\t  due_date:: [[Jan 2nd, 2027]]\n";
    garden.write("pages/Project Alpha.md", alpha);
    garden.write(
        "pages/Project___Beta.md",
        "- [[Someday]] #reading\n- type:: [[Book]]\n- status:: done\n",
    );
    garden.write("pages/Private.md", "public:: false\n\n- secret\n");
    garden.write("pages/drafts/Draft.md", "- hidden\n");
    garden.write("pages/Visible.md", "- shown\n");
    garden.write("journals/2026_12_31.md", "- [[Jan 2nd, 2027]]\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let page = |name: &str| page_answer(&host, &token, name, false, FRUIT)["page"].clone();

    // A page with a file, in any letter case.
    let found = page("PROJECT ALPHA");
    assert_eq!(found["name"], "project alpha", "{found}");
    assert_eq!(found["originalName"], "Project Alpha");
    assert_eq!(found["journal?"], false);
    assert_eq!(
        found["properties"],
        json!({ "status": "active", "alias": "PA" })
    );
    assert_eq!(found["alias"], json!([{ "name": "pa" }]));
    assert_eq!(found["file"], json!({ "path": "pages/Project Alpha.md" }));

    // An alias is a page of its own that lists the page naming it.
    let alias = page("pa");
    assert_eq!(alias["name"], "pa", "{alias}");
    assert_eq!(alias["originalName"], "PA");
    assert_eq!(alias["file"], Value::Null);
    assert_eq!(alias["alias"], json!([{ "name": "project alpha" }]));

    // Pages with no file: a link, a tag, a property value, a namespace parent, a property
    // key and a page Logseq creates in every graph.
    for name in ["someday", "reading", "book", "project", "status", "todo"] {
        let found = page(name);
        assert_eq!(found["name"], name, "{name}: {found}");
        assert_eq!(found["file"], Value::Null, "{name}: {found}");
    }
    assert_eq!(page("someday")["originalName"], "Someday");
    assert_eq!(page("todo")["originalName"], "TODO");

    // A journal with a file and one that only a link names.
    let journal = page("Dec 31st, 2026");
    assert_eq!(journal["journal?"], true, "{journal}");
    assert_eq!(journal["journalDay"], 20_261_231);
    assert_eq!(journal["file"], json!({ "path": "journals/2026_12_31.md" }));
    let linked = page("jan 2nd, 2027");
    assert_eq!(linked["journal?"], true, "{linked}");
    assert_eq!(linked["journalDay"], 20_270_102);
    assert_eq!(linked["originalName"], "Jan 2nd, 2027");
    assert_eq!(linked["file"], Value::Null);
    // A date spelled in another format names no page; Logseq names the journal by its title.
    assert_eq!(page("2026-12-31"), Value::Null);

    // `public:: false` hides a page from publishing, not from the editor; `:hidden` leaves a
    // folder out of the graph.
    assert_eq!(
        page("private")["file"],
        json!({ "path": "pages/Private.md" })
    );
    assert_eq!(page("draft"), Value::Null);
    assert_eq!(
        page("visible")["file"],
        json!({ "path": "pages/Visible.md" })
    );
    // Logseq keeps a space at either end of a name, so such a name finds no page.
    assert_eq!(page(" Project Alpha"), Value::Null);
    assert_eq!(page("nothing names this"), Value::Null);
    assert_eq!(page("6512a0f4-0000-4000-8000-000000000009"), Value::Null);

    // The tree of another page carries no lines.
    let answer = page_answer(&host, &token, "project alpha", true, FRUIT);
    let blocks = answer["blocks"].as_array().unwrap();
    assert_eq!(blocks[0]["preBlock?"], true, "{answer}");
    assert_eq!(blocks[1]["content"], "Tasks");
    let tasks = blocks[1]["children"].as_array().unwrap();
    assert_eq!(
        tasks[0]["content"],
        "TODO Write the plan\nid:: 6512A0F4-0000-4000-8000-000000000009"
    );
    assert_eq!(tasks[0]["uuid"], "6512a0f4-0000-4000-8000-000000000009");
    assert_eq!(
        tasks[0]["block"],
        json!({ "uuid": "6512a0f4-0000-4000-8000-000000000009", "line": null, "version": null })
    );
    assert_eq!(
        tasks[1]["properties"],
        json!({ "dueDate": "[[Jan 2nd, 2027]]" })
    );
    assert_eq!(
        page_answer(&host, &token, "pa", true, FRUIT)["blocks"],
        json!([])
    );
    assert_eq!(
        page_answer(&host, &token, "someday", true, FRUIT)["blocks"],
        json!([])
    );
    assert_eq!(
        page_answer(&host, &token, "nothing names this", true, FRUIT)["blocks"],
        Value::Null
    );

    // Unsaved text in Neovim counts.
    let alpha_uri = garden.uri("pages/Project Alpha.md");
    client.open(
        &alpha_uri,
        &alpha.replace("status:: active", "status:: paused"),
    );
    // The server reads its messages in order, so once it answers a request it has the
    // opened text, and the HTTP read below cannot race the notification.
    client.request("workspace/symbol", json!({"query": ""}));
    assert_eq!(page("project alpha")["properties"]["status"], "paused");

    // The open page's blocks carry names `host.text` and `host.edit` accept.
    let answer = page_answer(&host, &token, "fruit", true, FRUIT);
    let second = &answer["blocks"][1];
    assert_eq!(
        second["block"],
        json!({ "uuid": null, "line": 3, "version": 1 }),
        "{answer}"
    );
    let block = exchange(
        &host,
        &format!(
            "GET /_lsg/live/block?source={FRUIT}&line=3&version=1 HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    let text: Value = serde_json::from_str(&block.body).unwrap();
    assert_eq!(text["text"], second["content"]);
    client.shutdown();
}

/// The pages `/_lsg/live/namespace` lists below `name`, as a tree when `tree`.
fn namespace_answer(host: &str, token: &str, name: &str, tree: bool) -> Value {
    let name: String = name
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    let tree = if tree { "&tree=1" } else { "" };
    let reply = exchange(
        host,
        &format!(
            "GET /_lsg/live/namespace?name={name}{tree} HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str::<Value>(&reply.body).unwrap()["pages"].clone()
}

/// The `name` of each page in a list.
fn names(pages: &Value) -> Vec<String> {
    pages
        .as_array()
        .unwrap_or_else(|| panic!("a list: {pages}"))
        .iter()
        .map(|page| page["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_plugin_lists_the_pages_in_a_namespace_as_logseq_does() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :hidden [\"pages/drafts\"]}\n",
    );
    let dune_text = "rating:: 5\n\n- spice\n";
    garden.write("pages/Books___Fiction___Dune.md", dune_text);
    garden.write("pages/Books___Fiction.md", "- novels\n");
    garden.write("pages/Books___Secret.md", "public:: false\n\n- hush\n");
    garden.write("pages/drafts/Books___Draft.md", "- not yet\n");
    garden.write(
        "pages/Reading.md",
        "- [[Books/Dune Messiah]]\n- #[[Books/Emma]]\n- read:: [[Books/Ulysses]]\n",
    );
    garden.write("journals/2026_12_31.md", "- a day\n");
    garden.write("pages/Films___Noir___Laura.md", "- 1944\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let flat = |name: &str| namespace_answer(&host, &token, name, false);

    // Every level, each page before the pages below it, whether a file, a link, a tag or a
    // property value names it; `public:: false` hides nothing here, and `:hidden` leaves
    // its folder out. `Books` has no file: it is a namespace parent.
    let pages = flat("BOOKS");
    assert_eq!(
        names(&pages),
        [
            "books/dune messiah",
            "books/emma",
            "books/fiction",
            "books/fiction/dune",
            "books/secret",
            "books/ulysses",
        ],
        "{pages}"
    );
    let dune = &pages[3];
    assert_eq!(dune["originalName"], "Books/Fiction/Dune", "{dune}");
    assert_eq!(dune["properties"], json!({ "rating": "5" }));
    assert_eq!(
        dune["file"],
        json!({ "path": "pages/Books___Fiction___Dune.md" })
    );
    assert_eq!(dune["namespace"], json!({ "name": "books/fiction" }));
    assert_eq!(pages[2]["namespace"], json!({ "name": "books" }));
    assert_eq!(pages[0]["originalName"], "Books/Dune Messiah");
    assert_eq!(pages[1]["originalName"], "Books/Emma");
    assert_eq!(pages[5]["originalName"], "Books/Ulysses");
    for link in [&pages[0], &pages[1], &pages[5]] {
        assert_eq!(link["file"], Value::Null, "{link}");
    }
    assert_eq!(
        pages[4]["file"],
        json!({ "path": "pages/Books___Secret.md" })
    );

    // The same pages as a tree.
    let tree = namespace_answer(&host, &token, "books", true);
    assert_eq!(
        names(&tree),
        [
            "books/dune messiah",
            "books/emma",
            "books/fiction",
            "books/secret",
            "books/ulysses"
        ],
        "{tree}"
    );
    assert_eq!(names(&tree[2]["children"]), ["books/fiction/dune"]);
    assert_eq!(tree[2]["children"][0]["children"], json!([]));
    assert_eq!(tree[0]["children"], json!([]));

    // A namespace parent with no file lists what is below it, and is listed itself.
    assert_eq!(names(&flat("books/fiction")), ["books/fiction/dune"]);
    let films = flat("films");
    assert_eq!(names(&films), ["films/noir", "films/noir/laura"], "{films}");
    assert_eq!(films[0]["file"], Value::Null, "{films}");
    assert_eq!(films[0]["originalName"], "Films/Noir");
    assert_eq!(films[0]["namespace"], json!({ "name": "films" }));

    // A page with nothing below it, a name no page has, a journal and a name with a space at
    // either end each list nothing.
    for name in [
        "Books/Fiction/Dune",
        "Nowhere",
        "Dec 31st, 2026",
        " Books",
        "",
    ] {
        assert_eq!(flat(name), json!([]), "{name:?}");
        assert_eq!(
            namespace_answer(&host, &token, name, true),
            json!([]),
            "{name:?}"
        );
    }

    // Unsaved text in Neovim counts.
    client.open(
        &garden.uri("pages/Books___Fiction___Dune.md"),
        &dune_text.replace("rating:: 5", "rating:: 4"),
    );
    client.request("workspace/symbol", json!({"query": ""}));
    assert_eq!(flat("books")[3]["properties"]["rating"], "4");
    client.shutdown();
}

#[test]
fn listing_a_namespace_needs_the_token() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, _) = open_view(&mut client, &uri);
    let reply = get(&host, "/_lsg/live/namespace?name=fruit");
    assert_eq!(reply.status, 403, "{}", reply.body);
    client.shutdown();
}

/// The answer of `/_lsg/live/block-tree` for the query, such as `uuid=…`.
fn block_tree(host: &str, token: &str, query: &str) -> Value {
    let reply = exchange(
        host,
        &format!(
            "GET /_lsg/live/block-tree?{query}&source={FRUIT} HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(reply.status, 200, "{query}: {}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

#[test]
fn a_plugin_reads_a_block_by_its_uuid_and_the_blocks_beside_it() {
    let garden = garden();
    let alpha = "- Tasks\n\t- Intro\n\t- TODO Write the plan\n\t  id:: 6512A0F4-0000-4000-8000-000000000009\n\t  status:: active\n\t\t- child\n";
    garden.write("pages/Project Alpha.md", alpha);
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // A block on another page, in any letter case, with its page and its neighbors.
    let answer = block_tree(&host, &token, "uuid=6512A0F4-0000-4000-8000-000000000009");
    let block = &answer["block"];
    assert_eq!(
        block["content"],
        "TODO Write the plan\nid:: 6512A0F4-0000-4000-8000-000000000009\nstatus:: active",
        "{answer}"
    );
    assert_eq!(block["uuid"], "6512a0f4-0000-4000-8000-000000000009");
    assert_eq!(
        block["properties"],
        json!({ "id": "6512A0F4-0000-4000-8000-000000000009", "status": "active" })
    );
    assert_eq!(
        block["page"],
        json!({ "name": "project alpha", "originalName": "Project Alpha" })
    );
    assert_eq!(
        block["block"],
        json!({ "uuid": "6512a0f4-0000-4000-8000-000000000009", "line": null, "version": null })
    );
    assert_eq!(block["children"][0]["content"], "child");
    assert_eq!(answer["previous"]["content"], "Intro");
    assert_eq!(answer["previous"]["page"]["name"], "project alpha");
    assert_eq!(answer["next"], Value::Null);

    // A uuid no block has finds nothing.
    let missing = block_tree(&host, &token, "uuid=6512a0f4-0000-4000-8000-00000000000a");
    assert_eq!(
        missing,
        json!({ "block": null, "previous": null, "next": null })
    );

    // Unsaved text in Neovim counts.
    let alpha_uri = garden.uri("pages/Project Alpha.md");
    client.open(
        &alpha_uri,
        &alpha.replace("status:: active", "status:: paused"),
    );
    client.request("workspace/symbol", json!({"query": ""}));
    let answer = block_tree(&host, &token, "uuid=6512a0f4-0000-4000-8000-000000000009");
    assert_eq!(
        answer["block"]["properties"]["status"], "paused",
        "{answer}"
    );

    // A name on the shown page carries its line, and so do its neighbors.
    let answer = block_tree(&host, &token, "line=3&version=1");
    assert_eq!(answer["block"]["content"], "second\ncontinued", "{answer}");
    assert_eq!(
        answer["block"]["block"],
        json!({ "uuid": null, "line": 3, "version": 1 })
    );
    assert_eq!(answer["block"]["page"]["name"], "fruit");
    assert_eq!(answer["previous"]["block"]["line"], 1);
    assert_eq!(answer["next"]["block"]["line"], 5);
    // The first child has no block before it.
    let answer = block_tree(&host, &token, "line=2&version=1");
    assert_eq!(answer["block"]["content"], "child", "{answer}");
    assert_eq!(answer["previous"], Value::Null);
    assert_eq!(answer["next"], Value::Null);

    // The route needs the token.
    let reply = get(
        &host,
        "/_lsg/live/block-tree?uuid=6512a0f4-0000-4000-8000-000000000009",
    );
    assert_eq!(reply.status, 403, "{}", reply.body);
    client.shutdown();
}

#[test]
fn reading_a_page_needs_the_token() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, _) = open_view(&mut client, &uri);
    let reply = get(&host, "/_lsg/live/page?name=fruit");
    assert_eq!(reply.status, 403, "{}", reply.body);
    client.shutdown();
}

/// The address `/_lsg/live/address` answers for the query, such as `name=fruit`.
fn address(host: &str, token: &str, query: &str) -> Value {
    let reply = exchange(
        host,
        &format!(
            "GET /_lsg/live/address?{query} HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(reply.status, 200, "{query}: {}", reply.body);
    serde_json::from_str::<Value>(&reply.body).unwrap()["route"].clone()
}

#[test]
fn a_plugin_opens_a_page_where_a_link_to_it_leads() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :hidden [\"pages/drafts\" \"pages/Secret.md\"]}\n",
    );
    garden.write(
        "pages/Project Alpha.md",
        "alias:: PA\n\n- Tasks\n\t- TODO Write the plan\n\t  id:: 6512A0F4-0000-4000-8000-000000000009\n",
    );
    garden.write(
        "pages/Project___Beta.md",
        "- [[Someday]] #reading [[PA]]\n- type:: [[Book]]\n",
    );
    garden.write("pages/Private.md", "public:: false\n\n- secret\n");
    garden.write("pages/drafts/Draft.md", "- hidden\n");
    garden.write("pages/Secret.md", "- hidden\n");
    garden.write("journals/2026_12_31.md", "- [[Jan 2nd, 2027]]\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let route = |query: &str| address(&host, &token, query);
    // Each address is a page the live view serves.
    let serves = |route: &Value| {
        let path = route
            .as_str()
            .unwrap_or_else(|| panic!("no route: {route}"));
        let reply = get(&host, path);
        assert_eq!(reply.status, 200, "{path}: {}", reply.body);
        reply.body
    };

    // A page with a file, in any letter case, and its alias, which leads where a link to it
    // leads: the page that lists it.
    let alpha = route("name=project%20alpha");
    assert!(serves(&alpha).contains("Write the plan"));
    assert_eq!(route("name=PROJECT%20ALPHA"), alpha);
    assert_eq!(route("name=pa"), alpha);
    // A block's uuid, in any letter case, gives the page that holds it.
    assert_eq!(route("uuid=6512A0F4-0000-4000-8000-000000000009"), alpha);
    assert_eq!(route("uuid=6512a0f4-0000-4000-8000-000000000009"), alpha);

    // Pages with no file that the live view draws: a link, a tag, a property value and a
    // namespace parent.
    for name in ["someday", "reading", "book", "project"] {
        let body = serves(&route(&format!("name={name}")));
        assert!(body.to_lowercase().contains(name), "{name}");
    }
    // `public:: false` hides a page from publishing, not from the live view.
    assert!(serves(&route("name=private")).contains("secret"));

    // A journal with a file, one only a link names, and a day nothing names, which Logseq
    // shows as an empty journal.
    assert!(serves(&route("name=Dec%2031st,%202026")).contains("Jan 2nd, 2027"));
    serves(&route("name=jan%202nd,%202027"));
    let empty_journal = serves(&route("name=Dec%2030th,%202026"));
    assert!(empty_journal.contains("Dec 30th, 2026"), "{empty_journal}");
    assert!(empty_journal.contains("lsg-empty-page"), "{empty_journal}");

    // A name no page has goes to an empty page titled as given, as Logseq's page view adds
    // the page and shows it empty: a date spelled in another format, a page `:hidden` keeps
    // out of the index, a page Logseq creates in every graph, titled as Logseq spells it, and
    // any other name. The same
    // name in another letter case goes to the same page.
    for (query, title) in [
        ("name=2026-12-31", "2026-12-31"),
        ("name=draft", "draft"),
        ("name=todo", "TODO"),
        ("name=Nothing%20names%20this", "Nothing names this"),
    ] {
        let body = serves(&route(query));
        assert!(
            body.contains(&format!("<h1>{title}</h1>")),
            "{query}: {body}"
        );
        assert!(body.contains("lsg-empty-page"), "{query}: {body}");
    }
    assert_eq!(
        route("name=nothing%20NAMES%20this"),
        route("name=Nothing%20names%20this")
    );
    // A name whose file is at the path a link to it opens, but that `:hidden` keeps out of
    // the index, finds nothing, so no empty page stands in for the file.
    assert_eq!(route("name=Secret"), Value::Null);
    // A uuid no block has finds nothing.
    assert_eq!(
        route("uuid=6512a0f4-0000-4000-8000-000000000010"),
        Value::Null
    );

    // A property key's page, which the live view draws.
    serves(&route("name=type"));
    // The address needs the token.
    let reply = get(&host, "/_lsg/live/address?name=fruit");
    assert_eq!(reply.status, 403, "{}", reply.body);
    client.shutdown();
}

#[test]
fn an_empty_page_takes_its_first_block_once_neovim_holds_its_file() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();

    // A plugin's `host.openPage("Quince")`, a name no page has: the page is empty, and
    // its block takes no edit while no buffer holds the file.
    let quince = address(&host, &token, "name=Quince")
        .as_str()
        .expect("a route")
        .to_owned();
    let page = get(&host, &quince);
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(page.body.contains("<h1>Quince</h1>"), "{}", page.body);
    assert!(page.body.contains("lsg-empty-page"), "{}", page.body);
    assert_eq!(self::settings(&page.body)["source"], Value::Null);

    // The browser goes there as a click does, and Neovim opens the file a link to the page
    // opens, unwritten.
    assert_eq!(visit(&host, Some(&token), &quince).status, 204);
    settled(&host, &token, &mut client);
    let file = garden.uri("pages/Quince.md");
    assert_eq!(shown(&client), std::slice::from_ref(&file));
    assert!(!garden.path("pages/Quince.md").exists());
    client.open(&file, "");

    // With the buffer open, the empty block takes the first line of the file.
    let deadline = std::time::Instant::now() + client::TIMEOUT;
    let page = loop {
        let page = get(&host, &quince);
        if self::settings(&page.body)["source"].is_string() {
            break page;
        }
        assert!(std::time::Instant::now() < deadline, "{}", page.body);
        std::thread::sleep(Duration::from_millis(100));
    };
    let shown_settings = self::settings(&page.body);
    assert_eq!(shown_settings["source"], "pages/Quince.md");
    assert!(
        page.body
            .contains("<li data-lsg-line=\"1\" class=\"lsg-empty-page\">"),
        "{}",
        page.body
    );
    let version = shown_settings["version"].as_i64().expect("a version");
    let serial = shown_settings["serial"].as_u64().unwrap();
    let page_updates = updates(&host, quince.trim_start_matches('/'), serial);

    // Typing in the block writes the buffer, as Logseq writes the page's file.
    let edit =
        json!({"source": "pages/Quince.md", "line": 1, "version": version, "content": "ripe"});
    let sent = {
        let host = host.clone();
        let token = token.clone();
        std::thread::spawn(move || post_edit(&host, Some(&token), &edit))
    };
    let request = client.wait_for_server_request("workspace/applyEdit");
    let change = &request["edit"]["documentChanges"][0]["edits"][0];
    let new_text = change["newText"].as_str().unwrap();
    assert_eq!(new_text, "- ripe", "{request}");
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": file, "version": 2},
            "contentChanges": [{"range": change["range"], "text": new_text}],
        }),
    );
    let result: Value = serde_json::from_str(&sent.join().unwrap().body).unwrap();
    assert_eq!(result["result"], "landed", "{result}");

    // Until the save, the page says where the text went.
    let update = loop {
        let update = next(&page_updates);
        if update.get("wait").is_some_and(Value::is_string) {
            break update;
        }
    };
    assert!(
        update["wait"].as_str().unwrap().contains("save"),
        "{update}"
    );

    // Once saved, the file's page takes the empty page's address.
    garden.write("pages/Quince.md", "- ripe\n");
    client.files_changed(&[(&file, 1)]);
    let deadline = std::time::Instant::now() + client::TIMEOUT;
    loop {
        let page = get(&host, &quince);
        if page.body.contains("ripe") {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{}", page.body);
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(route_of(&host, &garden, "pages/Quince.md"), quince);
    client.shutdown();
}

#[test]
fn today_s_journal_is_a_page_before_anything_names_it() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :journal/page-title-format \"yyyy-MM-dd\"}\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let today = std::process::Command::new("date")
        .arg("+%Y-%m-%d")
        .output()
        .unwrap();
    let today = String::from_utf8(today.stdout).unwrap().trim().to_owned();
    let found = &page_answer(&host, &token, &today, false, FRUIT)["page"];
    assert_eq!(found["journal?"], true, "{found}");
    assert_eq!(found["file"], Value::Null);
    assert_eq!(
        page_answer(&host, &token, "1999-01-01", false, FRUIT)["page"],
        Value::Null
    );
    client.shutdown();
}

/// Start `lsg lsp` for `garden` with `home` as the home folder, where the live view keeps
/// plugin settings.
fn start_with_home(garden: &Garden, home: &std::path::Path) -> Client {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_lsg"));
    command.args(["lsp", "--alone"]).env("HOME", home);
    let mut client = Client::spawn_command(command, false);
    client
        .initialize(&garden.root, Options::default())
        .unwrap_or_else(|error| panic!("initialize failed: {error}"));
    client.notify("initialized", json!({}));
    client
}

fn get_with_token(host: &str, path: &str, token: &str) -> Reply {
    exchange(
        host,
        &format!(
            "GET {path} HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    )
}

#[test]
fn a_live_plugin_reads_writes_and_hears_its_logseq_settings_file() {
    let garden = garden();
    add_scratch_clear(&garden);
    garden.write("logseq/config.edn", LIVE_PLUGINS);
    let home = garden.root.join("home");
    let folder = home.join(".logseq/settings");
    let file = folder.join("scratch-clear.json");
    let mut client = start_with_home(&garden, &home);
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, view) = open_view(&mut client, &uri);
    let token = view["token"].as_str().unwrap().to_owned();
    let read = |path: &str| {
        let reply = get_with_token(&host, path, &token);
        assert_eq!(reply.status, 200, "{}", reply.body);
        serde_json::from_str::<Value>(&reply.body).unwrap()["settings"]["scratch-clear"].clone()
    };

    // A missing file reads as no text, and reading doesn't create it.
    let missing = read("/_lsg/live/settings?ids=scratch-clear");
    assert_eq!(missing, json!({ "text": null, "tag": "none" }));
    assert!(!file.exists());

    // A write over the tag read lands, with the browser's text as it is.
    let text = "{\n  \"tag\": \"board\"\n}";
    let body = json!({ "id": "scratch-clear", "tag": "none", "text": text });
    let saved: Value =
        serde_json::from_str(&post(&host, "settings", Some(&token), &body).body).unwrap();
    assert_eq!(saved["result"], "saved");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);

    // A write over the older tag doesn't, and answers with the file.
    let late: Value =
        serde_json::from_str(&post(&host, "settings", Some(&token), &body).body).unwrap();
    assert_eq!(late["result"], "changed");
    assert_eq!(late["text"], text);

    // A browser that waits hears a change another program makes.
    let tag = saved["tag"].as_str().unwrap().to_owned();
    let waiting = {
        let (host, token) = (host.clone(), token.clone());
        std::thread::spawn(move || {
            get_with_token(
                &host,
                &format!("/_lsg/live/settings?ids=scratch-clear&tags={tag}"),
                &token,
            )
        })
    };
    std::fs::write(&file, "{\"tag\": \"projects\"}").unwrap();
    let heard: Value = serde_json::from_str(&waiting.join().unwrap().body).unwrap();
    assert_eq!(
        heard["settings"]["scratch-clear"]["text"],
        "{\"tag\": \"projects\"}"
    );

    // A plugin the garden doesn't list gets no settings, and can't write any; a request
    // without the token is refused.
    let unlisted = get_with_token(&host, "/_lsg/live/settings?ids=other", &token);
    assert_eq!(unlisted.status, 200);
    assert_eq!(
        serde_json::from_str::<Value>(&unlisted.body).unwrap(),
        json!({ "settings": {} })
    );
    assert_eq!(
        get(&host, "/_lsg/live/settings?ids=scratch-clear").status,
        403
    );
    let other = json!({ "id": "other", "tag": "none", "text": "{}" });
    assert_eq!(post(&host, "settings", Some(&token), &other).status, 403);
    assert!(!folder.join("other.json").exists());
    client.shutdown();
}

/// Press a journal key, `next`, `previous` or `tomorrow`, on the page at `route`, and answer
/// with the route the view sends the browser to.
fn journal_key(host: &str, token: &str, route: &str, step: &str) -> Value {
    let reply = post(
        host,
        "journal",
        Some(token),
        &json!({ "route": route, "step": step }),
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str::<Value>(&reply.body).unwrap()["route"].clone()
}

/// The journal file `lsg.openJournal` opens for `day`, such as `tomorrow`.
fn journal_uri(client: &mut Client, day: &str) -> String {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.openJournal", "arguments": [day]}),
    );
    answer["uri"].as_str().unwrap().to_owned()
}

#[test]
fn journal_keys_open_the_next_previous_and_tomorrows_journal() {
    let garden = garden();
    garden.write("journals/2026_12_30.md", "- walked\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let yesterday = journal_uri(&mut client, "yesterday");
    let tomorrow = journal_uri(&mut client, "tomorrow");
    let (host, _, settings) = open_view(&mut client, &uri);
    assert_eq!(settings["journals"], true, "{settings}");
    let token = settings["token"].as_str().unwrap().to_owned();
    let fruit = format!("/{}", settings["route"].as_str().unwrap());
    let walked = route_of(&host, &garden, "journals/2026_12_30.md");
    client.server_requests.clear();

    // Another site can't move Neovim.
    let body = json!({ "route": walked, "step": "next" });
    assert_eq!(post(&host, "journal", None, &body).status, 403);
    assert_eq!(post(&host, "journal", Some("wrong"), &body).status, 403);

    // The next day has no file: Neovim opens it unwritten, and the browser gets an empty page.
    let empty = journal_key(&host, &token, &walked, "next");
    let empty = empty.as_str().unwrap().to_owned();
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client), [garden.uri("journals/2026_12_31.md")]);
    assert!(!garden.path("journals/2026_12_31.md").exists());
    let page = get(&host, &empty);
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(page.body.contains("Dec 31st, 2026"), "{}", page.body);
    assert!(page.body.contains("data-lsg-live"), "{}", page.body);

    // The empty page is a journal too, so `g p` from it returns to the day before.
    assert_eq!(
        journal_key(&host, &token, &empty, "previous"),
        json!(walked)
    );
    assert!(journal_key(&host, &token, &walked, "previous").is_string());

    // A page that is no journal counts from today.
    settled(&host, &token, &mut client);
    client.server_requests.clear();
    journal_key(&host, &token, &fruit, "previous");
    journal_key(&host, &token, &fruit, "tomorrow");
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client), [yesterday, tomorrow.clone()]);

    // With following off, only the browser moves.
    client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveCursor", "arguments": []}),
    );
    settled(&host, &token, &mut client);
    client.server_requests.clear();
    assert!(journal_key(&host, &token, &walked, "next").is_string());
    settled(&host, &token, &mut client);
    assert!(shown(&client).is_empty(), "{:?}", shown(&client));

    // Saving another page keeps the empty journal, which still counts as its day.
    garden.write("pages/Pear.md", "- ripe\n");
    client.files_changed(&[(&garden.uri("pages/Pear.md"), 1)]);
    let pear = garden.path("pages/Pear.md");
    let deadline = std::time::Instant::now() + client::TIMEOUT;
    while get(
        &host,
        &format!("/_lsg/open?file={}", pear.to_string_lossy()),
    )
    .status
        != 302
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the garden was not prepared again"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    let page = get(&host, &empty);
    assert_eq!(page.status, 200, "{}", page.body);
    assert_eq!(
        journal_key(&host, &token, &empty, "previous"),
        json!(walked)
    );

    // Once saved, the journal's page takes the empty page's address.
    garden.write("journals/2026_12_31.md", "- rested\n");
    client.files_changed(&[(&garden.uri("journals/2026_12_31.md"), 1)]);
    let deadline = std::time::Instant::now() + client::TIMEOUT;
    loop {
        let page = get(&host, &empty);
        if page.body.contains("rested") {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{}", page.body);
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(route_of(&host, &garden, "journals/2026_12_31.md"), empty);
    client.shutdown();
}

#[test]
fn journal_keys_do_nothing_with_journals_off() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :feature/enable-journals? false}\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    assert_eq!(settings["journals"], false, "{settings}");
    let token = settings["token"].as_str().unwrap().to_owned();
    let fruit = format!("/{}", settings["route"].as_str().unwrap());
    client.server_requests.clear();
    assert_eq!(journal_key(&host, &token, &fruit, "next"), Value::Null);
    settled(&host, &token, &mut client);
    assert!(shown(&client).is_empty(), "{:?}", shown(&client));
    client.shutdown();
}

/// The answer of `/_lsg/live/create-page` for a plugin's `host.createPage` call.
fn create_page(host: &str, token: &str, body: &Value) -> Value {
    create_page_text(host, token, &body.to_string())
}

/// The answer of `/_lsg/live/create-page` for a call whose body is `body` as written.
fn create_page_text(host: &str, token: &str, body: &str) -> Value {
    let reply = exchange(
        host,
        &format!(
            "POST /_lsg/live/create-page HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

#[test]
fn a_plugin_makes_a_page_as_logseq_creates_it() {
    let garden = garden();
    garden.write("pages/Apple.md", "alias:: Pomme\n\n- red\n");
    garden.write("pages/Wishes.md", "- [[Wish]]\n");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    settled(&host, &token, &mut client);
    client.server_requests.clear();

    // Another site can't make a page.
    let body = json!({ "name": "Book", "properties": { "author": "Ann" } });
    assert_eq!(post(&host, "create-page", None, &body).status, 403);
    assert!(!garden.path("pages/Book.md").exists());

    // A page that exists answers as it is, by any letter case or as an alias.
    let fruit = std::fs::read_to_string(garden.path(FRUIT)).unwrap();
    let answer = create_page(
        &host,
        &token,
        &json!({ "name": "FRUIT", "properties": { "a": "b" } }),
    );
    assert_eq!(answer["page"]["name"], "fruit", "{answer}");
    assert_eq!(answer["route"], Value::Null, "{answer}");
    assert_eq!(std::fs::read_to_string(garden.path(FRUIT)).unwrap(), fruit);
    let answer = create_page(&host, &token, &json!({ "name": "Pomme" }));
    assert_eq!(answer["page"]["name"], "pomme", "{answer}");
    assert_eq!(answer["page"]["file"], Value::Null, "{answer}");
    assert_eq!(
        answer["page"]["alias"],
        json!([{ "name": "apple" }]),
        "{answer}"
    );
    assert!(!garden.path("pages/Pomme.md").exists());
    // A page only a link names is found by its name as given, so nothing is written.
    let answer = create_page(
        &host,
        &token,
        &json!({ "name": "Wish", "properties": { "a": "b" } }),
    );
    assert_eq!(answer["page"]["name"], "wish", "{answer}");
    assert_eq!(answer["page"]["file"], Value::Null, "{answer}");
    assert!(!garden.path("pages/Wish.md").exists());

    // Properties give the new page Logseq's file, in the order the plugin gave them.
    let answer = create_page_text(
        &host,
        &token,
        // Written out, since `json!` would sort the keys.
        r#"{"name": "Book", "properties": {"year": 1965, "Author": "Ann", "tags": ["Reading", "[[Fiction]]", "Reading"], "bad key": {"x": 1}, "note": "a\nb", "done": false}, "redirect": false}"#,
    );
    assert_eq!(
        std::fs::read_to_string(garden.path("pages/Book.md")).unwrap(),
        "year:: 1965\nauthor:: Ann\ntags:: [[Reading]], [[Fiction]]\ndone:: false\n"
    );
    assert_eq!(answer["page"]["name"], "book", "{answer}");
    assert_eq!(answer["page"]["file"]["path"], "pages/Book.md", "{answer}");
    assert_eq!(answer["page"]["properties"]["author"], "Ann", "{answer}");
    assert_eq!(answer["route"], Value::Null, "{answer}");
    // The index has the page at once.
    let found = page_answer(&host, &token, "book", false, FRUIT);
    assert_eq!(found["page"]["file"]["path"], "pages/Book.md", "{found}");

    // In a namespace, whose parent gets no file. `createFirstBlock` adds nothing after the
    // properties, as in Logseq.
    create_page(
        &host,
        &token,
        &json!({ "name": "[[Books/Dune]]", "properties": { "author": "Herbert" }, "redirect": false, "createFirstBlock": true }),
    );
    assert_eq!(
        std::fs::read_to_string(garden.path("pages/Books___Dune.md")).unwrap(),
        "author:: Herbert\n"
    );
    assert!(!garden.path("pages/Books.md").exists());

    // A cleaned name that finds a page with a file leaves it as it is.
    let answer = create_page(
        &host,
        &token,
        &json!({ "name": "[[Fruit]]", "properties": { "a": "b" }, "redirect": false }),
    );
    assert_eq!(answer["page"]["name"], "fruit", "{answer}");
    assert_eq!(std::fs::read_to_string(garden.path(FRUIT)).unwrap(), fruit);

    // Without properties, Logseq writes no file, and answers with the page all the same.
    let answer = create_page(
        &host,
        &token,
        &json!({ "name": "#Someday", "redirect": false }),
    );
    assert_eq!(answer["page"]["name"], "someday", "{answer}");
    assert_eq!(answer["page"]["originalName"], "Someday", "{answer}");
    assert_eq!(answer["page"]["file"], Value::Null, "{answer}");
    assert!(!garden.path("pages/Someday.md").exists());

    // Another format, and a name with nothing left, make nothing.
    let answer = create_page(
        &host,
        &token,
        &json!({ "name": "Notes", "properties": { "a": "b" }, "format": "org" }),
    );
    assert_eq!(answer["page"], Value::Null, "{answer}");
    assert!(!garden.path("pages/Notes.md").exists());
    let answer = create_page(&host, &token, &json!({ "name": " [[]] " }));
    assert_eq!(answer["page"], Value::Null, "{answer}");

    // No editor was asked to show anything without redirect.
    settled(&host, &token, &mut client);
    assert!(shown(&client).is_empty(), "{:?}", shown(&client));

    // An empty buffer at the path holds it, so nothing is written under it.
    let held = garden.uri("pages/Held.md");
    client.open(&held, "");
    let answer = create_page(
        &host,
        &token,
        &json!({ "name": "Held", "properties": { "a": "b" } }),
    );
    assert!(!garden.path("pages/Held.md").exists(), "{answer}");
    assert_eq!(answer["page"], Value::Null, "{answer}");

    // Redirect, the default, opens the new page in Neovim and names its route.
    settled(&host, &token, &mut client);
    client.server_requests.clear();
    let answer = create_page(
        &host,
        &token,
        &json!({ "name": "Meeting", "properties": { "date": "today" } }),
    );
    assert!(garden.path("pages/Meeting.md").exists(), "{answer}");
    let route = answer["route"].as_str().expect("a route").to_owned();
    settled(&host, &token, &mut client);
    assert_eq!(shown(&client), [garden.uri("pages/Meeting.md")]);
    let page = get(&host, &route);
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(page.body.contains("Meeting"), "{}", page.body);

    // A page without properties opens in Neovim, and the browser goes to its empty page,
    // as Logseq shows the new page with one empty block.
    client.server_requests.clear();
    let answer = create_page(&host, &token, &json!({ "name": "Reading List" }));
    let route = answer["route"].as_str().expect("a route").to_owned();
    settled(&host, &token, &mut client);
    assert_eq!(
        shown(&client),
        [garden.uri("pages/Reading List.md")],
        "{answer}"
    );
    assert!(!garden.path("pages/Reading List.md").exists());
    let page = get(&host, &route);
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(page.body.contains("<h1>Reading List</h1>"), "{}", page.body);
    assert!(page.body.contains("lsg-empty-page"), "{}", page.body);
    client.shutdown();
}

/// What `/_lsg/live/configs` answers, for `host.getUserConfigs` and `host.getCurrentGraph`.
fn configs(host: &str, token: &str) -> Value {
    let reply = exchange(
        host,
        &format!(
            "GET /_lsg/live/configs HTTP/1.1\r\nHost: {host}\r\nX-Lsg-Live-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

#[test]
fn a_plugin_reads_the_garden_s_settings_and_graph() {
    let garden = garden();
    garden.write(
        "logseq/config.edn",
        "{:file/name-format :triple-lowbar :preferred-workflow :todo :preferred-format :Markdown\n :journal/page-title-format \"yyyy-MM-dd\" :start-of-week 0\n :feature/enable-flashcards? false :ui/show-brackets? false}\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, _, settings) = open_view(&mut client, &uri);
    let token = settings["token"].as_str().unwrap().to_owned();
    let folder = garden.root.to_string_lossy().into_owned();
    let url = format!("logseq_local_{folder}");
    let name = garden
        .root
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();

    let answer = configs(&host, &token);
    assert_eq!(
        answer["configs"],
        json!({
            "preferredFormat": "markdown",
            "preferredWorkflow": "todo",
            "preferredTodo": "TODO",
            "preferredDateFormat": "yyyy-MM-dd",
            "preferredStartOfWeek": 0,
            "currentGraph": url,
            "showBrackets": false,
            "enabledJournals": true,
            "enabledFlashcards": false,
            "me": null,
        })
    );
    assert_eq!(
        answer["graph"],
        json!({ "url": url, "name": name, "path": folder })
    );

    // The file is read on each request, so a changed setting shows in the next one, and a
    // garden without the file gets Logseq's defaults.
    garden.remove("logseq/config.edn");
    let answer = configs(&host, &token);
    assert_eq!(
        answer["configs"],
        json!({
            "preferredFormat": "markdown",
            "preferredWorkflow": "now",
            "preferredTodo": "LATER",
            "preferredDateFormat": "MMM do, yyyy",
            "preferredStartOfWeek": 6,
            "currentGraph": url,
            "showBrackets": true,
            "enabledJournals": true,
            "enabledFlashcards": true,
            "me": null,
        })
    );

    let reply = get(&host, "/_lsg/live/configs");
    assert_eq!(reply.status, 403, "{}", reply.body);
    client.shutdown();
}
