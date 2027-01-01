//! End-to-end tests of the live view's `POST /_lsg/live/asset`, which copies a file a browser
//! pasted or dropped into the garden's `assets/` folder and answers with its link.

#[path = "lsp/client.rs"]
mod client;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};

use client::{Client, Garden, Options};
use serde_json::{Value, json};

const FRUIT: &str = "pages/Fruit.md";
const TEXT: &str = "- first\n";

fn garden() -> Garden {
    let garden = Garden::empty();
    garden.write("logseq/config.edn", "{:file/name-format :triple-lowbar}\n");
    garden.write(FRUIT, TEXT);
    garden
}

/// Send `head` and `body`, optionally closing the writing side early, and answer with the
/// status and the body of the reply.
fn exchange(host: &str, head: &str, body: &[u8], close: bool) -> (u16, String) {
    let mut stream = TcpStream::connect(host).unwrap();
    stream.set_read_timeout(Some(client::TIMEOUT)).unwrap();
    stream.write_all(head.as_bytes()).unwrap();
    stream.write_all(body).unwrap();
    if close {
        stream.shutdown(Shutdown::Write).unwrap();
    }
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let status = line.split_whitespace().nth(1).unwrap().parse().unwrap();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        if header.trim().is_empty() {
            break;
        }
    }
    let mut text = String::new();
    reader.read_to_string(&mut text).unwrap();
    (status, text)
}

/// Post `body` as the file `name`, pasted on the page `source`, declaring `length` bytes.
fn post_asset(
    host: &str,
    token: Option<&str>,
    source: &str,
    name: &str,
    body: &[u8],
    length: usize,
) -> (u16, String) {
    let token = token.map_or_else(String::new, |token| {
        format!("X-Lsg-Live-Token: {token}\r\n")
    });
    let head = format!(
        "POST /_lsg/live/asset?source={source}&name={name} HTTP/1.1\r\nHost: {host}\r\n{token}Content-Type: application/octet-stream\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
    );
    exchange(host, &head, body, length > body.len())
}

/// Start the view and answer with its host and token.
fn open_view(client: &mut Client, uri: &str) -> (String, String) {
    let answer = client.request(
        "workspace/executeCommand",
        json!({"command": "lsg.liveView", "arguments": [uri]}),
    );
    let url = answer["url"].as_str().unwrap();
    let rest = url.strip_prefix("http://").unwrap();
    let (host, path) = rest.split_at(rest.find('/').unwrap());
    // The token is in the page the redirect leads to.
    let page = follow(host, path);
    let start = page
        .find("<script data-lsg-live type=\"application/json\">")
        .unwrap();
    let rest = &page[start..];
    let json = &rest[rest.find('>').unwrap() + 1..rest.find("</script>").unwrap()];
    let settings: Value = serde_json::from_str(&json.replace("<\\/", "</")).unwrap();
    (
        host.to_owned(),
        settings["token"].as_str().unwrap().to_owned(),
    )
}

/// The page at the end of the view's redirect from `path`.
fn follow(host: &str, path: &str) -> String {
    let mut stream = TcpStream::connect(host).unwrap();
    stream.set_read_timeout(Some(client::TIMEOUT)).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    let location = reply
        .lines()
        .find_map(|line| line.strip_prefix("Location: "))
        .unwrap()
        .trim()
        .to_owned();
    exchange(
        host,
        &format!("GET {location} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
        b"",
        false,
    )
    .1
}

fn assets(garden: &Garden) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(garden.path("assets"))
        .map(|entries| {
            entries
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn a_pasted_image_lands_in_assets_with_its_link() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, token) = open_view(&mut client, &uri);

    let image = b"\x89PNG\r\n\x1a\n not really an image";
    let (status, body) = post_asset(
        &host,
        Some(&token),
        FRUIT,
        "My%20photo.png",
        image,
        image.len(),
    );
    assert_eq!(status, 200, "{body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    let path = answer["path"].as_str().unwrap();
    let name = path.strip_prefix("assets/").unwrap();
    assert!(
        name.starts_with("My_photo_") && name.ends_with("_0.png"),
        "{name}"
    );
    assert_eq!(answer["link"], format!("![My photo.png](../{path})"));
    assert_eq!(std::fs::read(garden.path(path)).unwrap(), image);

    // A file Logseq doesn't show in place gets a link without `!`.
    let (status, body) = post_asset(&host, Some(&token), FRUIT, "notes.zip", b"zip", 3);
    assert_eq!(status, 200, "{body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    let path = answer["path"].as_str().unwrap();
    assert_eq!(answer["link"], format!("[notes.zip](../{path})"));
    client.shutdown();
}

#[test]
fn a_request_the_view_cannot_trust_copies_nothing() {
    let garden = garden();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri(FRUIT);
    client.open(&uri, TEXT);
    let (host, token) = open_view(&mut client, &uri);

    let (status, _) = post_asset(&host, None, FRUIT, "a.png", b"png", 3);
    assert_eq!(status, 403);
    let (status, _) = post_asset(&host, Some("not-the-token"), FRUIT, "a.png", b"png", 3);
    assert_eq!(status, 403);
    let (status, _) = post_asset(&host, Some(&token), "../outside.md", "a.png", b"png", 3);
    assert_eq!(status, 400);
    let (status, _) = post_asset(&host, Some(&token), "/etc/passwd", "a.png", b"png", 3);
    assert_eq!(status, 400);
    let (status, _) = post_asset(&host, Some(&token), FRUIT, "", b"png", 3);
    assert_eq!(status, 400);
    // On Windows, `C:x.png` would name a file outside the garden.
    let (status, _) = post_asset(&host, Some(&token), FRUIT, "C:x.png", b"png", 3);
    assert_eq!(status, 400);
    let wrong_host = exchange(
        &host,
        "POST /_lsg/live/asset?source=pages/Fruit.md&name=a.png HTTP/1.1\r\nHost: evil.example\r\nContent-Length: 3\r\nConnection: close\r\n\r\n",
        b"png",
        false,
    );
    assert_eq!(wrong_host.0, 403);
    // A body that ends before its `Content-Length` leaves no partial file.
    let (status, _) = post_asset(&host, Some(&token), FRUIT, "cut.png", b"half", 100);
    assert_eq!(status, 500);
    assert_eq!(assets(&garden), Vec::<String>::new());
    client.shutdown();
}
