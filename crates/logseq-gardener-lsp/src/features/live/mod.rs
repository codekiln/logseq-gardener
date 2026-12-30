//! The live web view: `lsg.liveView` starts a server on `127.0.0.1` that shows the pages
//! Neovim is editing, redrawn from each buffer's text as Neovim sends changes, and sends a
//! block edited in the browser back to the buffer with `workspace/applyEdit`.
//!
//! The view runs on its own threads. The main loop sends the site thread each buffer's text
//! after a change and never waits on it; the connection threads ask the main loop for a
//! block's text and for edits through [`http::ToMain`], which the main loop's `select!`
//! receives. An edit is settled by Neovim's next change to the buffer, because Neovim answers
//! `applied: true` to an edit it then drops.

mod blocks;
mod http;
mod page;
mod site;

use std::hash::{BuildHasher, RandomState};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use logseq_gardener_sdk::index::LineIndex;
use lsp_server::{RequestId, Response};
use lsp_types::{Range, TextDocumentContentChangeEvent, TextEdit};
use serde_json::{Value, json};

pub(crate) use http::ToMain;
use site::ToSite;

use crate::dispatch::{Answer, failed, invalid};
use crate::features::commands;
use crate::positions::uri_to_path;
use crate::server::Server;

pub(crate) const LIVE_VIEW: &str = "lsg.liveView";

/// The browser's script and styles, written into each page the view serves.
const LIVE_JS: &str = include_str!("live.js");
const LIVE_CSS: &str = include_str!("live.css");

/// How long an edit waits for Neovim's next change before it settles as `timeout`.
const EDIT_DEADLINE: Duration = Duration::from_secs(2);

/// A running live view.
pub(crate) struct Live {
    /// `http://127.0.0.1:PORT/`.
    url: String,
    site: mpsc::Sender<ToSite>,
    pub(crate) requests: crossbeam_channel::Receiver<ToMain>,
    pending: Vec<Pending>,
}

/// An edit sent to Neovim that its next change has not settled yet.
struct Pending {
    uri: String,
    /// The block's first line, counted from 0, followed through the changes since.
    line: u32,
    content: String,
    request: RequestId,
    deadline: Instant,
    reply: mpsc::Sender<Value>,
}

impl Pending {
    fn settle(self, result: &str, line: Option<u32>) {
        let mut answer = json!({ "result": result });
        if let Some(line) = line {
            answer["line"] = json!(line + 1);
        }
        let _ = self.reply.send(answer);
    }
}

/// A token no other page can guess, from the operating system's random seed for hash maps.
fn token() -> String {
    let state = RandomState::new();
    let first = state.hash_one(std::process::id());
    let second = RandomState::new().hash_one(Instant::now());
    format!("{first:016x}{second:016x}")
}

/// `lsg.liveView`: start the view when it is not running, and answer with the address of the
/// page of the document whose URI is the argument.
pub(crate) fn live_view(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let Some(Value::String(uri)) = arguments.first() else {
        return Err(invalid(format!(
            "{LIVE_VIEW} takes the URI of a document as its argument"
        )));
    };
    if server.live.is_none() {
        server.live = Some(start(server).map_err(failed)?);
        // The view draws each open page from its buffer.
        let open: Vec<String> = server.buffers.keys().cloned().collect();
        for uri in open {
            snapshot(server, &uri);
        }
    }
    let live = server.live.as_ref().expect("the view runs");
    let file = uri_to_path(uri).unwrap_or_default();
    let encoded: String = file
        .to_string_lossy()
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                (byte as char).to_string()
            }
            byte => format!("%{byte:02X}"),
        })
        .collect();
    Ok(Some(
        json!({ "url": format!("{}_lsg/open?file={encoded}", live.url) }),
    ))
}

fn start(server: &Server) -> Result<Live, String> {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .map_err(|error| format!("the live view cannot listen on 127.0.0.1: {error}"))?;
    let address = listener
        .local_addr()
        .map_err(|error| format!("the live view cannot read its address: {error}"))?;
    let token = token();
    let (site, site_events) = mpsc::channel();
    let (main, requests) = crossbeam_channel::unbounded();
    let root = server.paths.root().to_owned();
    {
        let root = root.clone();
        let token = token.clone();
        std::thread::Builder::new()
            .name("lsg-live-site".to_owned())
            .spawn(move || site::run(&root, token, &site_events))
            .map_err(|error| format!("the live view cannot start: {error}"))?;
    }
    let shared = http::Shared {
        host: address.to_string(),
        token,
        root,
        site: site.clone(),
        main,
    };
    std::thread::Builder::new()
        .name("lsg-live-http".to_owned())
        .spawn(move || http::serve(listener, shared))
        .map_err(|error| format!("the live view cannot start: {error}"))?;
    server.log(&format!("the live view listens at http://{address}/"));
    Ok(Live {
        url: format!("http://{address}/"),
        site,
        requests,
        pending: Vec::new(),
    })
}

/// Send the view the text of the open buffer at `uri`, when the view runs and the buffer is
/// a file of the garden.
pub(crate) fn snapshot(server: &Server, uri: &str) {
    let Some(live) = &server.live else { return };
    let (Some(path), Some(text), Some(version)) = (
        server.paths.relative_uri(uri),
        server.buffers.get(uri),
        server.versions.get(uri),
    ) else {
        return;
    };
    let _ = live.site.send(ToSite::Snapshot {
        path,
        text: text.clone(),
        version: *version,
    });
}

/// Tell the view that the buffer at `uri` closed, so its page shows the file again.
pub(crate) fn closed(server: &Server, uri: &str) {
    if let (Some(live), Some(path)) = (&server.live, server.paths.relative_uri(uri)) {
        let _ = live.site.send(ToSite::Closed(path));
    }
}

/// Tell the view that files of the garden changed on disk.
pub(crate) fn disk_changed(server: &Server) {
    if let Some(live) = &server.live {
        let _ = live.site.send(ToSite::Changed);
    }
}

/// Follow each pending edit's line at `uri` through a change Neovim sent, before the change
/// is applied to the buffer.
pub(crate) fn follow_changes(
    server: &mut Server,
    uri: &str,
    changes: &[TextDocumentContentChangeEvent],
) {
    let Some(live) = &mut server.live else { return };
    for pending in live.pending.iter_mut().filter(|pending| pending.uri == uri) {
        for change in changes {
            pending.line = blocks::follow(pending.line, change);
        }
    }
}

/// Settle the pending edits at `uri` after Neovim's change: each landed when the block at its
/// line holds its content.
pub(crate) fn settle_changes(server: &mut Server, uri: &str) {
    let Some(live) = &mut server.live else { return };
    if !live.pending.iter().any(|pending| pending.uri == uri) {
        return;
    }
    let text = server.buffers.get(uri).cloned().unwrap_or_default();
    let (settled, waiting) = std::mem::take(&mut live.pending)
        .into_iter()
        .partition(|pending| pending.uri == uri);
    live.pending = waiting;
    for pending in settled {
        let line = pending.line;
        let landed = blocks::own_lines(&text, line as usize + 1)
            .is_some_and(|own| own.text == pending.content.trim_end_matches('\n'));
        if landed {
            pending.settle("landed", Some(line));
        } else {
            pending.settle("stale", None);
        }
    }
}

/// When the oldest pending edit stops waiting for a change.
pub(crate) fn deadline(server: &Server) -> Option<Instant> {
    server
        .live
        .as_ref()?
        .pending
        .iter()
        .map(|pending| pending.deadline)
        .min()
}

/// Settle the pending edits whose deadline has passed as `timeout`.
pub(crate) fn expire(server: &mut Server) {
    let Some(live) = &mut server.live else { return };
    let now = Instant::now();
    let (expired, waiting) = std::mem::take(&mut live.pending)
        .into_iter()
        .partition(|pending| pending.deadline <= now);
    live.pending = waiting;
    for pending in expired {
        pending.settle("timeout", None);
    }
}

/// Settle an edit as `refused` when Neovim answers that it did not apply it.
pub(crate) fn response(server: &mut Server, response: &Response) {
    let Some(live) = &mut server.live else { return };
    let Some(at) = live
        .pending
        .iter()
        .position(|pending| pending.request == response.id)
    else {
        return;
    };
    // An error or `applied: false` says the edit did not land; anything else waits for the
    // change, since Neovim answers `applied: true` to edits it drops.
    let refused = match &response.response_result {
        Ok(result) => result.get("applied").and_then(Value::as_bool) == Some(false),
        Err(_) => true,
    };
    if refused {
        live.pending.remove(at).settle("refused", None);
    }
}

/// Answer a connection's request.
pub(crate) fn request(server: &mut Server, request: ToMain) {
    match request {
        ToMain::BlockText {
            path,
            line,
            version,
            reply,
        } => {
            let _ = reply.send(block_text(server, &path, line, version));
        }
        ToMain::Edit {
            path,
            line,
            version,
            content,
            reply,
        } => {
            if let Err(result) = edit(server, &path, line, version, content, reply.clone()) {
                let _ = reply.send(json!({ "result": result }));
            }
        }
    }
}

/// The open buffer of `path`, its text and version.
fn buffer(server: &Server, path: &std::path::Path) -> Option<(String, String, i32)> {
    let (uri, version) = commands::open_buffer(server, path)?;
    let text = server.buffers.get(&uri)?.clone();
    Some((uri, text, version))
}

fn block_text(
    server: &Server,
    path: &std::path::Path,
    line: usize,
    version: i32,
) -> Result<String, String> {
    let (_, text, current) = buffer(server, path).ok_or("closed")?;
    if current != version {
        return Err("stale".to_owned());
    }
    blocks::own_lines(&text, line)
        .map(|own| own.text)
        .ok_or_else(|| "stale".to_owned())
}

/// Send Neovim the edit, or answer why not.
fn edit(
    server: &mut Server,
    path: &std::path::Path,
    line: usize,
    version: i32,
    content: String,
    reply: mpsc::Sender<Value>,
) -> Result<(), &'static str> {
    let (uri, text, current) = buffer(server, path).ok_or("closed")?;
    // Neovim drops an edit made against an older version, so it is not sent.
    if current != version {
        return Err("stale");
    }
    let own = blocks::own_lines(&text, line).ok_or("stale")?;
    let lines = LineIndex::new(&text);
    let range = Range::new(
        server.encoding.position(&text, &lines, own.start),
        server.encoding.position(&text, &lines, own.end),
    );
    let edit = TextEdit {
        range,
        new_text: own.replacement(&text, &content),
    };
    let request = commands::edit_request(server, &uri, Some(version), vec![edit], "")
        .map_err(|_| "refused")?;
    let Some(live) = &mut server.live else {
        return Err("closed");
    };
    live.pending.push(Pending {
        uri,
        line: u32::try_from(line - 1).unwrap_or(u32::MAX),
        content,
        request,
        deadline: Instant::now() + EDIT_DEADLINE,
        reply,
    });
    Ok(())
}
