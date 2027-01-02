//! The live web view: `lsg.liveView` starts a server on `127.0.0.1` that shows the pages
//! Neovim is editing, redrawn from each buffer's text as Neovim sends changes, and sends a
//! block edited in the browser back to the buffer with `workspace/applyEdit`.
//!
//! The view runs on its own threads. The main loop sends the site thread each buffer's text
//! after a change and never waits on it; the connection threads ask the main loop for a
//! block's text and for edits through [`http::ToMain`], which the main loop's `select!`
//! receives. An edit is settled by Neovim's next change to the buffer, because Neovim answers
//! `applied: true` to an edit it then drops.
//!
//! One server can serve several editors of a garden. The view numbers each page's versions
//! itself, one for each change any editor makes to the page, and remembers which editor and
//! which buffer version made each. A page is drawn from the latest change, and an edit from
//! the browser goes to the editor that made the version the browser shows.

pub(crate) mod blocks;
mod check;
mod complete;
use complete::IdWrite;
mod history;
mod http;
mod page;
mod page_menu;
mod pages;
mod rename;
mod settings;
mod site;

use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasher, RandomState};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use logseq_gardener_sdk::block_export::{ExportFormat, ExportOptions, export_blocks, tree_content};
use logseq_gardener_sdk::index::{LineIndex, Target, TaskSteps, id_line_edit};
use lsp_server::{RequestId, Response};
use lsp_types::{MessageType, Range, TextDocumentContentChangeEvent, TextEdit};
use serde_json::{Value, json};

pub(crate) use http::ToMain;
use http::{Copied, EditAction, JournalStep, VisitBlock, VisitPage};
use site::ToSite;

use crate::clock;
use crate::dispatch::{Answer, failed, invalid};
use crate::features::commands;
use crate::positions::uri_to_path;
use crate::server::{Hub, Server};

pub(crate) const LIVE_VIEW: &str = "lsg.liveView";
/// Neovim entered the buffer whose URI is the argument: the browser follows it to that page.
pub(crate) const LIVE_FOLLOW: &str = "lsg.liveFollow";
/// Neovim's cursor moved to the block that starts at the line, counted from 1, of the document
/// whose URI is the first argument: the browser marks that block and keeps it in view. With no
/// arguments, the view forgets the lines it remembered, as when following is turned off.
pub(crate) const LIVE_CURSOR: &str = "lsg.liveCursor";
/// The current window of Neovim zoomed into the block that starts at the line, counted from 1,
/// of the document whose URI is the first argument, or shows the whole page when the line is
/// `null`: the browser zooms the same way.
pub(crate) const LIVE_ZOOM: &str = "lsg.liveZoom";

/// The browser's script and styles, written into each page the view serves. The script gets
/// the site's fuzzy score, which its command palette uses.
static LIVE_JS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    logseq_gardener_sdk::site::with_fuzzy_score(include_str!("live.js"))
});
const LIVE_CSS: &str = include_str!("live.css");
/// The live view's part of the plugin host, which the host imports on a page the view serves.
const LIVE_HOST: &str = include_str!("host.mjs");
/// Where the view serves [`LIVE_HOST`].
const LIVE_HOST_ROUTE: &str = "/_lsg/live/host.mjs";

/// The request that asks an editor to zoom the window that shows a page into the block on a
/// line, or out to the whole page, as the browser just did.
pub(crate) const ZOOM_REQUEST: &str = "lsg/zoom";

/// The request that asks an editor to undo or redo the last change to a buffer.
pub(crate) const UNDO_REQUEST: &str = "lsg/undo";

/// How many of a page's versions the server can follow a plugin's block name back through.
const HISTORY: usize = 64;

/// How long an edit waits for Neovim's next change before it settles as `timeout`.
const EDIT_DEADLINE: Duration = Duration::from_secs(2);

/// A running live view.
pub(crate) struct Live {
    /// `http://127.0.0.1:PORT/`.
    url: String,
    site: mpsc::Sender<ToSite>,
    pub(crate) requests: crossbeam_channel::Receiver<ToMain>,
    pending: Vec<Pending>,
    /// The renames sent to editors that they have not answered yet.
    renames: Vec<rename::Renaming>,
    /// The latest version of each page an editor has changed, by path in the garden.
    pages: HashMap<std::path::PathBuf, PageVersion>,
    /// The steps of the change Neovim just sent, from its session and for its buffer's URI,
    /// which the page's next version keeps.
    incoming: Option<(u32, String, Option<Vec<history::Step>>)>,
    /// The editor session that last sent `lsg.liveView`, the only one the browser follows.
    leader: u32,
    /// Whether the leader follows the browser too: a link clicked in the browser opens its
    /// page in the leader. The leader's `live_follow` switch turns it on and off.
    following: bool,
}

/// The latest version of a page, which the view numbers itself.
struct PageVersion {
    number: i32,
    /// The editor's change it was drawn from: its session, the buffer's URI and the
    /// buffer's version. `None` once no editor has the page open.
    from: Option<(u32, String, i32)>,
    /// The steps of the changes that made the page's recent versions, oldest first, each
    /// with the version it made. A plugin's block name follows its block through them.
    history: VecDeque<(i32, Vec<history::Step>)>,
}

/// An edit sent to Neovim that its next change has not settled yet.
struct Pending {
    session: u32,
    uri: String,
    /// The first line the edit replaced, counted from 0, followed through the changes since.
    line: u32,
    /// The text the edit wrote from that line on, or for an edit that only removes lines,
    /// the line next to the removal, as [`blocks::confirmation`] gives it.
    written: String,
    /// Whether `written` must end the page.
    end: bool,
    /// How many lines after `line` the block the browser's editor opens on next starts, or
    /// before it when negative: after a text edit, the first line that changed can be below
    /// the block's first line. `None` when no block is left to open.
    focus: Option<i64>,
    /// Where the cursor goes in that block's text after a join, in UTF-16 code units.
    caret: Option<usize>,
    request: RequestId,
    deadline: Instant,
    reply: mpsc::Sender<Value>,
    /// Whether this is an undo or a redo, which any next change settles, since it can change
    /// any part of the page.
    undo: bool,
    /// The text the browser copies once the edit lands, such as a block reference.
    clipboard: Option<String>,
}

impl Pending {
    /// `at` is the block's first line, counted from 0, when a block is left to open, and the
    /// page version that holds it.
    fn settle(self, result: &str, at: Option<(Option<u32>, i32)>) {
        let mut answer = json!({ "result": result });
        if let Some((line, version)) = at {
            if let Some(line) = line {
                answer["line"] = json!(line + 1);
            }
            answer["version"] = json!(version);
            if let Some(caret) = self.caret {
                answer["caret"] = json!(caret);
            }
            if let Some(text) = &self.clipboard {
                answer["text"] = json!(text);
            }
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
    if server.shared.live.is_none() {
        server.shared.live = Some(start(server).map_err(failed)?);
        // The view draws each open page from the buffer of the editor that changed it last.
        server.each(|server| {
            let open: Vec<String> = server.session.buffers.keys().cloned().collect();
            for uri in open {
                let holds = server
                    .session
                    .paths
                    .relative_uri(&uri)
                    .and_then(|path| server.shared.holders.get(&path).copied())
                    == Some(server.session.id);
                if holds {
                    snapshot(server, &uri);
                }
            }
        });
    }
    let live = server.shared.live.as_mut().expect("the view runs");
    // The person looks at the browser from the Neovim that opened it last. A new leader's
    // cursor replaces the lines the last one left.
    if live.leader != server.session.id {
        let _ = live.site.send(ToSite::ForgetCursors);
    }
    live.leader = server.session.id;
    // The plugin sends `{"follow": false}` when its `live_follow` switch is off.
    live.following = arguments
        .get(1)
        .and_then(|options| options.get("follow"))
        .and_then(Value::as_bool)
        .unwrap_or(true);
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

/// `lsg.liveFollow`: when the view runs and this session leads it, turn following on and send
/// each browser to the page of the document whose URI is the argument, if any. Anything else
/// changes nothing.
pub(crate) fn live_follow(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    // With no arguments, the plugin's switch came on in a buffer that is no page: following is
    // on, and the browser stays where it is.
    if arguments.is_empty() {
        if let Some(live) = &mut server.shared.live
            && live.leader == server.session.id
        {
            live.following = true;
        }
        return Ok(None);
    }
    let Some(Value::String(uri)) = arguments.first() else {
        return Err(invalid(format!(
            "{LIVE_FOLLOW} takes the URI of a document as its argument"
        )));
    };
    let id = server.session.id;
    let path = server.session.paths.relative_uri(uri);
    if let Some(live) = &mut server.shared.live
        && live.leader == id
    {
        // The plugin sends a follow only while its switch is on.
        live.following = true;
        if let Some(path) = path {
            let _ = live.site.send(ToSite::Follow(path));
        }
    }
    Ok(None)
}

/// `lsg.liveCursor`: when the view runs and this session leads it, tell each browser on the
/// document's page which line the cursor's block starts at. Anything else changes nothing.
pub(crate) fn live_cursor(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    if arguments.is_empty() {
        // The plugin sends no arguments when its `live_follow` switch goes off.
        if let Some(live) = &mut server.shared.live
            && live.leader == server.session.id
        {
            live.following = false;
            let _ = live.site.send(ToSite::ForgetCursors);
        }
        return Ok(None);
    }
    let (Some(Value::String(uri)), Some(line)) =
        (arguments.first(), arguments.get(1).and_then(Value::as_u64))
    else {
        return Err(invalid(format!(
            "{LIVE_CURSOR} takes the URI of a document and a line counted from 1 as its arguments"
        )));
    };
    let id = server.session.id;
    let path = server.session.paths.relative_uri(uri);
    if let (Some(live), Some(path)) = (&server.shared.live, path)
        && live.leader == id
    {
        let _ = live.site.send(ToSite::Cursor(path, line));
    }
    Ok(None)
}

/// `lsg.liveZoom`: when the view runs and this session leads it, tell each browser on the
/// document's page which block to zoom into, by its first line counted from 1, or `null` for
/// the whole page. Anything else changes nothing.
pub(crate) fn live_zoom(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let (Some(Value::String(uri)), line) = (arguments.first(), arguments.get(1)) else {
        return Err(invalid(format!(
            "{LIVE_ZOOM} takes the URI of a document and a line counted from 1, or null"
        )));
    };
    let line = match line {
        None | Some(Value::Null) => None,
        Some(line) => Some(line.as_u64().filter(|line| *line > 0).ok_or_else(|| {
            invalid(format!(
                "{LIVE_ZOOM} takes the URI of a document and a line counted from 1, or null"
            ))
        })?),
    };
    let id = server.session.id;
    let path = server.session.paths.relative_uri(uri);
    if let (Some(live), Some(path)) = (&server.shared.live, path)
        && live.leader == id
        && live.following
    {
        let _ = live.site.send(ToSite::Zoom(path, line));
    }
    Ok(None)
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
    let root = server.shared.paths.root().to_owned();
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
        renames: Vec::new(),
        pages: HashMap::new(),
        incoming: None,
        leader: server.session.id,
        following: true,
    })
}

/// Send the view the text of this session's open buffer at `uri`, as the page's next
/// version, when the view runs and the buffer is a file of the garden.
pub(crate) fn snapshot(server: &mut Server, uri: &str) {
    let id = server.session.id;
    let Some(live) = &mut server.shared.live else {
        return;
    };
    let (Some(path), Some(text), Some(version)) = (
        server.session.paths.relative_uri(uri),
        server.session.buffers.get(uri),
        server.session.versions.get(uri),
    ) else {
        return;
    };
    let page = live.pages.entry(path.clone()).or_insert(PageVersion {
        number: 0,
        from: None,
        history: VecDeque::new(),
    });
    // The change's steps lead here from the last version only when the same buffer made both.
    let same = page
        .from
        .as_ref()
        .is_some_and(|(session, from, _)| *session == id && from == uri);
    let steps = match live.incoming.take() {
        Some((session, from, steps)) if same && session == id && from == uri => steps,
        _ => None,
    };
    page.number += 1;
    match steps {
        Some(steps) => {
            page.history.push_back((page.number, steps));
            if page.history.len() > HISTORY {
                page.history.pop_front();
            }
        }
        None => page.history.clear(),
    }
    page.from = Some((id, uri.to_owned(), *version));
    let _ = live.site.send(ToSite::Snapshot {
        path,
        text: text.clone(),
        version: page.number,
    });
}

/// After this session closed the file at `path`: draw the page from the editor whose text
/// the index now holds, or show the file again when no editor has it open.
pub(crate) fn closed(server: &mut Server, path: &std::path::Path) {
    if server.shared.live.is_none() {
        return;
    }
    let holder = server.shared.holders.get(path).copied();
    let mut drawn = false;
    if let Some(holder) = holder {
        server.each(|server| {
            if server.session.id == holder
                && !drawn
                && let Some(uri) = server.session.uris_of(path).into_iter().next()
            {
                snapshot(server, &uri);
                drawn = true;
            }
        });
    }
    if !drawn && let Some(live) = &mut server.shared.live {
        if let Some(page) = live.pages.get_mut(path) {
            page.from = None;
        }
        let _ = live.site.send(ToSite::Closed(path.to_path_buf()));
    }
}

/// Settle as `closed` the edits that wait on a change from this session, which has ended.
pub(crate) fn session_ended(server: &mut Server) {
    let id = server.session.id;
    let Some(live) = &mut server.shared.live else {
        return;
    };
    let (ended, waiting) = std::mem::take(&mut live.pending)
        .into_iter()
        .partition(|pending| pending.session == id);
    live.pending = waiting;
    for pending in ended {
        pending.settle("stale", None);
    }
    let (ended, waiting) = std::mem::take(&mut live.renames)
        .into_iter()
        .partition(|renaming| renaming.session() == id);
    live.renames = waiting;
    for renaming in ended {
        renaming.settle("closed");
    }
}

/// Tell the view that files of the garden changed on disk.
pub(crate) fn disk_changed(server: &Server) {
    if let Some(live) = &server.shared.live {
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
    let id = server.session.id;
    let encoding = server.session.encoding;
    let Some(live) = &mut server.shared.live else {
        return;
    };
    let mine = |pending: &Pending| pending.session == id && pending.uri == uri;
    let mut text = server.session.buffers.get(uri).cloned().unwrap_or_default();
    let mut steps = Some(Vec::with_capacity(changes.len()));
    for change in changes {
        let at_line_end = change.range.is_some_and(|range| {
            let start = encoding.offset(&text, &LineIndex::new(&text), range.start);
            text[start..].starts_with('\n')
        });
        let change_here = blocks::line_start_form(change, at_line_end);
        for pending in live.pending.iter_mut().filter(|pending| mine(pending)) {
            pending.line = blocks::follow(pending.line, &change_here);
        }
        let old = blocks::shown_text(&text).into_owned();
        crate::features::sync::apply_change(&mut text, encoding, change);
        let step = history::step(&old, &blocks::shown_text(&text), change);
        steps = steps.zip(step).map(|(mut steps, step)| {
            steps.push(step);
            steps
        });
    }
    live.incoming = Some((id, uri.to_owned(), steps));
}

/// Settle the pending edits at `uri` after Neovim's change: each landed when the block at its
/// line holds its content.
pub(crate) fn settle_changes(server: &mut Server, uri: &str) {
    let id = server.session.id;
    let Some(live) = &mut server.shared.live else {
        return;
    };
    let mine = |pending: &Pending| pending.session == id && pending.uri == uri;
    if !live.pending.iter().any(mine) {
        return;
    }
    let text = server.session.buffers.get(uri).cloned().unwrap_or_default();
    // The change has already been sent to the view as the page's latest version.
    let version = server
        .session
        .paths
        .relative_uri(uri)
        .and_then(|path| live.pages.get(&path))
        .map_or(0, |page| page.number);
    let (settled, waiting) = std::mem::take(&mut live.pending)
        .into_iter()
        .partition(mine);
    live.pending = waiting;
    for pending in settled {
        let line = pending.line;
        if pending.undo {
            pending.settle("landed", Some((None, version)));
        } else if blocks::holds(&text, line as usize, &pending.written, pending.end) {
            let focus = pending
                .focus
                .map(|focus| u32::try_from((i64::from(line) + focus).max(0)).unwrap_or(u32::MAX));
            pending.settle("landed", Some((focus, version)));
        } else {
            pending.settle("stale", None);
        }
    }
}

/// When the oldest pending edit stops waiting for a change.
pub(crate) fn deadline(server: &Server) -> Option<Instant> {
    let live = server.shared.live.as_ref()?;
    live.pending
        .iter()
        .map(|pending| pending.deadline)
        .chain(live.renames.iter().map(rename::Renaming::deadline))
        .min()
}

/// Settle the pending edits whose deadline has passed as `timeout`.
pub(crate) fn expire(server: &mut Server) {
    let Some(live) = &mut server.shared.live else {
        return;
    };
    let now = Instant::now();
    let (expired, waiting) = std::mem::take(&mut live.pending)
        .into_iter()
        .partition(|pending| pending.deadline <= now);
    live.pending = waiting;
    for pending in expired {
        pending.settle("timeout", None);
    }
    let (expired, waiting) = std::mem::take(&mut live.renames)
        .into_iter()
        .partition(|renaming| renaming.deadline() <= now);
    live.renames = waiting;
    for renaming in expired {
        renaming.settle("timeout");
    }
}

/// Settle an edit as `refused` when Neovim answers that it did not apply it.
pub(crate) fn response(server: &mut Server, response: &Response) {
    if rename::response(server, response) {
        return;
    }
    let id = server.session.id;
    let Some(live) = &mut server.shared.live else {
        return;
    };
    let Some(at) = live
        .pending
        .iter()
        .position(|pending| pending.session == id && pending.request == response.id)
    else {
        return;
    };
    let applied = match &response.response_result {
        Ok(result) => result.get("applied").and_then(Value::as_bool),
        Err(_) => None,
    };
    if live.pending[at].undo {
        // `applied: true` waits for the change. An editor without lsg's plugin answers
        // with an error, or with anything but `applied`.
        match applied {
            Some(true) => {}
            Some(false) => live.pending.remove(at).settle("nothing", None),
            None => live.pending.remove(at).settle("unsupported", None),
        }
        return;
    }
    // An error or `applied: false` says the edit did not land; anything else waits for the
    // change, since Neovim answers `applied: true` to edits it drops.
    let refused = response.response_result.is_err() || applied == Some(false);
    if refused {
        live.pending.remove(at).settle("refused", None);
    }
}

/// Answer a connection's request.
pub(crate) fn request(hub: &mut Hub, request: ToMain) {
    match request {
        ToMain::BlockText {
            path,
            line,
            version,
            outline,
            follow,
            reply,
        } => {
            let read = if follow {
                followed(hub, &path, line, version).map_err(str::to_owned)
            } else {
                Ok((line, version))
            }
            .and_then(|(line, version)| {
                block_text(hub, &path, line, version, outline.as_deref())
                    .map(|text| (text, line, version))
            });
            let _ = reply.send(read);
        }
        ToMain::Page {
            name,
            blocks,
            source,
            reply,
        } => {
            let _ = reply.send(page(hub, &name, blocks, source.as_deref()));
        }
        ToMain::Namespace { name, tree, reply } => {
            let today = crate::clock::today();
            let _ = reply.send(pages::namespace(&hub.shared.index, &name, today, tree));
        }
        ToMain::BlockTree {
            uuid,
            line,
            source,
            reply,
        } => {
            let _ = reply.send(block_tree(hub, uuid.as_deref(), line, source.as_deref()));
        }
        ToMain::Export {
            path,
            line,
            version,
            lines,
            format,
            options,
            reply,
        } => {
            let at = ExportAt {
                line,
                lines: &lines,
                version,
            };
            let _ = reply.send(exported(hub, &path, &at, format, &options));
        }
        ToMain::Complete {
            path,
            line,
            version,
            content,
            caret,
            plugins,
            reply,
        } => {
            let at = Caret {
                line,
                version,
                content: &content,
                caret,
                plugins: &plugins,
            };
            let _ = reply.send(completion(hub, &path, &at));
        }
        ToMain::Edit {
            path,
            line,
            version,
            follow,
            content,
            mut action,
            ids,
            reply,
        } => {
            // A plugin's `moveBlock` names its target too, which follows as the block does.
            let stale_target = match &mut action {
                EditAction::Drop {
                    target,
                    target_version,
                    ..
                } if follow => followed(hub, &path, *target, target_version.unwrap_or(version))
                    .map(|(line, _)| *target = line)
                    .err(),
                _ => None,
            };
            let named = match stale_target {
                Some(result) => Err(result),
                None if follow => followed(hub, &path, line, version),
                None => Ok((line, version)),
            };
            let (line, version) = match named {
                Ok(named) => named,
                Err(result) => {
                    let _ = reply.send(json!({ "result": result }));
                    return;
                }
            };
            let edit = Edit {
                line,
                version,
                content: &content,
                action: &action,
                ids,
            };
            if let Err(result) = send_edit(hub, &path, edit, reply.clone()) {
                let _ = reply.send(json!({ "result": result }));
            }
        }
        ToMain::Check {
            path,
            line,
            version,
            reply,
        } => {
            if let Err(result) = check::check(hub, &path, line, version, reply.clone()) {
                let _ = reply.send(json!({ "result": result }));
            }
        }
        ToMain::Fold {
            path,
            line,
            lines,
            version,
            collapsed,
            reply,
        } => fold(hub, &path, line, lines, version, collapsed, &reply),
        ToMain::Undo {
            path,
            version,
            redo,
            reply,
        } => {
            if let Err(result) = undo(hub, &path, version, redo, reply.clone()) {
                let _ = reply.send(json!({ "result": result }));
            }
        }
        ToMain::Visit(page, block, zoom) => visit(hub, page, block, zoom),
        ToMain::Address { name, uuid, reply } => {
            let root = hub.shared.paths.root().to_path_buf();
            let found = address(&hub.shared.index, &root, name.as_deref(), uuid.as_deref());
            let _ = reply.send(found);
        }
        ToMain::Journal { page, step, reply } => {
            let _ = reply.send(journal(hub, page.as_ref(), step));
        }
        ToMain::CreatePage {
            name,
            properties,
            redirect,
            format,
            reply,
        } => {
            let made = NewPage {
                name: &name,
                properties: &properties,
                redirect,
                format: format.as_deref(),
            };
            let _ = reply.send(create_page(hub, &made));
        }
        ToMain::Rename {
            path,
            page,
            name,
            run,
            reply,
        } => {
            if let Some(old) = page {
                if let Err(answer) = rename::plugin(hub, &old, &name, Some(&path), reply.clone()) {
                    let _ = reply.send(answer);
                }
            } else if !run {
                let _ = reply.send(rename::check(hub, &path, &name));
            } else if let Err(answer) = rename::run(hub, &path, &name, reply.clone()) {
                let _ = reply.send(answer);
            }
        }
        ToMain::PageMenu { path, item, reply } => {
            let answer = match item {
                Some(item) => page_menu::run(hub, &path, item),
                None => page_menu::state(hub, &path),
            };
            let _ = reply.send(answer);
        }
    }
}

/// Ask the editor that made the version the browser names to undo the last change to its
/// buffer, or redo it, so the browser and the editor share one history. The editor's next
/// change settles it.
fn undo(
    hub: &mut Hub,
    path: &std::path::Path,
    version: i32,
    redo: bool,
    reply: mpsc::Sender<Value>,
) -> Result<(), &'static str> {
    let (session, uri, buffer_version) = behind(hub, path, version)?;
    if !hub.sessions.contains_key(&session) {
        return Err("stale");
    }
    hub.view(session, |server| {
        if server.session.versions.get(&uri) != Some(&buffer_version) {
            return Err("stale");
        }
        let request = server.request_raw(
            UNDO_REQUEST,
            json!({ "textDocument": { "uri": uri }, "redo": redo }),
        );
        let Some(live) = &mut server.shared.live else {
            return Err("closed");
        };
        live.pending.push(Pending {
            session,
            uri,
            line: 0,
            written: String::new(),
            end: false,
            focus: None,
            caret: None,
            request,
            deadline: Instant::now() + EDIT_DEADLINE,
            reply,
            undo: true,
            clipboard: None,
        });
        Ok(())
    })
}

/// The person clicked a link to `page` in the browser, or a block of it: ask the editor that
/// leads the view to show the page's file, while following is on, with the cursor at the start
/// of the block's text when the visit names a block. A page with no file opens at the file
/// Logseq would create for its title, which is not written, as `lsg.openPage` opens it.
///
/// With `zoom`, the person zoomed the page in the browser instead: the editor zooms the window
/// that shows the page into the visit's block, or out to the whole page when the visit names
/// none, and nothing happens when the block's line can't be read from the editor's text.
/// The journal `g n`, `g p` or `g t` opens from `page`, the page the browser shows, as
/// Logseq 0.10.15's `go-to-next-journal!`, `go-to-prev-journal!` and `go-to-tomorrow!` pick
/// it: the day after or before the journal on screen, or after or before today on a page that
/// is no journal, and tomorrow. Answers with the journal's file and title, or `None` when the
/// garden turns journals off. While following is on, the editor that leads the view opens the
/// journal as `lsg.openJournal` does.
fn journal(
    hub: &mut Hub,
    page: Option<&VisitPage>,
    step: JournalStep,
) -> Option<(std::path::PathBuf, String)> {
    let index = &hub.shared.index;
    if !index.settings().features.journals {
        return None;
    }
    let today = clock::today();
    let shown = match page {
        Some(VisitPage::File(path)) => index.journal_date_of(path),
        Some(VisitPage::Title(title)) => {
            logseq_gardener_sdk::journals::parse_journal_reference(title, index.journal_formats())
        }
        None => None,
    };
    let (from, days) = match step {
        JournalStep::Next => (shown.unwrap_or(today), 1),
        JournalStep::Previous => (shown.unwrap_or(today), -1),
        JournalStep::Tomorrow => (today, 1),
    };
    let date = logseq_gardener_sdk::journals::JournalDate::from_unix_days(from.unix_days() + days);
    let answer = (
        index.journal_destination(date).path,
        index.journal_title(date),
    );
    let live = hub.shared.live.as_ref()?;
    let leader = live.leader;
    if live.following && hub.sessions.contains_key(&leader) {
        hub.view(leader, |server| {
            if let Err(error) = commands::show_journal(server, date) {
                server.log(&format!(
                    "the live view cannot open the journal {}: {}",
                    answer.1, error.message
                ));
            }
        });
    }
    Some(answer)
}

/// Where a plugin's `host.openPage` or `host.openInSidebar` goes, as `ToMain::Address` says.
/// A page name goes where a link to it leads, as `gd` follows it: an alias to the page that
/// lists it. A journal title in the garden's format finds its day even when nothing names
/// it, since Logseq shows an empty journal for it. Any other name no page has goes to the
/// file a link to it opens, titled as given, since Logseq's page view adds such a page and
/// shows it empty. A name whose file is already there but finds no page, such as
/// `pages/Secret.md` when `:hidden` lists it, goes nowhere, so an empty page never stands in
/// for a file.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L405-L460
fn address(
    index: &logseq_gardener_sdk::index::GardenIndex,
    root: &std::path::Path,
    name: Option<&str>,
    uuid: Option<&str>,
) -> Option<(std::path::PathBuf, String)> {
    if let Some(uuid) = uuid {
        let block = index.block(&uuid.to_lowercase())?;
        let path = block.document.path().to_path_buf();
        let title = block.document.title.clone().unwrap_or_default();
        return Some((path, title));
    }
    let name = name?;
    let formats = index.journal_formats();
    let journal = logseq_gardener_sdk::journals::parse_journal_reference(name.trim(), formats)
        .filter(|date| {
            index.settings().features.journals
                && logseq_gardener_sdk::page_names::lookup_key(&index.journal_title(*date))
                    == logseq_gardener_sdk::page_names::lookup_key(name)
        });
    let Some(found) = pages::find(index, name, clock::today()) else {
        if let Some(date) = journal {
            return Some((
                index.journal_destination(date).path,
                index.journal_title(date),
            ));
        }
        let title = name.trim();
        let path = index.new_page_path(title)?;
        if title.is_empty() || root.join(&path).exists() {
            return None;
        }
        return Some((path, title.to_owned()));
    };
    let title = found.page["originalName"].as_str()?.to_owned();
    // A page with a file is that file, even when others share its title.
    let path = match (found.file, journal) {
        (Some(file), _) => file,
        (None, Some(date)) => index.journal_destination(date).path,
        (None, None) => {
            index
                .destinations(&Target::Page(name.to_owned()))
                .into_iter()
                .next()?
                .path
        }
    };
    Some((path, title))
}

fn visit(hub: &mut Hub, page: VisitPage, block: Option<VisitBlock>, zoom: bool) {
    let Some(live) = &hub.shared.live else {
        return;
    };
    let leader = live.leader;
    if !live.following || !hub.sessions.contains_key(&leader) {
        return;
    }
    // The line counts in the text of the version the browser shows, so the cursor moves only
    // when the leader's buffer holds that text: a newer version, or another editor's unsaved
    // text, may start another block at that line.
    let selection = match (&page, block) {
        (VisitPage::File(path), Some(block)) => live
            .pages
            .get(path)
            .filter(|page| page.number == block.version)
            .and_then(|page| page.from.as_ref())
            .and_then(|(session, uri, _)| hub.sessions.get(session)?.buffers.get(uri))
            .filter(|text| {
                hub.sessions.get(&leader).is_some_and(|session| {
                    session
                        .uris_of(path)
                        .iter()
                        .any(|uri| session.buffers.get(uri) == Some(*text))
                })
            })
            .and_then(|text| block_start(text, block.line)),
        _ => None,
    };
    if zoom {
        let VisitPage::File(path) = page else {
            return;
        };
        if block.is_some() && selection.is_none() {
            return;
        }
        let line = selection.map(|range| range.start.line + 1);
        hub.view(leader, |server| {
            let uri = server.session.paths.uri(&path);
            let mut params = json!({ "textDocument": { "uri": uri } });
            if let Some(line) = line {
                params["line"] = json!(line);
            }
            server.request_raw(ZOOM_REQUEST, params);
        });
        return;
    }
    hub.view(leader, |server| {
        let path = match page {
            VisitPage::File(path) => path,
            VisitPage::Title(title) => {
                let Some(destination) = server
                    .shared
                    .index
                    .destinations(&Target::Page(title))
                    .into_iter()
                    .next()
                else {
                    return;
                };
                destination.path
            }
        };
        if let Err(error) = commands::show_document_at(server, &path, selection) {
            server.log(&format!(
                "the live view cannot open {}: {}",
                path.display(),
                error.message
            ));
        }
    });
}

/// A plugin's `host.createPage` call, with Logseq's arguments.
struct NewPage<'a> {
    name: &'a str,
    properties: &'a [(String, Value)],
    redirect: bool,
    format: Option<&'a str>,
}

/// Make a page as Logseq 0.10.15's `createPage` does, and answer with the page, or `null`, and
/// with the new page's file and title when the browser should go to it. A name that finds a
/// page answers with that page and changes nothing, as Logseq's `get-page` finds the name as
/// given. Otherwise the cleaned title's page is made: one that already has a file is left as it
/// is and opened with `redirect`, as `create!` changes only an empty page. For any other page
/// the file is written when the call gives properties, as Logseq writes it shortly after, and
/// read into the index at once. With `redirect`, the editor that leads the view opens the
/// file, as a click on a link to the page does. Nothing is written over a file or a buffer.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L555-L570
fn create_page(hub: &mut Hub, call: &NewPage) -> (Value, Option<(std::path::PathBuf, String)>) {
    let refused = (Value::Null, None);
    let today = clock::today();
    let title = pages::created_title(call.name);
    let index = &hub.shared.index;
    if let Some(found) = pages::find(index, call.name, today) {
        return (found.page, None);
    }
    if title.is_empty()
        || call
            .format
            .is_some_and(|format| !format.eq_ignore_ascii_case("markdown"))
    {
        return refused;
    }
    // A cleaned name, such as `[[Fruit]]`, can name a page that has a file: Logseq's `create!`
    // leaves it as it is and still goes to it.
    if let Some(found) = pages::find(index, &title, today)
        && let Some(file) = found.file
    {
        if call.redirect {
            visit(hub, VisitPage::File(file.clone()), None, false);
            return (found.page, Some((file, title)));
        }
        return (found.page, None);
    }
    let Some(path) = index.new_page_path(&title) else {
        return refused;
    };
    let root = hub.shared.paths.root().to_path_buf();
    let held = hub
        .sessions
        .values()
        .any(|session| !session.uris_of(&path).is_empty());
    if held || root.join(&path).exists() {
        return refused;
    }
    let lines = pages::property_lines(call.properties);
    if let Some(text) = pages::new_page_text(&lines) {
        let file = root.join(&path);
        let written = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&file)
            })
            .and_then(|mut out| std::io::Write::write_all(&mut out, text.as_bytes()));
        if let Err(error) = written {
            hub.view(hub.first(), |server| {
                server.log(&format!(
                    "the live view cannot write {}: {error}",
                    path.display()
                ));
            });
            return refused;
        }
        hub.view(hub.first(), |server| {
            crate::features::watch::changed(server, std::iter::once(file).collect());
        });
    }
    let page = pages::find(&hub.shared.index, &title, today).map_or_else(
        || pages::unwritten(&hub.shared.index, &title),
        |found| found.page,
    );
    if !call.redirect {
        return (page, None);
    }
    visit(hub, VisitPage::File(path.clone()), None, false);
    (page, Some((path, title)))
}

/// An empty range at the start of the text of the block on `line`, counted from 1, of `text`:
/// after its `- ` marker, or on a lone `-`. `None` when the line is past the end of the text.
fn block_start(text: &str, line: usize) -> Option<Range> {
    let text_line = text.lines().nth(line.checked_sub(1)?)?;
    let rest = text_line.trim_start_matches([' ', '\t']);
    let indent = text_line.len() - rest.len();
    // The indent and the marker are ASCII, so the column is the same in every encoding.
    let column = indent + if rest.starts_with("- ") { 2 } else { 0 };
    let at = lsp_types::Position::new(u32::try_from(line - 1).ok()?, u32::try_from(column).ok()?);
    Some(Range::new(at, at))
}

/// Set the fold of the block on `line` and of each block on `others` in the version the
/// browser names, in one edit, through the same path as an edit of the block's text. Blocks
/// that already have the fold land at once, since no change would come to settle them.
fn fold(
    hub: &mut Hub,
    path: &std::path::Path,
    line: usize,
    others: Vec<usize>,
    version: i32,
    collapsed: bool,
    reply: &mpsc::Sender<Value>,
) {
    let text = match block_text(hub, path, line, version, None) {
        Ok(text) => text,
        Err(result) => {
            let _ = reply.send(json!({ "result": result }));
            return;
        }
    };
    if let Err(result) = send_edit(
        hub,
        path,
        Edit {
            line,
            version,
            content: &text,
            action: &EditAction::Fold { collapsed, others },
            ids: Vec::new(),
        },
        reply.clone(),
    ) {
        let _ = reply.send(json!({ "result": result }));
    }
}

/// The editor behind the page's latest version, when the browser names that version: its
/// session, the buffer's URI and the buffer's version. `closed` when no editor has the page
/// open, and `stale` when the browser names an older version or one whose editor closed the
/// page since.
fn behind(
    hub: &Hub,
    path: &std::path::Path,
    version: i32,
) -> Result<(u32, String, i32), &'static str> {
    let live = hub.shared.live.as_ref().ok_or("closed")?;
    let page = live.pages.get(path).ok_or("closed")?;
    if page.number != version {
        return Err("stale");
    }
    page.from.clone().ok_or("stale")
}

/// The line, counted from 1, and the version of the block on `line` of page version
/// `version` in the page's latest version, followed through the changes since, as a plugin's
/// block name follows its block. `stale` when a change since touched the block, or when the
/// page's history no longer holds every change since `version`.
fn followed(
    hub: &Hub,
    path: &std::path::Path,
    line: usize,
    version: i32,
) -> Result<(usize, i32), &'static str> {
    let live = hub.shared.live.as_ref().ok_or("closed")?;
    let page = live.pages.get(path).ok_or("closed")?;
    if version == page.number {
        return Ok((line, version));
    }
    let first = page.history.front().map_or(i32::MAX, |(number, _)| *number);
    if version > page.number || version + 1 < first {
        return Err("stale");
    }
    let mut at = line.checked_sub(1).ok_or("stale")?;
    for (_, steps) in page.history.iter().filter(|(number, _)| *number > version) {
        for step in steps {
            at = history::follow(at, step).ok_or("stale")?;
        }
    }
    // A line that a code fence above it took in is no longer a block of its own.
    let (session, uri, _) = page.from.as_ref().ok_or("stale")?;
    let text = hub
        .sessions
        .get(session)
        .and_then(|session| session.buffers.get(uri))
        .ok_or("closed")?;
    if !history::starts_block(&blocks::shown_text(text), at) {
        return Err("stale");
    }
    Ok((at + 1, page.number))
}

fn block_text(
    hub: &mut Hub,
    path: &std::path::Path,
    line: usize,
    version: i32,
    outline: Option<&[usize]>,
) -> Result<String, String> {
    let (session, uri, _) = behind(hub, path, version).map_err(str::to_owned)?;
    let text = hub
        .sessions
        .get(&session)
        .and_then(|session| session.buffers.get(&uri))
        .ok_or("closed")?;
    let text = &*blocks::shown_text(text);
    if let Some(lines) = outline {
        let starts: Vec<usize> = std::iter::once(line).chain(lines.iter().copied()).collect();
        return blocks::outline_text(text, &starts).ok_or_else(|| "stale".to_owned());
    }
    blocks::own_lines(text, line)
        .map(|own| own.text)
        .ok_or_else(|| "stale".to_owned())
}

/// The page `name` finds and, with `blocks`, its blocks as a tree, as `host.getPage` and
/// `host.getPageBlocksTree` return them. The page the live view shows, `source`, is read from
/// the buffer of the editor that made its latest version, so each block's name carries a line
/// of that version; any other page is read from the index, which holds each open buffer's
/// unsaved text.
fn page(hub: &Hub, name: &str, blocks: bool, source: Option<&std::path::Path>) -> Value {
    let index = &hub.shared.index;
    let Some(found) = pages::find(index, name, crate::clock::today()) else {
        return json!({ "page": null, "blocks": null });
    };
    if !blocks {
        return json!({ "page": found.page });
    }
    let Some(file) = &found.file else {
        return json!({ "page": found.page, "blocks": [] });
    };
    let shown = (source == Some(file.as_path()))
        .then(|| {
            let live = hub.shared.live.as_ref()?;
            let page = live.pages.get(file)?;
            let (session, uri, _) = page.from.as_ref()?;
            let text = hub.sessions.get(session)?.buffers.get(uri)?;
            Some((blocks::shown_text(text).into_owned(), page.number))
        })
        .flatten();
    let (text, version) = match shown {
        Some((text, version)) => (text, Some(version)),
        None => match index.document(file) {
            Some(document) => (document.source().to_owned(), None),
            None => return json!({ "page": found.page, "blocks": [] }),
        },
    };
    let tree: Vec<Value> = pages::tree(&text)
        .iter()
        .map(|block| block.value(version))
        .collect();
    json!({ "page": found.page, "blocks": tree })
}

/// The block a plugin's `host.getBlock` names, as `ToMain::BlockTree` says, in the shape
/// `host.getPageBlocksTree` gives a block plus its page's name, and the blocks before and
/// after it under the same parent, as Logseq 0.10.15's `getBlock`, `getPreviousSiblingBlock`
/// and `getNextSiblingBlock` find them. A uuid finds the block through the garden index,
/// which holds each open buffer's unsaved text; a line follows the block through the shown
/// page's changes since its version. The shown page is read from the buffer of the editor
/// that made its latest version, so its blocks carry lines.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api/block.cljs#L11-L28
fn block_tree(
    hub: &Hub,
    uuid: Option<&str>,
    line: Option<(usize, i32)>,
    source: Option<&std::path::Path>,
) -> Value {
    let none = json!({ "block": null, "previous": null, "next": null });
    let index = &hub.shared.index;
    let uuid = uuid.map(|uuid| uuid.trim().to_lowercase());
    let (path, line) = match (&uuid, line, source) {
        (Some(uuid), _, _) => match index.block(uuid) {
            Some(block) => (block.document.path().to_path_buf(), None),
            None => return none,
        },
        (None, Some((line, version)), Some(source)) => match followed(hub, source, line, version) {
            Ok((line, _)) => (source.to_path_buf(), Some(line)),
            Err(_) => return none,
        },
        _ => return none,
    };
    let shown = (source == Some(path.as_path()))
        .then(|| {
            let live = hub.shared.live.as_ref()?;
            let page = live.pages.get(&path)?;
            let (session, uri, _) = page.from.as_ref()?;
            let text = hub.sessions.get(session)?.buffers.get(uri)?;
            Some((blocks::shown_text(text).into_owned(), page.number))
        })
        .flatten();
    let Some(document) = index.document(&path) else {
        return none;
    };
    let (text, version) = match shown {
        Some((text, version)) => (text, Some(version)),
        None => (document.source().to_owned(), None),
    };
    let title = document.title.clone().unwrap_or_default();
    let page = json!({
        "name": logseq_gardener_sdk::page_names::lookup_key(&title),
        "originalName": title,
    });
    let tree = pages::tree(&text);
    let hit = |block: &pages::TreeBlock| match (&uuid, line) {
        (Some(uuid), _) => block.uuid.as_ref() == Some(uuid),
        (None, Some(line)) => block.line == Some(line),
        _ => false,
    };
    let Some((siblings, at)) = locate(&tree, &hit) else {
        return none;
    };
    let value = |block: Option<&pages::TreeBlock>| {
        block.map_or(Value::Null, |block| {
            let mut value = block.value(version);
            value["page"] = page.clone();
            value
        })
    };
    json!({
        "block": value(siblings.get(at)),
        "previous": value(at.checked_sub(1).and_then(|at| siblings.get(at))),
        "next": value(siblings.get(at + 1)),
    })
}

/// The list of blocks that holds the first block `hit` accepts, in a page's tree, and the
/// block's place in it.
fn locate<'a>(
    list: &'a [pages::TreeBlock],
    hit: &dyn Fn(&pages::TreeBlock) -> bool,
) -> Option<(&'a [pages::TreeBlock], usize)> {
    list.iter().enumerate().find_map(|(at, block)| {
        if hit(block) {
            Some((list, at))
        } else {
            locate(&block.children, hit)
        }
    })
}

/// The blocks the export dialog names: the block on `line` and those on `lines`, of page
/// version `version`.
struct ExportAt<'a> {
    line: usize,
    lines: &'a [usize],
    version: i32,
}

/// The selected blocks with their children, as Logseq's Copy / Export as.. writes them, from
/// the text the browser shows. Block references and embeds read the garden index. The
/// blocks keep their `id::` lines, as Logseq's block text does.
fn exported(
    hub: &mut Hub,
    path: &std::path::Path,
    at: &ExportAt,
    format: ExportFormat,
    options: &ExportOptions,
) -> Result<String, String> {
    let (session, uri, _) = behind(hub, path, at.version).map_err(str::to_owned)?;
    let text = hub
        .sessions
        .get(&session)
        .and_then(|session| session.buffers.get(&uri))
        .ok_or("closed")?;
    let text = blocks::shown_text(text).into_owned();
    let mut starts = Vec::new();
    // Where each line starts; the browser counts lines from 1.
    let line_starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    for &line in std::iter::once(&at.line).chain(at.lines) {
        let start = line
            .checked_sub(1)
            .and_then(|index| line_starts.get(index))
            .ok_or("stale")?;
        starts.push(*start);
    }
    let content = tree_content(&text, &starts).ok_or("stale")?;
    Ok(hub.view(session, |server| {
        export_blocks(&content, format, options, &server.shared.index)
    }))
}

/// Where the browser's block editor asks for completion: the block on `line` of page version
/// `version`, the editor's text, the caret in it, and the labels of the plugins' `/` commands.
struct Caret<'a> {
    line: usize,
    version: i32,
    content: &'a str,
    caret: usize,
    plugins: &'a [String],
}

/// The block editor's completion items, from the editor that made the version the browser
/// names, over that editor's text with the block holding `content`.
fn completion(hub: &mut Hub, path: &std::path::Path, at: &Caret) -> Result<Value, String> {
    let Caret {
        line,
        version,
        content,
        caret,
        plugins,
    } = *at;
    let (session, uri, _) = behind(hub, path, version).map_err(str::to_owned)?;
    if !hub.sessions.contains_key(&session) {
        return Err("stale".to_owned());
    }
    hub.view(session, |server| {
        let text = server.session.buffers.get(&uri).cloned().ok_or("closed")?;
        let text = blocks::shown_text(&text);
        complete::items(server, &uri, &text, line, content, caret, plugins)
            .ok_or_else(|| "stale".to_owned())
    })
}

/// An edit from the browser's block editor: the block on `line` of page version `version`,
/// its new text, the outline action, and the new block ids of the references it chose.
struct Edit<'a> {
    line: usize,
    version: i32,
    content: &'a str,
    action: &'a EditAction,
    ids: Vec<IdWrite>,
}

/// Send the edit to the editor that made the version the browser names, or answer why not.
/// An edit that changes nothing lands at once, since no change would come to settle it.
///
/// Each new block id whose `((id))` the edit's text holds is written too: on the same page in
/// the same buffer edit, so the edit doesn't make itself stale, and on another page after the
/// edit is sent, as `lsg.writeBlockId` writes it from Neovim.
fn send_edit(
    hub: &mut Hub,
    path: &std::path::Path,
    edit: Edit<'_>,
    reply: mpsc::Sender<Value>,
) -> Result<(), &'static str> {
    let Edit {
        line,
        version,
        content,
        action,
        ids,
    } = edit;
    let (session, uri, buffer_version) = behind(hub, path, version)?;
    if !hub.sessions.contains_key(&session) {
        return Err("stale");
    }
    let rest = match action {
        EditAction::Split { rest, .. } => rest.as_str(),
        _ => "",
    };
    let (here, elsewhere): (Vec<IdWrite>, Vec<IdWrite>) = ids
        .into_iter()
        .filter(|write| {
            let reference = format!("(({}))", write.id);
            content.contains(&reference) || rest.contains(&reference)
        })
        .partition(|write| write.path == path);
    // One write per block: the browser gives a block chosen twice the id of its first choice.
    let elsewhere = one_per_block(elsewhere);
    hub.view(session, |server| {
        let text = server.session.buffers.get(&uri).cloned().ok_or("closed")?;
        // Neovim drops an edit made against an older version, so it is not sent.
        if server.session.versions.get(&uri) != Some(&buffer_version) {
            return Err("stale");
        }
        // An empty page is planned as one empty block, and sent as its difference from `text`.
        let (base, line, refused) = with_ids(&blocks::shown_text(&text), line, &here);
        if refused > 0 {
            server.show(
                MessageType::WARNING,
                &format!(
                    "lsg lsp wrote no id in {}: a referenced block changed or already has an id. \
                     The reference names an id no block writes yet.",
                    path.display()
                ),
            );
        }
        let join = match action {
            EditAction::Backspace => Some(blocks::Join::Backspace),
            EditAction::Delete => Some(blocks::Join::Delete),
            _ => None,
        };
        let outline_action = |action: &EditAction| match action {
            EditAction::Split { rest, child } => blocks::Action::Split {
                rest: rest.clone(),
                child: *child,
            },
            EditAction::Indent => blocks::Action::Indent,
            EditAction::Move(up) => blocks::Action::Move { up: *up },
            EditAction::Outdent => blocks::Action::Outdent {
                logical: server.shared.index.settings().logical_outdenting,
            },
            _ => blocks::Action::Text,
        };
        let mut label = String::new();
        let mut clipboard = None;
        let (new, focus, caret) = if let EditAction::References { copied, others } = action {
            let (new, text) = with_references(server, path, &base, line, others, *copied)?;
            clipboard = Some(text);
            label = if *copied == Copied::Embeds {
                "Copy block embed"
            } else {
                "Copy block ref"
            }
            .to_owned();
            (new, None, None)
        } else if let EditAction::NumberList(others) = action {
            let (new, title) = number_listed(&base, line, others)?;
            label = title;
            (new, None, None)
        } else if let EditAction::Heading { to, others } = action {
            let (new, title) = with_headings(&base, line, others, *to)?;
            label = title;
            (new, None, None)
        } else if let EditAction::BackgroundColor { color, others } = action {
            let starts: Vec<usize> = std::iter::once(line)
                .chain(others.iter().copied())
                .collect();
            label = if color.is_some() {
                "Set background color"
            } else {
                "Remove background color"
            }
            .to_owned();
            (
                blocks::color_all(&base, &starts, *color).ok_or("stale")?,
                None,
                None,
            )
        } else if let EditAction::Template {
            name,
            including_parent,
        } = action
        {
            if server.shared.index.has_template(name) {
                return Err("exists");
            }
            label = "Make a Template".to_owned();
            (
                blocks::with_template(&base, line, name, *including_parent).ok_or("stale")?,
                None,
                None,
            )
        } else if let EditAction::Public(public) = action {
            label = if *public {
                "Make public"
            } else {
                "Make private"
            }
            .to_owned();
            (page_menu::with_public(&base, *public), None, None)
        } else if let EditAction::Card(others) = action {
            let starts: Vec<usize> = std::iter::once(line)
                .chain(others.iter().copied())
                .collect();
            label = "Make a Flashcard".to_owned();
            (blocks::card_all(&base, &starts).ok_or("stale")?, None, None)
        } else if let EditAction::Selected { last, action } = action {
            let (new, focus) =
                blocks::shift_run(&base, line, *last, &outline_action(action)).ok_or("stale")?;
            (new, Some(focus), None)
        } else if let EditAction::Drop {
            others, target, to, ..
        } = action
        {
            let starts: Vec<usize> = std::iter::once(line)
                .chain(others.iter().copied())
                .collect();
            let (new, focus) = blocks::drop_blocks(&base, &starts, *target, *to).ok_or("stale")?;
            (new, Some(focus), None)
        } else if let EditAction::Insert(place) = action {
            let (new, line) = blocks::insert(&base, line, content, *place).ok_or("stale")?;
            (new, Some(line), None)
        } else if let EditAction::Batch { to, tree, keep_ids } = action {
            if *keep_ids {
                let mut seen = blocks::ids(&base);
                for id in tree.iter().flat_map(|(_, content)| blocks::ids(content)) {
                    if seen.contains(&id) {
                        return Err("refused");
                    }
                    seen.push(id);
                }
            }
            label = "Insert blocks".to_owned();
            let (new, line) = blocks::insert_tree(&base, line, tree, *to).ok_or("stale")?;
            (new, Some(line), None)
        } else if let EditAction::Paste(pasted) = action {
            let (new, line) = blocks::paste(&base, line, content, pasted).ok_or("stale")?;
            (new, Some(line), None)
        } else if let EditAction::Remove(others) = action {
            let starts: Vec<usize> = std::iter::once(line)
                .chain(others.iter().copied())
                .collect();
            (
                blocks::remove_all(&base, &starts).ok_or("stale")?,
                None,
                None,
            )
        } else if let EditAction::Fold { collapsed, others } = action {
            let (typed, focus) =
                blocks::plan(&base, line, content, &blocks::Action::Text).ok_or("stale")?;
            let starts: Vec<usize> = std::iter::once(line)
                .chain(others.iter().copied())
                .collect();
            (
                blocks::fold_all(&typed, &starts, *collapsed).ok_or("stale")?,
                Some(focus),
                None,
            )
        } else if let EditAction::CycleSelected(others) = action {
            let starts: Vec<usize> = std::iter::once(line)
                .chain(others.iter().copied())
                .collect();
            let (new, title) = cycled_all(server, &base, &starts)?;
            label = title;
            (new, None, None)
        } else if let EditAction::Command { caret, label } = action {
            let (new, focus, caret) =
                complete::run(server, &uri, &base, line, content, *caret, label).ok_or("stale")?;
            (new, Some(focus), Some(caret))
        } else if let Some(key) = join {
            let joined = blocks::join(&base, line, content, key).ok_or("stale")?;
            (joined.text, joined.line, joined.caret)
        } else {
            let (new, focus) =
                blocks::plan(&base, line, content, &outline_action(action)).ok_or("stale")?;
            (new, Some(focus), None)
        };
        let new = if let EditAction::Cycle = action {
            let (new, title) = cycled(server, &new, line)?;
            label = title;
            new
        } else {
            new
        };
        let change = blocks::change(&text, &new);
        let (confirm, written, end) = blocks::confirmation(&new, change.line, &change.text);
        let first = u32::try_from(confirm).unwrap_or(u32::MAX);
        let focus = focus.map(|focus| u32::try_from(focus - 1).unwrap_or(u32::MAX));
        if change.text == text[change.start..change.end] {
            let mut answer = json!({ "result": "landed", "version": version });
            if let Some(focus) = focus {
                answer["line"] = json!(focus + 1);
            }
            if let Some(text) = &clipboard {
                answer["text"] = json!(text);
            }
            let _ = reply.send(answer);
            return Ok(());
        }
        let lines = LineIndex::new(&text);
        let range = Range::new(
            server
                .session
                .encoding
                .position(&text, &lines, change.start),
            server.session.encoding.position(&text, &lines, change.end),
        );
        let edit = TextEdit {
            range,
            new_text: change.text.clone(),
        };
        let request =
            commands::edit_request(server, &uri, Some(buffer_version), vec![edit], &label)
                .map_err(|_| "refused")?;
        let Some(live) = &mut server.shared.live else {
            return Err("closed");
        };
        live.pending.push(Pending {
            session,
            uri,
            line: first,
            written,
            end,
            focus: focus.map(|focus| i64::from(focus) - i64::from(first)),
            caret,
            request,
            deadline: Instant::now() + EDIT_DEADLINE,
            reply,
            undo: false,
            clipboard,
        });
        write_elsewhere(server, elsewhere);
        Ok(())
    })
}

/// `text` after the block whose bullet is on `line`, counted from 1, moves to its next task
/// state, as `lsg.cycleTask` plans it but over `text`, which holds the block editor's text
/// before the index does, and the edit's title. `refused` when the block holds no text to
/// mark.
fn cycled(server: &Server, text: &str, line: usize) -> Result<(String, String), &'static str> {
    let own = blocks::own_lines(text, line).ok_or("stale")?;
    // Just after the bullet, which only this block's range holds.
    let bullet = own.start + text[own.start..].find('-').ok_or("stale")? + 1;
    let step = server
        .shared
        .index
        .next_task_state_in(text, bullet, clock::now())
        .map_err(|_| "refused")?;
    let mut new = text.to_owned();
    let mut replacements: Vec<_> = step.edits.iter().collect();
    replacements.sort_by_key(|replacement| replacement.range.start);
    for replacement in replacements.iter().rev() {
        new.replace_range(
            replacement.range.start..replacement.range.end,
            &replacement.text,
        );
    }
    Ok((new, step.title()))
}

/// Returns the text after each block whose bullet is on one of `lines`, counted from 1,
/// moves to its next task state from the marker it has, as Logseq's `cycle-todos!` cycles
/// the selected blocks, and the edit's title. A block whose own lines are all blank stays as
/// it is, as Logseq skips a block with empty content. Every other block is marked as the
/// block editor's `Mod+Enter` marks it. Fails with `stale` when a line starts no block, and
/// returns `text` unchanged when no block changes.
fn cycled_all(
    server: &Server,
    text: &str,
    lines: &[usize],
) -> Result<(String, String), &'static str> {
    let now = clock::now();
    let mut bullets = Vec::new();
    for &line in lines {
        let own = blocks::own_lines(text, line).ok_or("stale")?;
        if own.text.trim().is_empty() || bullets.contains(&own.start) {
            continue;
        }
        bullets.push(own.start);
    }
    // In the order of the document, as `TaskSteps` keeps its steps.
    bullets.sort_unstable();
    let mut steps = Vec::new();
    for start in bullets {
        // Just after the bullet, which only this block's range holds.
        let bullet = start + text[start..].find('-').ok_or("stale")? + 1;
        let step = server
            .shared
            .index
            .next_task_state_in(text, bullet, now)
            .map_err(|_| "refused")?;
        steps.push(step);
    }
    let mut replacements: Vec<_> = steps.iter().flat_map(|step| &step.edits).collect();
    replacements.sort_by_key(|replacement| replacement.range.start);
    let mut new = text.to_owned();
    for replacement in replacements.iter().rev() {
        new.replace_range(
            replacement.range.start..replacement.range.end,
            &replacement.text,
        );
    }
    let title = TaskSteps { steps }.title();
    Ok((new, title))
}

/// The byte offsets of the bullet lines of the blocks on `line` and on `others`, counted
/// from 1, in that order without repeats. `stale` when a line starts no block.
fn bullet_starts(text: &str, line: usize, others: &[usize]) -> Result<Vec<usize>, &'static str> {
    let mut starts = Vec::new();
    for &at in std::iter::once(&line).chain(others) {
        let start = blocks::own_lines(text, at).ok_or("stale")?.start;
        if !starts.contains(&start) {
            starts.push(start);
        }
    }
    Ok(starts)
}

/// `text` with an `id::` line on each of the blocks on `line` and on `others` that has none,
/// and the text Logseq's menus copy for them, as `copied` says. The block menu's reference
/// names the block on `line` alone. The ids come from the index, which holds the buffer's text when the browser names
/// the page's latest version; other text in the index answers `stale`.
fn with_references(
    server: &Server,
    path: &std::path::Path,
    text: &str,
    line: usize,
    others: &[usize],
    copied: Copied,
) -> Result<(String, String), &'static str> {
    let starts = bullet_starts(text, line, others)?;
    let found = server
        .shared
        .index
        .block_references_at(path, text, &starts)
        .map_err(|_| "stale")?;
    let mut writes: Vec<(usize, &str)> = found
        .writes()
        .map(|write| (write.insert_at, write.text.as_str()))
        .collect();
    // From the end, so each offset still counts in the text before it.
    writes.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let mut new = text.to_owned();
    for (at, written) in writes {
        new.insert_str(at, written);
    }
    let text = match copied {
        Copied::Reference => found
            .blocks
            .first()
            .map(|(reference, _)| reference.reference())
            .ok_or("stale")?,
        Copied::References => found.references(),
        Copied::Embeds => found.embeds(),
    };
    Ok((new, text))
}

/// `text` with the numbered list turned on or off for the blocks on `line` and on `others`,
/// as `lsg.toggleNumberList` turns it for a range, and the edit's title.
fn number_listed(
    text: &str,
    line: usize,
    others: &[usize],
) -> Result<(String, String), &'static str> {
    let starts = bullet_starts(text, line, others)?;
    let steps =
        logseq_gardener_sdk::index::toggle_number_list_at(text, &starts).map_err(|_| "stale")?;
    let mut new = text.to_owned();
    for edit in steps.edits.iter().rev() {
        new.replace_range(edit.range.start..edit.range.end, &edit.text);
    }
    Ok((new, steps.title()))
}

/// `text` with the heading `to` set on the blocks on `line` and on `others`, as
/// `lsg.setHeading` sets it for a range, and the edit's title. `text` comes back unchanged
/// when no block changes, as Logseq's heading menu changes nothing then.
fn with_headings(
    text: &str,
    line: usize,
    others: &[usize],
    to: Option<logseq_gardener_sdk::index::Heading>,
) -> Result<(String, String), &'static str> {
    use logseq_gardener_sdk::index::HeadingRefusal;
    let starts = bullet_starts(text, line, others)?;
    let steps = match logseq_gardener_sdk::index::set_headings_at(text, &starts, to) {
        Ok(steps) => steps,
        Err(HeadingRefusal::NoBlock | HeadingRefusal::NoDocument) => return Err("stale"),
        Err(_) => return Ok((text.to_owned(), String::new())),
    };
    let mut new = text.to_owned();
    for edit in steps.steps.iter().flat_map(|step| &step.edits).rev() {
        new.replace_range(edit.range.start..edit.range.end, &edit.text);
    }
    Ok((new, steps.title()))
}

/// The writes with the first one for each block.
fn one_per_block(writes: Vec<IdWrite>) -> Vec<IdWrite> {
    let mut seen = std::collections::BTreeSet::new();
    writes
        .into_iter()
        .filter(|write| seen.insert((write.path.clone(), write.block_start)))
        .collect()
}

/// `text` with an `id::` line for each write that `id_line_edit` accepts on it, `line`, the
/// edited block's bullet line, moved down by the lines written above it, and the number of
/// writes left out: a write whose block changed, already has an id, or would land inside
/// the edited block's own lines. A second write for the same block is not counted.
fn with_ids(text: &str, line: usize, writes: &[IdWrite]) -> (String, usize, usize) {
    let Some(own) = blocks::own_lines(text, line) else {
        return (text.to_owned(), line, writes.len());
    };
    let writes = one_per_block(writes.to_vec());
    let mut lines: Vec<(usize, String)> = writes
        .iter()
        .filter_map(|write| {
            id_line_edit(text, write.block_start, &write.first_line, &write.id).ok()
        })
        .filter(|(at, _)| *at <= own.start || *at >= own.end)
        .collect();
    let refused = writes.len() - lines.len();
    // From the end, so each offset still counts in the text before it.
    lines.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let mut new = text.to_owned();
    let mut moved = 0;
    for (at, written) in lines {
        if at <= own.start {
            moved += written.matches('\n').count();
        }
        new.insert_str(at, &written);
    }
    (new, line + moved, refused)
}

/// Write the `id::` line of each block on another page that the edit's references chose.
/// A refusal shows in the editor as it does for Neovim's own completion, and leaves the edit.
fn write_elsewhere(server: &mut Server, writes: Vec<IdWrite>) {
    for write in writes {
        let _ = commands::write_id_line(
            server,
            write.path,
            write.block_start,
            write.first_line,
            write.id,
        );
    }
}

#[cfg(test)]
mod id_tests {
    use super::*;

    fn write(start: usize, first: &str, id: &str) -> IdWrite {
        IdWrite {
            path: "pages/Fruit.md".into(),
            block_start: start,
            first_line: first.to_owned(),
            id: id.to_owned(),
        }
    }

    #[test]
    fn ids_above_and_below_move_the_block_and_a_block_chosen_twice_gains_one_id() {
        let text = "- a\n- b\n- c\n";
        let writes = [write(0, "a", "A"), write(8, "c", "C"), write(8, "c", "D")];
        let (new, line, refused) = with_ids(text, 2, &writes);
        assert_eq!(new, "- a\n  id:: A\n- b\n- c\n  id:: C\n");
        assert_eq!(line, 3);
        assert_eq!(refused, 0);
    }

    #[test]
    fn a_changed_block_is_counted_as_refused() {
        let (new, line, refused) = with_ids("- a\n- b\n", 2, &[write(0, "x", "X")]);
        assert_eq!((new.as_str(), line, refused), ("- a\n- b\n", 2, 1));
    }
}
