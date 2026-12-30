//! Measures the heap `lsg lsp` keeps after each kind of request, and the most it holds while
//! answering: `cargo run --release -p logseq-gardener-lsp --example request_memory_bench --
//! <garden> [<page> <line> <character>]`.
//!
//! A counting allocator reports the live heap after loading, then for each kind of request
//! how much the heap kept and its peak above the heap before the request. Completion types
//! into an unsaved buffer. With a page and a zero-based position, such as a `[[link]]`, it
//! also asks for definition, hover and references there and renames the page; nothing is
//! applied to the garden. Each answer is written as JSON text, as `lsg lsp` writes it to the
//! editor, so the peak includes that text.
//!
//! The heap the counting allocator sees can be far below the memory the system reports for
//! `lsg lsp`, which also counts pages the allocator freed and still holds.
use lsp_server::{Connection, Message, Notification, Request, RequestId, Response};
use serde_json::{Value, json};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grow(size: usize) {
    let now = LIVE.fetch_add(size, Ordering::Relaxed) + size;
    PEAK.fetch_max(now, Ordering::Relaxed);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grow(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        grow(new_size);
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn live() -> usize {
    LIVE.load(Ordering::Relaxed)
}

fn megabytes(bytes: isize) -> f64 {
    bytes as f64 / 1_000_000.0
}

/// The texts typed into an unsaved buffer before each completion, with `|` at the cursor.
const COMPLETIONS: &[(&str, &[&str])] = &[
    (
        "[[ page",
        &["- [[|", "- [[a|", "- [[lo|", "- [[the |", "- see [[note|]]"],
    ),
    ("# tag", &["- #|", "- #c|", "- #pro|"]),
    ("(( block", &["- ((|", "- ((the|", "- ((how to |))"]),
    ("key and value", &["- item\n  t|", "- item\n  tags:: |"]),
];

struct Client {
    connection: Connection,
    next: i32,
}

impl Client {
    fn notify(&self, method: &str, params: Value) {
        let notification = Notification::new(method.to_owned(), params);
        self.connection.sender.send(notification.into()).unwrap();
    }

    /// Send a request and return its answer as the JSON text the server writes.
    fn request(&mut self, method: &str, params: Value) -> String {
        self.next += 1;
        let id = RequestId::from(self.next);
        let request = Request::new(id.clone(), method.to_owned(), params);
        self.connection.sender.send(request.into()).unwrap();
        loop {
            match self.connection.receiver.recv().unwrap() {
                Message::Response(response) if response.id == id => {
                    return serde_json::to_string(&response).unwrap();
                }
                Message::Request(request) => {
                    let answer = Response::new_ok(request.id, Value::Null);
                    self.connection.sender.send(answer.into()).unwrap();
                }
                _ => {}
            }
        }
    }

    /// Run `send`, then print how much the heap kept and its peak above where it started.
    fn measure(&mut self, label: &str, send: impl FnOnce(&mut Self) -> usize) {
        let before = live();
        PEAK.store(before, Ordering::Relaxed);
        let started = Instant::now();
        let bytes = send(self);
        let elapsed = started.elapsed();
        println!(
            "{label}: {:.1} MB of answers in {elapsed:.0?}; kept {:+.1} MB, peak {:+.1} MB",
            bytes as f64 / 1_000_000.0,
            megabytes(live() as isize - before as isize),
            megabytes(PEAK.load(Ordering::Relaxed) as isize - before as isize),
        );
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let root = std::fs::canonicalize(args.next().expect("garden")).unwrap();
    let rename: Vec<String> = args.collect();
    let root_uri = format!("file://{}", root.display());

    let (server, connection) = Connection::memory();
    std::thread::spawn(move || logseq_gardener_lsp::serve(server));
    let mut client = Client {
        connection,
        next: 0,
    };
    let started = Instant::now();
    client.request(
        "initialize",
        json!({
            "processId": null,
            "rootUri": root_uri,
            "capabilities": {"workspace": {"workspaceEdit": {
                "documentChanges": true,
                "resourceOperations": ["create", "rename", "delete"],
            }}},
        }),
    );
    client.notify("initialized", json!({}));
    client.request("lsg/status", Value::Null);
    // Let the work the server starts after loading finish.
    std::thread::sleep(Duration::from_secs(3));
    client.request("lsg/status", Value::Null);
    println!(
        "loaded in {:.1?}: {:.1} MB",
        started.elapsed(),
        megabytes(live() as isize)
    );

    let unsaved = format!("{root_uri}/pages/lsg-bench-unsaved.md");
    client.notify(
        "textDocument/didOpen",
        json!({"textDocument": {"uri": unsaved, "languageId": "markdown", "version": 1, "text": ""}}),
    );
    let mut version = 1;
    for (label, typed) in COMPLETIONS {
        for round in ["first", "again"] {
            client.measure(&format!("completion {label}, {round}"), |client| {
                let mut bytes = 0;
                for text in *typed {
                    let cursor = text.find('|').unwrap();
                    let before = &text[..cursor];
                    let line = before.matches('\n').count();
                    let character = before.len() - before.rfind('\n').map_or(0, |at| at + 1);
                    version += 1;
                    client.notify(
                        "textDocument/didChange",
                        json!({
                            "textDocument": {"uri": unsaved, "version": version},
                            "contentChanges": [{"text": text.replacen('|', "", 1)}],
                        }),
                    );
                    bytes += client
                        .request(
                            "textDocument/completion",
                            json!({
                                "textDocument": {"uri": unsaved},
                                "position": {"line": line, "character": character},
                            }),
                        )
                        .len();
                }
                bytes
            });
        }
    }
    client.notify(
        "textDocument/didClose",
        json!({"textDocument": {"uri": unsaved}}),
    );

    if let [page, line, character] = rename.as_slice() {
        let at = json!({
            "textDocument": {"uri": format!("{root_uri}/{page}")},
            "position": {"line": line.parse::<u32>().unwrap(), "character": character.parse::<u32>().unwrap()},
        });
        for method in [
            "textDocument/definition",
            "textDocument/hover",
            "textDocument/references",
        ] {
            client.measure(method, |client| {
                let mut params = at.clone();
                params["context"] = json!({"includeDeclaration": false});
                client.request(method, params).len()
            });
        }
        for round in ["first", "again"] {
            client.measure(&format!("rename, {round}"), |client| {
                let mut params = at.clone();
                params["newName"] = json!("lsg bench renamed");
                client.request("textDocument/rename", params).len()
            });
        }
    }
}
