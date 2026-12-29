//! Throwaway prototype for issue #1313.
//!
//! Neovim starts this program in place of `lsg lsp`. It starts `lsg lsp` itself and passes
//! every message through, so Neovim works as usual. Because it sits on the language server's
//! stream, it sees each buffer's text as Neovim sends it, before any save, as `lsg lsp` does.
//! From that text it serves a web view of the buffer Neovim changed last, pushed to the
//! browser with server-sent events, and it turns an edit made in the browser into a
//! `workspace/applyEdit` request to Neovim, which changes the buffer.
//!
//! The renderer here is a small stand-in for `lsg`'s own: bullets, indentation, page links and
//! task markers. `src/bin/measure.rs` times the real renderer on the same garden.
//!
//! Environment:
//! - `LSG_LIVE_LSG`: the `lsg` to start, default `lsg`.
//! - `LSG_LIVE_PORT`: the port to serve on, default any free port.
//! - `LSG_LIVE_ADDR_FILE`: a file to write the web view's address to.
//! - `LSG_LIVE_LOG`: a file to append timing events to, one JSON object per line.

use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

const PAGE: &str = include_str!("page.html");

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or(0.0)
}

/// Read one framed message; `None` at the end of the stream.
fn read_message(reader: &mut impl BufRead) -> Option<Vec<u8>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.strip_prefix("Content-Length:") {
            length = value.trim().parse::<usize>().ok();
        }
    }
    let mut body = vec![0; length?];
    reader.read_exact(&mut body).ok()?;
    Some(body)
}

fn write_message(writer: &Mutex<Box<dyn Write + Send>>, body: &[u8]) {
    let mut writer = writer.lock().expect("writer lock");
    let _ = write!(writer, "Content-Length: {}\r\n\r\n", body.len());
    let _ = writer.write_all(body);
    let _ = writer.flush();
}

/// What the main thread hears.
enum Event {
    /// A message from Neovim, with the time it arrived.
    FromEditor(Vec<u8>, f64),
    /// The language server's answer to `initialize`, which names the position encoding.
    Encoding(bool),
    /// An edit made in the browser.
    WebEdit(Value, f64),
    EditorGone,
}

struct Log(Mutex<Option<std::fs::File>>);

impl Log {
    fn event(&self, value: Value) {
        if let Some(file) = self.0.lock().expect("log lock").as_mut() {
            let _ = writeln!(file, "{value}");
        }
    }
}

/// The browsers watching, and the last page sent, for a browser that connects later.
struct Web {
    clients: Mutex<Vec<Sender<String>>>,
    last: Mutex<Option<String>>,
    events: Mutex<Sender<Event>>,
    log: Arc<Log>,
}

impl Web {
    fn broadcast(&self, data: String) {
        *self.last.lock().expect("last lock") = Some(data.clone());
        self.clients
            .lock()
            .expect("clients lock")
            .retain(|client| client.send(data.clone()).is_ok());
    }
}

fn main() {
    let log = Arc::new(Log(Mutex::new(std::env::var_os("LSG_LIVE_LOG").and_then(
        |path| OpenOptions::new().create(true).append(true).open(path).ok(),
    ))));
    let lsg = std::env::var("LSG_LIVE_LSG").unwrap_or_else(|_| "lsg".to_owned());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args = if args.is_empty() {
        vec!["lsp".to_owned()]
    } else {
        args
    };
    let mut child = Command::new(&lsg)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot start {lsg}: {error}"));
    let to_server: Arc<Mutex<Box<dyn Write + Send>>> = Arc::new(Mutex::new(Box::new(
        child.stdin.take().expect("child stdin"),
    )));
    let to_editor: Arc<Mutex<Box<dyn Write + Send>>> =
        Arc::new(Mutex::new(Box::new(std::io::stdout())));
    let (sender, events) = channel();

    // The language server's messages go to Neovim unchanged; the answer to `initialize` also
    // tells the main thread which position encoding the two agreed on.
    {
        let to_editor = Arc::clone(&to_editor);
        let sender = sender.clone();
        let mut reader = BufReader::new(child.stdout.take().expect("child stdout"));
        std::thread::spawn(move || {
            while let Some(body) = read_message(&mut reader) {
                if let Ok(value) = serde_json::from_slice::<Value>(&body)
                    && let Some(kind) = value
                        .pointer("/result/capabilities/positionEncoding")
                        .and_then(Value::as_str)
                {
                    let _ = sender.send(Event::Encoding(kind == "utf-8"));
                }
                write_message(&to_editor, &body);
            }
        });
    }
    {
        let sender = sender.clone();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(std::io::stdin());
            while let Some(body) = read_message(&mut reader) {
                if sender.send(Event::FromEditor(body, now_ms())).is_err() {
                    return;
                }
            }
            let _ = sender.send(Event::EditorGone);
        });
    }

    let web = Arc::new(Web {
        clients: Mutex::new(Vec::new()),
        last: Mutex::new(None),
        events: Mutex::new(sender),
        log: Arc::clone(&log),
    });
    let port: u16 = std::env::var("LSG_LIVE_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(0);
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("listen");
    let address = format!("http://{}/", listener.local_addr().expect("address"));
    eprintln!("lsg live view: {address}");
    if let Some(path) = std::env::var_os("LSG_LIVE_ADDR_FILE") {
        let _ = std::fs::write(path, &address);
    }
    {
        let web = Arc::clone(&web);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let web = Arc::clone(&web);
                std::thread::spawn(move || {
                    let _ = respond(stream, &web);
                });
            }
        });
    }

    run(&events, &to_server, &to_editor, &web, &log);
    let _ = child.kill();
    let _ = child.wait();
}

/// The text of each open buffer, by URI, with the version Neovim gave it.
struct Buffer {
    text: String,
    version: i64,
}

fn run(
    events: &Receiver<Event>,
    to_server: &Mutex<Box<dyn Write + Send>>,
    to_editor: &Mutex<Box<dyn Write + Send>>,
    web: &Web,
    log: &Log,
) {
    let mut buffers: HashMap<String, Buffer> = HashMap::new();
    let mut utf8 = false;
    let mut next_id = 0u64;
    // Edits sent to Neovim, by request id, with the time the browser sent each.
    let mut pending: HashMap<String, (f64, f64)> = HashMap::new();
    while let Ok(event) = events.recv() {
        match event {
            Event::EditorGone => return,
            Event::Encoding(is_utf8) => utf8 = is_utf8,
            Event::FromEditor(body, received) => {
                let Ok(value) = serde_json::from_slice::<Value>(&body) else {
                    write_message(to_server, &body);
                    continue;
                };
                // Neovim's answer to an edit the browser asked for: the server never sent it.
                if let Some(id) = value.get("id").and_then(Value::as_str)
                    && let Some((sent, posted)) = pending.remove(id)
                {
                    log.event(json!({
                        "event": "applied",
                        "applied": value.pointer("/result/applied"),
                        "browser_sent_ms": sent,
                        "proxy_received_ms": posted,
                        "answer_ms": received,
                    }));
                    continue;
                }
                let method = value.get("method").and_then(Value::as_str).unwrap_or("");
                let changed = match method {
                    "textDocument/didOpen" => {
                        let doc = &value["params"]["textDocument"];
                        let uri = doc["uri"].as_str().unwrap_or("").to_owned();
                        buffers.insert(
                            uri.clone(),
                            Buffer {
                                text: doc["text"].as_str().unwrap_or("").to_owned(),
                                version: doc["version"].as_i64().unwrap_or(0),
                            },
                        );
                        Some(uri)
                    }
                    "textDocument/didChange" => {
                        let params = &value["params"];
                        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
                        buffers.get_mut(uri).map(|buffer| {
                            buffer.version =
                                params["textDocument"]["version"].as_i64().unwrap_or(0);
                            for change in params["contentChanges"].as_array().into_iter().flatten()
                            {
                                apply_change(&mut buffer.text, change, utf8);
                            }
                            uri.to_owned()
                        })
                    }
                    "textDocument/didClose" => {
                        if let Some(uri) = value["params"]["textDocument"]["uri"].as_str() {
                            buffers.remove(uri);
                        }
                        None
                    }
                    _ => None,
                };
                // Pass the message on before rendering, so the language server never waits on
                // the web view.
                write_message(to_server, &body);
                if let Some(uri) = changed
                    && let Some(buffer) = buffers.get(&uri)
                {
                    let started = Instant::now();
                    let html = render(&buffer.text);
                    let render_us = started.elapsed().as_micros();
                    let sent = now_ms();
                    let data = json!({
                        "uri": uri,
                        "version": buffer.version,
                        "html": html,
                        "proxy_received_ms": received,
                        "proxy_sent_ms": sent,
                    })
                    .to_string();
                    log.event(json!({
                        "event": "change",
                        "method": method,
                        "version": buffer.version,
                        "lines": buffer.text.lines().count(),
                        "render_us": render_us,
                        "bytes": data.len(),
                        "proxy_received_ms": received,
                        "proxy_sent_ms": sent,
                    }));
                    web.broadcast(data);
                }
            }
            Event::WebEdit(edit, posted) => {
                let uri = edit["uri"].as_str().unwrap_or("");
                let line = edit["line"].as_u64().unwrap_or(0) as usize;
                let Some(buffer) = buffers.get(uri) else {
                    continue;
                };
                let Some(old) = buffer.text.split('\n').nth(line) else {
                    continue;
                };
                // Keep the indentation and the bullet; the browser edits only the text.
                let prefix_len = old.len() - old.trim_start_matches('\t').len();
                let mut prefix = old[..prefix_len].to_owned();
                if old[prefix_len..].starts_with("- ") {
                    prefix.push_str("- ");
                }
                let text = edit["text"].as_str().unwrap_or("").replace('\n', " ");
                next_id += 1;
                let id = format!("lsg-live-{next_id}");
                pending.insert(
                    id.clone(),
                    (edit["sent_ms"].as_f64().unwrap_or(0.0), posted),
                );
                // Replace the whole line, from its start to the next line's start, so the
                // edit needs no column and no position encoding.
                let request = json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "method": "workspace/applyEdit",
                    "params": {
                        "label": "lsg live view",
                        "edit": {"documentChanges": [{
                            "textDocument": {"uri": uri, "version": edit["version"]},
                            "edits": [{
                                "range": {
                                    "start": {"line": line, "character": 0},
                                    "end": {"line": line + 1, "character": 0},
                                },
                                "newText": format!("{prefix}{text}\n"),
                            }],
                        }]},
                    },
                });
                log.event(json!({
                    "event": "web_edit",
                    "line": line,
                    "browser_sent_ms": edit["sent_ms"],
                    "proxy_received_ms": posted,
                    "proxy_forwarded_ms": now_ms(),
                }));
                write_message(to_editor, request.to_string().as_bytes());
            }
        }
    }
}

/// Apply one `contentChanges` entry: the whole text, or a range in the agreed encoding.
fn apply_change(text: &mut String, change: &Value, utf8: bool) {
    let new = change["text"].as_str().unwrap_or("");
    let Some(range) = change.get("range") else {
        *text = new.to_owned();
        return;
    };
    let start = offset(text, &range["start"], utf8);
    let end = offset(text, &range["end"], utf8);
    if start <= end && end <= text.len() {
        text.replace_range(start..end, new);
    }
}

/// The byte offset of an LSP position.
fn offset(text: &str, position: &Value, utf8: bool) -> usize {
    let line = position["line"].as_u64().unwrap_or(0) as usize;
    let character = position["character"].as_u64().unwrap_or(0) as usize;
    let mut start = 0;
    for _ in 0..line {
        match text[start..].find('\n') {
            Some(at) => start += at + 1,
            None => return text.len(),
        }
    }
    let rest = &text[start..];
    let line_text = &rest[..rest.find('\n').unwrap_or(rest.len())];
    if utf8 {
        return start + character.min(line_text.len());
    }
    let mut units = 0;
    for (at, ch) in line_text.char_indices() {
        if units >= character {
            return start + at;
        }
        units += ch.len_utf16();
    }
    start + line_text.len()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A small stand-in for `lsg`'s renderer: one element per block, with its first line's
/// number, so the browser can say which line it edited.
fn render(text: &str) -> String {
    let mut html = String::new();
    let mut in_block = false;
    for (number, line) in text.split('\n').enumerate() {
        let tabs = line.len() - line.trim_start_matches('\t').len();
        let rest = &line[tabs..];
        if let Some(content) = rest
            .strip_prefix("- ")
            .or_else(|| (rest == "-").then_some(""))
        {
            if in_block {
                html.push_str("</div>");
            }
            let (marker, content) = task_marker(content);
            let class = marker.map_or(String::new(), |m| format!(" {}", m.to_lowercase()));
            html.push_str(&format!(
                "<div class=\"b{class}\" data-line=\"{number}\" data-raw=\"{}\" style=\"margin-left:{}em\"><span class=\"t\">{}</span>",
                escape(rest.strip_prefix("- ").unwrap_or("")),
                tabs * 2,
                inline(content)
            ));
            if let Some(marker) = marker {
                // Put the marker before the text of the block just opened.
                let at = html.rfind("<span class=\"t\">").unwrap_or(html.len());
                html.insert_str(at, &format!("<span class=\"m\">{marker}</span> "));
            }
            in_block = true;
        } else if !rest.trim().is_empty() {
            html.push_str(&format!("<div class=\"c\">{}</div>", inline(rest.trim())));
        }
    }
    if in_block {
        html.push_str("</div>");
    }
    html
}

fn task_marker(content: &str) -> (Option<&str>, &str) {
    for marker in [
        "TODO",
        "DOING",
        "LATER",
        "NOW",
        "DONE",
        "CANCELED",
        "CANCELLED",
        "WAITING",
    ] {
        if let Some(rest) = content.strip_prefix(marker)
            && (rest.is_empty() || rest.starts_with(' '))
        {
            return (Some(marker), rest.trim_start());
        }
    }
    (None, content)
}

/// Escape the text and turn `[[Page]]` into a link.
fn inline(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let Some(end) = rest[start + 2..].find("]]") else {
            break;
        };
        out.push_str(&escape(&rest[..start]));
        let name = &rest[start + 2..start + 2 + end];
        out.push_str(&format!("<a class=\"ref\">{}</a>", escape(name)));
        rest = &rest[start + 2 + end + 2..];
    }
    out.push_str(&escape(rest));
    out
}

/// Answer one HTTP request: the page, the event stream, an edit, or a browser's report of
/// when it drew a version.
fn respond(stream: TcpStream, web: &Web) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim_end().is_empty() {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let received = now_ms();
    let mut stream = stream;
    let path = request_line.split_whitespace().nth(1).unwrap_or("/");
    match path {
        "/events" => {
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n"
            )?;
            let (sender, receiver) = channel::<String>();
            if let Some(last) = web.last.lock().expect("last lock").clone() {
                let _ = sender.send(last);
            }
            web.clients.lock().expect("clients lock").push(sender);
            for data in receiver {
                write!(stream, "data: {data}\n\n")?;
                stream.flush()?;
            }
            Ok(())
        }
        "/edit" => {
            if let Ok(edit) = serde_json::from_slice::<Value>(&body) {
                let _ = web
                    .events
                    .lock()
                    .expect("events lock")
                    .send(Event::WebEdit(edit, received));
            }
            write!(stream, "HTTP/1.1 204 No Content\r\n\r\n")
        }
        "/drawn" => {
            if let Ok(mut drawn) = serde_json::from_slice::<Value>(&body) {
                drawn["event"] = json!("drawn");
                web.log.event(drawn);
            }
            write!(stream, "HTTP/1.1 204 No Content\r\n\r\n")
        }
        _ => write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{PAGE}",
            PAGE.len()
        ),
    }
}
