//! The live view's connections: pages and their files from the site thread, a stream of
//! updates per page, and a block's text and edits from the language server's main loop.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::time::Duration;

use logseq_gardener_sdk::block_export::{ExportFormat, ExportOptions, IndentStyle};
use logseq_gardener_sdk::index::Heading;
use logseq_gardener_sdk::site::Answer;
use logseq_gardener_sdk::site::serving::{content_type, percent_decode};
use serde::Deserialize;
use serde_json::{Value, json};

use super::blocks;
use super::complete::IdWrite;
use super::page_menu::PageItem;
use super::site::ToSite;

/// How often an idle update stream writes a comment, so a closed tab ends its thread.
const KEEP_ALIVE: Duration = Duration::from_secs(15);

/// The longest request body the view reads: an edit of one block.
const MAX_BODY: usize = 1 << 20;

/// What a connection asks the language server's main loop.
pub(crate) enum ToMain {
    /// The own text of the block on `line` of the buffer of `path`, when the buffer is at
    /// `version`. With `outline`, the bullet lines of the other selected blocks, the reply is
    /// instead the Markdown outline that the block and those blocks copy as. With `follow`, a
    /// block named in an older version is followed to the latest one first. The reply holds
    /// the text and the line and version it was read at.
    BlockText {
        path: PathBuf,
        line: usize,
        version: i32,
        outline: Option<Vec<usize>>,
        follow: bool,
        reply: Sender<Result<(String, usize, i32), String>>,
    },
    /// The page `name` finds, as a plugin's `host.getPage` reads it, and with `blocks` its
    /// blocks as a tree. `source` is the page the browser shows, whose blocks carry lines.
    Page {
        name: String,
        blocks: bool,
        source: Option<PathBuf>,
        reply: Sender<Value>,
    },
    /// The pages below the namespace `name`, as a plugin's `host.getPagesFromNamespace` lists
    /// them, or with `tree` as `host.getPagesTreeFromNamespace` nests them.
    Namespace {
        name: String,
        tree: bool,
        reply: Sender<Value>,
    },
    /// The block a plugin's `host.getBlock` names, with its children and the blocks beside it:
    /// the block whose `id::` is `uuid`, or the block on `line` of page version `version` of
    /// the page the browser shows, `source`. The reply is `{ block, previous, next }`.
    BlockTree {
        uuid: Option<String>,
        line: Option<(usize, i32)>,
        source: Option<PathBuf>,
        reply: Sender<Value>,
    },
    /// The block on `line` and the blocks on `lines` of the buffer of `path` at `version`, with
    /// their children, as Logseq's Copy / Export as.. writes them in `format`.
    Export {
        path: PathBuf,
        line: usize,
        version: i32,
        lines: Vec<usize>,
        format: ExportFormat,
        options: ExportOptions,
        reply: Sender<Result<String, String>>,
    },
    /// The completion items at UTF-16 unit `caret` of `content`, the unsaved text of the block
    /// editor of that block.
    Complete {
        path: PathBuf,
        line: usize,
        version: i32,
        content: String,
        caret: usize,
        /// The labels of the `/` commands the page's plugins registered.
        plugins: Vec<String>,
        reply: Sender<Result<Value, String>>,
    },
    /// Replace the own text of that block with `content` and then change the outline as
    /// `action` says; the reply is the edit's result. With `follow`, a block named in an older
    /// version is followed to the latest one first.
    Edit {
        path: PathBuf,
        line: usize,
        version: i32,
        follow: bool,
        content: String,
        action: EditAction,
        /// The new block ids of the references the editor's text holds.
        ids: Vec<IdWrite>,
        reply: Sender<Value>,
    },
    /// Check or uncheck the task of that block, as a click on its checkbox does; the reply is
    /// the edit's result.
    Check {
        path: PathBuf,
        line: usize,
        version: i32,
        reply: Sender<Value>,
    },
    /// The person clicked a link to this page in the browser, or a block of it: the editor that
    /// leads the view opens it while following is on, with the cursor on the block when the
    /// visit names one. With `true`, the person zoomed in the browser instead, into the block
    /// or out to the whole page, and the editor zooms the same way.
    Visit(VisitPage, Option<VisitBlock>, bool),
    /// The person pressed `g n`, `g p` or `g t` on `page`, the page the browser shows, if it
    /// is one: the reply is the journal's file and title, or `None` when journals are off.
    /// While following is on, the editor that leads the view opens the journal.
    Journal {
        page: Option<VisitPage>,
        step: JournalStep,
        reply: Sender<Option<(PathBuf, String)>>,
    },
    /// Undo the last change to the buffer of `path`, or redo it, in the editor that made
    /// `version`; the reply is the result.
    Undo {
        path: PathBuf,
        version: i32,
        redo: bool,
        reply: Sender<Value>,
    },
    /// The state of the page at `path` that labels the page items of More, or, with `item`,
    /// run that item through the editor that holds the page; the reply is the answer.
    PageMenu {
        path: PathBuf,
        item: Option<PageItem>,
        reply: Sender<Value>,
    },
    /// What renaming the page at `path` to `name` would do, or with `run`, rename it through
    /// the editor that holds the page; the reply is the answer, which after a rename names the
    /// file and title of the page the browser goes to. With `page`, a plugin's
    /// `host.renamePage` renames the page of that name, and `path` is the page the view shows.
    Rename {
        path: PathBuf,
        page: Option<String>,
        name: String,
        run: bool,
        reply: Sender<Value>,
    },
    /// Make the page `name`, as a plugin's `host.createPage` asks: answer with the page `name`
    /// finds, or write the new page's file when `properties` give it one, and open the page
    /// in the editor that leads the view with `redirect`. The reply is the page, or `null`,
    /// and the new page's file and title when the browser should go to it.
    CreatePage {
        name: String,
        properties: Vec<(String, Value)>,
        redirect: bool,
        format: Option<String>,
        reply: Sender<(Value, Option<(PathBuf, String)>)>,
    },
    /// Where a plugin's `host.openPage` or `host.openInSidebar` goes: the page `name` finds, as
    /// `host.getPage` finds it, or the page that holds the block whose `id::` is `uuid`. The
    /// reply is the destination's file, which may not exist yet, and the page's title, or
    /// `None` when the name or uuid finds nothing.
    Address {
        name: Option<String>,
        uuid: Option<String>,
        reply: Sender<Option<(PathBuf, String)>>,
    },
    /// Add `collapsed:: true` to that block and to the blocks on `lines`, or remove their
    /// `collapsed::` lines, in one edit; the reply is the edit's result.
    Fold {
        path: PathBuf,
        line: usize,
        lines: Vec<usize>,
        version: i32,
        collapsed: bool,
        reply: Sender<Value>,
    },
}

/// The journal key a person pressed: `g n`, `g p` or `g t`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum JournalStep {
    Next,
    Previous,
    Tomorrow,
}

/// A page a browser visits: its file, relative to the garden root, or the title of a page
/// with no file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum VisitPage {
    File(PathBuf),
    Title(String),
}

/// The block a person clicked: its first line, counted from 1, and the page version the browser
/// drew it from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(crate) struct VisitBlock {
    pub(crate) line: usize,
    pub(crate) version: i32,
}

/// What every connection thread shares.
#[derive(Clone)]
pub(crate) struct Shared {
    /// `127.0.0.1:PORT`, the only `Host` the view answers.
    pub(crate) host: String,
    pub(crate) token: String,
    pub(crate) root: PathBuf,
    pub(crate) site: Sender<ToSite>,
    pub(crate) main: crossbeam_channel::Sender<ToMain>,
}

/// Accept connections on `listener` and answer each on its own thread.
pub(crate) fn serve(listener: TcpListener, shared: Shared) {
    for stream in listener.incoming().flatten() {
        let shared = shared.clone();
        std::thread::spawn(move || {
            let _ = respond(stream, &shared);
        });
    }
}

/// A request's line, the headers the view reads and its body. A file the browser sends to
/// [`ASSET_ROUTE`] is left unread in `rest`, so it can be copied to disk as it arrives.
struct Request {
    method: String,
    path: String,
    query: String,
    host: Option<String>,
    token: Option<String>,
    body: Vec<u8>,
    length: Option<u64>,
    rest: Option<BufReader<TcpStream>>,
}

/// The route that takes a pasted or dropped file's bytes.
const ASSET_ROUTE: &str = "/_lsg/live/asset";

fn read_request(stream: &TcpStream) -> std::io::Result<Request> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut words = line.split_whitespace();
    let method = words.next().unwrap_or_default().to_owned();
    let target = words.next().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let (path, query) = (path.to_owned(), query.to_owned());
    let mut host = None;
    let mut token = None;
    let mut length = None;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? <= 2 {
            break;
        }
        let Some((name, value)) = header.split_once(':') else {
            continue;
        };
        let value = value.trim().to_owned();
        match name.trim().to_ascii_lowercase().as_str() {
            "host" => host = Some(value),
            "x-lsg-live-token" => token = Some(value),
            "content-length" => length = value.parse::<u64>().ok(),
            _ => {}
        }
    }
    if method == "POST" && path == ASSET_ROUTE {
        return Ok(Request {
            method,
            path,
            query,
            host,
            token,
            body: Vec::new(),
            length,
            rest: Some(reader),
        });
    }
    let size = usize::try_from(length.unwrap_or(0)).unwrap_or(MAX_BODY);
    let mut body = vec![0; size.min(MAX_BODY)];
    reader.read_exact(&mut body)?;
    Ok(Request {
        method,
        path,
        query,
        host,
        token,
        body,
        length,
        rest: None,
    })
}

fn query_value(query: &str, name: &str) -> Option<String> {
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
        .map(percent_decode)
}

fn respond(mut stream: TcpStream, shared: &Shared) -> std::io::Result<()> {
    let mut request = read_request(&stream)?;
    // Another host name means a page that resolved some other name to this address.
    if request.host.as_deref() != Some(shared.host.as_str()) && request.rest.is_some() {
        return refuse(&mut stream, &mut request, "403 Forbidden", b"wrong host\n");
    }
    let method = request.method.as_str();
    if request.host.as_deref() != Some(shared.host.as_str()) {
        return send(
            &mut stream,
            "403 Forbidden",
            "text/plain",
            b"wrong host\n",
            method,
        );
    }
    let route = request.path.trim_start_matches('/');
    match (method, route) {
        ("POST", "_lsg/live/edit") => edit(&mut stream, shared, &request),
        ("POST", "_lsg/live/check") => check(&mut stream, shared, &request),
        ("POST", "_lsg/live/fold") => fold(&mut stream, shared, &request),
        ("POST", "_lsg/live/undo") => undo(&mut stream, shared, &request),
        ("POST", "_lsg/live/visit") => visit(&mut stream, shared, &request),
        ("POST", "_lsg/live/journal") => journal(&mut stream, shared, &request),
        ("POST", "_lsg/live/complete") => complete(&mut stream, shared, &request),
        ("POST", "_lsg/live/asset") => asset(&mut stream, shared, &mut request),
        ("GET", "_lsg/live/block") => block_text(&mut stream, shared, &request),
        ("GET", "_lsg/live/export") => export(&mut stream, shared, &request),
        ("GET", "_lsg/live/block-tree") => block_tree(&mut stream, shared, &request),
        ("GET", "_lsg/live/page") => page(&mut stream, shared, &request),
        ("GET", "_lsg/live/namespace") => namespace(&mut stream, shared, &request),
        ("GET", "_lsg/live/address") => address(&mut stream, shared, &request),
        ("GET", "_lsg/live/configs") => configs(&mut stream, shared, &request),
        ("POST", "_lsg/live/create-page") => create_page(&mut stream, shared, &request),
        ("GET", "_lsg/live/page-menu") => page_menu(&mut stream, shared, &request, "GET"),
        ("POST", "_lsg/live/page-menu") => page_menu(&mut stream, shared, &request, "POST"),
        ("POST", "_lsg/live/rename") => rename(&mut stream, shared, &request),
        ("GET", "_lsg/live/events") => events(stream, shared, &request),
        ("GET" | "POST", "_lsg/live/settings") => settings(&mut stream, shared, &request),
        ("GET" | "HEAD", "_lsg/open") => open(&mut stream, shared, &request),
        ("GET" | "HEAD", "_lsg/live/host.mjs") => send(
            &mut stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            super::LIVE_HOST.as_bytes(),
            method,
        ),
        ("GET" | "HEAD", _) => file(&mut stream, shared, route, method),
        _ => send(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain",
            b"not allowed\n",
            method,
        ),
    }
}

fn authorized(request: &Request, shared: &Shared) -> bool {
    request.token.as_deref() == Some(shared.token.as_str())
}

/// What an edit from the browser does besides setting the block's text: the key the person
/// pressed in the block editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EditAction {
    Text,
    /// Enter, with the text after the cursor, and whether the new block is the block's first
    /// child because the browser is zoomed into the block.
    Split {
        rest: String,
        child: bool,
    },
    /// Tab.
    Indent,
    /// Shift+Tab.
    Outdent,
    /// Backspace at the start of the block.
    Backspace,
    /// Delete at the end of the block.
    Delete,
    /// A plugin's `host.insert`: a new block holding the request's `content`, placed next to
    /// the block.
    Insert(blocks::Place),
    /// A plugin's `host.insertBatch`: new blocks, each its depth below the tree's top and its
    /// text, placed next to the block, and whether an `id::` line in them must be new to the
    /// page.
    Batch {
        to: blocks::Batch,
        tree: Vec<(usize, String)>,
        keep_ids: bool,
    },
    /// A plugin's `host.remove`, or Backspace on the selected blocks: remove the block with
    /// its children, and each block on these other lines with its children.
    Remove(Vec<usize>),
    /// A paste that makes blocks, with the pasted text.
    Paste(String),
    /// `Mod+Shift+Up` (`true`) or `Mod+Shift+Down` (`false`).
    Move(bool),
    /// A `/` or `<` command that changes other blocks, picked in the menu: the command
    /// labelled `label` at UTF-16 unit `caret` of the request's `content`.
    Command {
        caret: usize,
        label: String,
    },
    /// Tab, Shift+Tab or a move key on the selected blocks, from the request's block to the
    /// block on `last`: `action` is [`EditAction::Indent`], [`EditAction::Outdent`] or
    /// [`EditAction::Move`], and no block's text changes.
    Selected {
        last: usize,
        action: Box<EditAction>,
    },
    /// `Mod+Enter` in the block editor: the block's next task state, after its new text.
    Cycle,
    /// `Mod+Up` (`collapsed`) or `Mod+Down`, or a fold request: the block's new text, then
    /// the fold of the block and of each block on `others`.
    Fold {
        collapsed: bool,
        others: Vec<usize>,
    },
    /// `Mod+Enter` on the selected blocks: the next task state of the request's block and of
    /// the block on each of these lines, each from the marker it has. No block's text changes
    /// otherwise.
    CycleSelected(Vec<usize>),
    /// Copy block ref or Copy block embed in the block menu or the selection's menu: an `id::`
    /// line on the request's block and on the block on each of these lines that has none, and
    /// the text to copy in the answer.
    References {
        copied: Copied,
        others: Vec<usize>,
    },
    /// Toggle number list in the block menu, on the request's block and these others.
    NumberList(Vec<usize>),
    /// Make a Flashcard in the block menu, on the request's block and these others.
    Card(Vec<usize>),
    /// A button of the block menu's heading row, on the request's block and these others:
    /// the heading it sets, or `None` for Remove heading.
    Heading {
        to: Option<Heading>,
        others: Vec<usize>,
    },
    /// A button of the block menu's color row, on the request's block and these others: one
    /// of Logseq's seven colors, or `None` for Remove background.
    BackgroundColor {
        color: Option<&'static str>,
        others: Vec<usize>,
    },
    /// Make a Template in the block menu: the template's name, trimmed, and whether the
    /// template takes in the block itself.
    Template {
        name: String,
        including_parent: bool,
    },
    /// Make public or Make private of the page menu: `public::` in the page's leading
    /// properties set to `true` or `false`.
    Public(bool),
    /// A drag of a block's bullet, dropped on the block on `target`: move the request's block
    /// and the block on each of `others`, with their children, to `to` of the target.
    /// A plugin's `moveBlock` sends it with `target_version`, the version the target's line
    /// belongs to, so the server can follow the target's name as it follows the block's.
    Drop {
        others: Vec<usize>,
        target: usize,
        target_version: Option<i32>,
        to: blocks::Drop,
    },
}

/// Logseq 0.10.15's built-in block colors, which its color row offers, as `ui/built-in-colors`
/// lists them.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L59-L66
pub(crate) const BACKGROUND_COLORS: [&str; 7] =
    ["yellow", "red", "pink", "green", "blue", "purple", "gray"];

/// What Copy block ref or Copy block embed copies, as Logseq 0.10.15 copies it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Copied {
    /// The block menu's Copy block ref, `copy-block-ref!`: `((id))` of one block.
    Reference,
    /// The selection menu's Copy block ref, `copy-block-refs`: a `- ((id))` line per block.
    References,
    /// Copy block embed in either menu: a `{{embed ((id))}}` per block.
    Embeds,
}

/// The body of an edit request. `action` is `text` when missing, and `rest` is the text after
/// the cursor for `split` and the pasted text for `paste`.
#[derive(Deserialize)]
struct EditBody {
    source: PathBuf,
    line: usize,
    version: i32,
    content: String,
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    rest: Option<String>,
    /// For `split`, whether the new block is the block's first child, which the browser asks
    /// for on the block it is zoomed into.
    #[serde(default)]
    child: bool,
    /// For `insert`, Logseq's `insertBlock` options.
    #[serde(default)]
    sibling: bool,
    #[serde(default)]
    before: bool,
    /// For `remove`, `cycle`, `references`, `embeds`, `number-list`, `card` and `drop`, the lines of
    /// the other selected blocks. A `cycle` with `lines`, even an empty list, acts on the
    /// selected blocks instead of the edited one.
    #[serde(default)]
    lines: Option<Vec<usize>>,
    /// For `indent`, `outdent`, `move-up` and `move-down`, the line of the last selected
    /// block, when the edit moves the selected blocks instead of the edited one.
    #[serde(default)]
    last: Option<usize>,
    /// The `write` of each block reference chosen in the editor.
    #[serde(default)]
    ids: Vec<IdWrite>,
    /// For `command`, the caret in `content` and the command's label.
    #[serde(default)]
    caret: Option<usize>,
    #[serde(default)]
    label: Option<String>,
    /// For `heading`, the heading to set: `1` to `6`, `auto` or `none`.
    #[serde(default)]
    heading: Option<String>,
    /// For `background-color`, the color to set: one of Logseq's seven or `none`.
    #[serde(default)]
    color: Option<String>,
    /// For `template`, the template's name.
    #[serde(default)]
    template: Option<String>,
    /// For `template`, `false` when the person turned off "Including the parent block in the
    /// template?".
    #[serde(default)]
    including_parent: Option<bool>,
    /// For `public`, whether to make the page public.
    #[serde(default)]
    public: Option<bool>,
    /// For `drop`, the line of the block the dragged blocks were dropped on, and where they go
    /// next to it: `top`, `sibling` or `nested`.
    #[serde(default)]
    target: Option<usize>,
    #[serde(default)]
    to: Option<String>,
    /// For `drop`, the version the target's line belongs to, when it differs from the
    /// request's `version`. It applies only with `follow`; without it the target's line is read
    /// in `version`.
    #[serde(default)]
    target_version: Option<i32>,
    /// For `batch`, the new blocks in the order they go in, each with its depth, and whether
    /// the plugin asked to keep their ids.
    #[serde(default)]
    tree: Option<Vec<TreeBlock>>,
    #[serde(default)]
    keep_ids: bool,
    /// Whether to follow a block named in an older version to the latest one, as a plugin's
    /// block names follow their blocks.
    #[serde(default)]
    follow: bool,
}

/// One block of a `batch` edit.
#[derive(Deserialize)]
struct TreeBlock {
    depth: usize,
    content: String,
}

/// The blocks of a `batch` edit with their depths, or `None` when they make no outline: none
/// at all, a first block below the top, or a block more than one level below the one before.
fn outline_tree(tree: &[TreeBlock]) -> Option<Vec<(usize, String)>> {
    let mut deepest = 0;
    let mut out = Vec::with_capacity(tree.len());
    for block in tree {
        if block.depth > deepest {
            return None;
        }
        deepest = block.depth + 1;
        out.push((block.depth, block.content.clone()));
    }
    (!out.is_empty()).then_some(out)
}

impl EditBody {
    fn action(&self) -> Option<EditAction> {
        let action = self.own_action()?;
        Some(match (self.last, &action) {
            (Some(last), EditAction::Indent | EditAction::Outdent | EditAction::Move(_)) => {
                EditAction::Selected {
                    last,
                    action: Box::new(action),
                }
            }
            (Some(_), _) => return None,
            (None, _) => action,
        })
    }

    fn own_action(&self) -> Option<EditAction> {
        Some(match self.action.as_deref() {
            None | Some("text") => EditAction::Text,
            Some("split") => EditAction::Split {
                rest: self.rest.clone().unwrap_or_default(),
                child: self.child,
            },
            Some("indent") => EditAction::Indent,
            Some("outdent") => EditAction::Outdent,
            Some("backspace") => EditAction::Backspace,
            Some("delete") => EditAction::Delete,
            Some("insert") => EditAction::Insert(blocks::Place::new(self.sibling, self.before)),
            Some("batch") => EditAction::Batch {
                to: match self.to.as_deref()? {
                    "after" => blocks::Batch::After,
                    "after-left" => blocks::Batch::AfterLeft,
                    "first-children" => blocks::Batch::FirstChildren,
                    "auto" => blocks::Batch::Auto,
                    _ => return None,
                },
                tree: outline_tree(self.tree.as_deref()?)?,
                keep_ids: self.keep_ids,
            },
            Some("remove") => EditAction::Remove(self.lines.clone().unwrap_or_default()),
            Some("paste") => EditAction::Paste(self.rest.clone().unwrap_or_default()),
            Some("move-up") => EditAction::Move(true),
            Some("move-down") => EditAction::Move(false),
            Some("command") => EditAction::Command {
                caret: self.caret?,
                label: self.label.clone()?,
            },
            Some("cycle") => match &self.lines {
                Some(lines) => EditAction::CycleSelected(lines.clone()),
                None => EditAction::Cycle,
            },
            Some(item @ ("reference" | "references" | "embeds")) => EditAction::References {
                copied: match item {
                    "reference" => Copied::Reference,
                    "references" => Copied::References,
                    _ => Copied::Embeds,
                },
                others: self.lines.clone().unwrap_or_default(),
            },
            Some("number-list") => EditAction::NumberList(self.lines.clone().unwrap_or_default()),
            Some("card") => EditAction::Card(self.lines.clone().unwrap_or_default()),
            Some("template") => {
                let name = self.template.as_deref()?.trim();
                if name.is_empty() || name.contains(['\n', '\r']) {
                    return None;
                }
                EditAction::Template {
                    name: name.to_owned(),
                    including_parent: self.including_parent.unwrap_or(true),
                }
            }
            Some("heading") => EditAction::Heading {
                to: match self.heading.as_deref()? {
                    "none" => None,
                    word => Some(Heading::from_word(word)?),
                },
                others: self.lines.clone().unwrap_or_default(),
            },
            Some("background-color") => EditAction::BackgroundColor {
                color: match self.color.as_deref()? {
                    "none" => None,
                    color => Some(
                        *BACKGROUND_COLORS
                            .iter()
                            .find(|built_in| **built_in == color)?,
                    ),
                },
                others: self.lines.clone().unwrap_or_default(),
            },
            Some("public") => EditAction::Public(self.public?),
            Some("collapse") => EditAction::Fold {
                collapsed: true,
                others: Vec::new(),
            },
            Some("expand") => EditAction::Fold {
                collapsed: false,
                others: Vec::new(),
            },
            Some("drop") => EditAction::Drop {
                others: self.lines.clone().unwrap_or_default(),
                target: self.target?,
                target_version: self.target_version,
                to: match self.to.as_deref()? {
                    "top" => blocks::Drop::Top,
                    "sibling" => blocks::Drop::Sibling,
                    "nested" => blocks::Drop::Nested,
                    _ => return None,
                },
            },
            Some(_) => return None,
        })
    }
}

fn edit(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let parsed = serde_json::from_slice::<EditBody>(&request.body)
        .ok()
        .and_then(|body| body.action().map(|action| (body, action)));
    let Some((body, action)) = parsed else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad edit\n",
            "POST",
        );
    };
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::Edit {
        path: body.source,
        line: body.line,
        version: body.version,
        follow: body.follow,
        content: body.content,
        action,
        ids: body.ids,
        reply,
    });
    // The main loop settles every edit within its deadline; wait a little longer.
    let result = asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
        .unwrap_or_else(|| json!({ "result": "timeout" }));
    send(
        stream,
        "200 OK",
        "application/json",
        result.to_string().as_bytes(),
        "POST",
    )
}

/// Copy the file a browser pasted or dropped into the garden's `assets/` folder, named as
/// `lsg.addAsset` names a file, and answer with its `path` and its `link` from the page in the
/// query's `source`. The query's `name` is the file's name. Copies nothing without the token,
/// for a `source` that is absolute or leaves the garden, without a `name` or `Content-Length`,
/// or when the body ends early.
fn asset(stream: &mut TcpStream, shared: &Shared, request: &mut Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return refuse(stream, request, "403 Forbidden", b"no token\n");
    }
    let source = query_value(&request.query, "source").map(PathBuf::from);
    // A `:` would make a Windows drive path or stream name, so a name with one is refused;
    // a browser's file name never holds one.
    let name = query_value(&request.query, "name").filter(|name| {
        let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
        !base.is_empty() && !base.contains(':') && !base.chars().any(char::is_control)
    });
    let (Some(source), Some(name), Some(length)) = (source, name, request.length) else {
        return refuse(stream, request, "400 Bad Request", b"bad asset\n");
    };
    if !inside(&source) {
        return refuse(stream, request, "400 Bad Request", b"bad source\n");
    }
    let Some(rest) = request.rest.take() else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad asset\n",
            "POST",
        );
    };
    let mut body = Exact {
        inner: rest.take(length),
        left: length,
    };
    let millis = crate::clock::unix_millis();
    match crate::features::commands::copy_to_assets(&mut body, &shared.root, &name, millis) {
        Ok(path) => {
            let answer = json!({
                "path": path.to_string_lossy().replace('\\', "/"),
                "link": logseq_gardener_sdk::pasted_assets::pasted_link(&name, &source, &path),
            });
            send(
                stream,
                "200 OK",
                "application/json",
                answer.to_string().as_bytes(),
                "POST",
            )
        }
        Err(error) => {
            eprintln!("lsg lsp: the live view could not add {name} to assets/: {error}");
            send(
                stream,
                "500 Internal Server Error",
                "text/plain",
                format!("could not add {name} to assets/: {error}\n").as_bytes(),
                "POST",
            )
        }
    }
}

/// Answer a file the view won't copy with `status`. Reads and drops up to [`MAX_BODY`] of the
/// body first, since closing a connection with its body unread resets it before the browser
/// reads the answer; a longer body may still see the connection reset.
fn refuse(
    stream: &mut TcpStream,
    request: &mut Request,
    status: &str,
    text: &[u8],
) -> std::io::Result<()> {
    if let (Some(rest), Some(length)) = (request.rest.take(), request.length) {
        let _ = std::io::copy(
            &mut rest.take(length.min(MAX_BODY as u64)),
            &mut std::io::sink(),
        );
    }
    send(stream, status, "text/plain", text, "POST")
}

/// Whether `path` is relative and stays inside the folder it is relative to.
fn inside(path: &Path) -> bool {
    path.components()
        .all(|part| matches!(part, std::path::Component::Normal(_)))
        && path.components().next().is_some()
}

/// A reader of exactly `left` more bytes, which fails when its source ends sooner, so a
/// connection that drops leaves no partial file.
struct Exact<R> {
    inner: R,
    left: u64,
}

impl<R: Read> Read for Exact<R> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buffer)?;
        if read == 0 && self.left > 0 && !buffer.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                format!("the body ended {} bytes early", self.left),
            ));
        }
        self.left -= read as u64;
        Ok(read)
    }
}

/// The body of a click on a task's checkbox.
#[derive(Deserialize)]
struct CheckBody {
    source: PathBuf,
    line: usize,
    version: i32,
}

fn check(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let Ok(body) = serde_json::from_slice::<CheckBody>(&request.body) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad check\n",
            "POST",
        );
    };
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::Check {
        path: body.source,
        line: body.line,
        version: body.version,
        reply,
    });
    // The main loop settles every click within its deadline; wait a little longer.
    let result = asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
        .unwrap_or_else(|| json!({ "result": "timeout" }));
    send(
        stream,
        "200 OK",
        "application/json",
        result.to_string().as_bytes(),
        "POST",
    )
}

/// The body of a fold request: the block, more blocks with the same new fold, the page
/// version the browser shows and the blocks' new fold.
#[derive(Deserialize)]
struct FoldBody {
    source: PathBuf,
    line: usize,
    #[serde(default)]
    lines: Vec<usize>,
    version: i32,
    collapsed: bool,
}

fn fold(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let Ok(body) = serde_json::from_slice::<FoldBody>(&request.body) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad fold\n",
            "POST",
        );
    };
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::Fold {
        path: body.source,
        line: body.line,
        lines: body.lines,
        version: body.version,
        collapsed: body.collapsed,
        reply,
    });
    // The main loop settles every edit within its deadline; wait a little longer.
    let result = asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
        .unwrap_or_else(|| json!({ "result": "timeout" }));
    send(
        stream,
        "200 OK",
        "application/json",
        result.to_string().as_bytes(),
        "POST",
    )
}

/// The body of an undo request: the page, the version the browser shows and whether to redo.
#[derive(Deserialize)]
struct UndoBody {
    source: PathBuf,
    version: i32,
    #[serde(default)]
    redo: bool,
}

fn undo(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let Ok(body) = serde_json::from_slice::<UndoBody>(&request.body) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad undo\n",
            "POST",
        );
    };
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::Undo {
        path: body.source,
        version: body.version,
        redo: body.redo,
        reply,
    });
    // The main loop settles every undo within its deadline; wait a little longer.
    let result = asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
        .unwrap_or_else(|| json!({ "result": "timeout" }));
    send(
        stream,
        "200 OK",
        "application/json",
        result.to_string().as_bytes(),
        "POST",
    )
}

/// The body of a visit: the path of the page the person clicked a link to, such as `/Pear/`,
/// or of the page whose block they clicked, with the block's `line` and the page's `version`.
#[derive(Deserialize)]
struct VisitBody {
    route: String,
    line: Option<usize>,
    version: Option<i32>,
    /// The person zoomed into the block, or out to the whole page with no `line`.
    #[serde(default)]
    zoom: bool,
}

/// Tell the main loop which page the person clicked a link to, and answer at once: the browser
/// loads the page itself and does not wait for the editor.
fn visit(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let Ok(body) = serde_json::from_slice::<VisitBody>(&request.body) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad visit\n",
            "POST",
        );
    };
    let (reply, answer) = channel();
    let route = site_route(&body.route);
    let asked = shared.site.send(ToSite::Page(route.clone(), reply));
    match asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
    {
        Some(Some(page)) => {
            let block = body
                .line
                .zip(body.version)
                .map(|(line, version)| VisitBlock { line, version });
            let _ = shared.main.send(ToMain::Visit(page, block, body.zoom));
        }
        Some(None) => {}
        // The garden is being prepared again; the browser still loads the page.
        None => eprintln!("lsg lsp: the live view was too busy to open {route} in the editor"),
    }
    send(stream, "204 No Content", "text/plain", b"", "POST")
}

#[derive(Deserialize)]
struct JournalBody {
    route: String,
    step: JournalStep,
}

/// Work out the journal a journal key opens, let the main loop open it in the editor, and
/// answer with the journal's route for the browser to load, or `null` when there is none.
fn journal(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let Ok(body) = serde_json::from_slice::<JournalBody>(&request.body) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad journal\n",
            "POST",
        );
    };
    let wait = Duration::from_secs(5);
    let (reply, answer) = channel();
    let page = shared
        .site
        .send(ToSite::Page(site_route(&body.route), reply))
        .ok()
        .and_then(|()| answer.recv_timeout(wait).ok())
        .flatten();
    let (reply, answer) = channel();
    let journal = shared
        .main
        .send(ToMain::Journal {
            page,
            step: body.step,
            reply,
        })
        .ok()
        .and_then(|()| answer.recv_timeout(wait).ok())
        .flatten();
    let route = journal.and_then(|(path, title)| {
        let (reply, answer) = channel();
        shared
            .site
            .send(ToSite::Address { path, title, reply })
            .ok()
            .and_then(|()| answer.recv_timeout(wait).ok())
            .flatten()
    });
    let answer = json!({ "route": route.map(|route| format!("/{route}")) }).to_string();
    send(
        stream,
        "200 OK",
        "application/json",
        answer.as_bytes(),
        "POST",
    )
}

/// The site's route for a path the browser asks for, such as `Pear/` for `/Pear/index.html`.
fn site_route(path: &str) -> String {
    match path.trim_start_matches('/') {
        "" => "index.html".to_owned(),
        route => match route.strip_suffix("/index.html") {
            Some(folder) => format!("{folder}/"),
            None => route.to_owned(),
        },
    }
}

fn block_text(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "GET");
    }
    let source = query_value(&request.query, "source").map(PathBuf::from);
    let line = query_value(&request.query, "line").and_then(|line| line.parse().ok());
    let version = query_value(&request.query, "version").and_then(|version| version.parse().ok());
    let (Some(path), Some(line), Some(version)) = (source, line, version) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad block\n",
            "GET",
        );
    };
    let (reply, answer) = channel();
    // `lines`, a comma-separated list, asks for the outline the selected blocks copy as. A
    // value that is not a line refuses the request, so a copy never leaves a block out.
    let outline = match query_value(&request.query, "lines").map(|lines| {
        lines
            .split(',')
            .filter(|line| !line.is_empty())
            .map(|line| line.trim().parse::<usize>())
            .collect::<Result<Vec<usize>, _>>()
    }) {
        None => None,
        Some(Ok(lines)) => Some(lines),
        Some(Err(_)) => {
            return send(
                stream,
                "400 Bad Request",
                "text/plain",
                b"bad lines\n",
                "GET",
            );
        }
    };
    let follow = query_value(&request.query, "follow").is_some_and(|value| value == "1");
    let asked = shared.main.send(ToMain::BlockText {
        path,
        line,
        version,
        outline,
        follow,
        reply,
    });
    match asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
    {
        Some(Ok((text, line, version))) => send(
            stream,
            "200 OK",
            "application/json",
            json!({ "text": text, "line": line, "version": version })
                .to_string()
                .as_bytes(),
            "GET",
        ),
        Some(Err(reason)) => send(
            stream,
            "409 Conflict",
            "application/json",
            json!({ "result": reason }).to_string().as_bytes(),
            "GET",
        ),
        None => send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"busy\n",
            "GET",
        ),
    }
}

/// Another page and, with `blocks=1`, its blocks, for a plugin's `host.getPage` and
/// `host.getPageBlocksTree`.
fn page(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "GET");
    }
    let Some(name) = query_value(&request.query, "name") else {
        return send(stream, "400 Bad Request", "text/plain", b"no name\n", "GET");
    };
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::Page {
        name,
        blocks: query_value(&request.query, "blocks").as_deref() == Some("1"),
        source: query_value(&request.query, "source").map(PathBuf::from),
        reply,
    });
    match asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
    {
        Some(answer) => send(
            stream,
            "200 OK",
            "application/json",
            answer.to_string().as_bytes(),
            "GET",
        ),
        None => send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"busy\n",
            "GET",
        ),
    }
}

/// The pages below a namespace and, with `tree=1`, as a tree, for a plugin's
/// `host.getPagesFromNamespace` and `host.getPagesTreeFromNamespace`.
fn namespace(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "GET");
    }
    let Some(name) = query_value(&request.query, "name") else {
        return send(stream, "400 Bad Request", "text/plain", b"no name\n", "GET");
    };
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::Namespace {
        name,
        tree: query_value(&request.query, "tree").as_deref() == Some("1"),
        reply,
    });
    match asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
    {
        Some(pages) => send(
            stream,
            "200 OK",
            "application/json",
            json!({ "pages": pages }).to_string().as_bytes(),
            "GET",
        ),
        None => send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"busy\n",
            "GET",
        ),
    }
}

/// What a plugin's `host.getBlock`, `host.getBlockProperties`, `host.getPreviousSiblingBlock`
/// and `host.getNextSiblingBlock` read: the block the query's `uuid` names, or the one on its
/// `line` of page version `version` of the page `source`, as `{ block, previous, next }`.
fn block_tree(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "GET");
    }
    let uuid = query_value(&request.query, "uuid");
    let line = query_value(&request.query, "line").and_then(|line| line.parse().ok());
    let version = query_value(&request.query, "version").and_then(|version| version.parse().ok());
    let line = line.zip(version);
    if uuid.is_none() && line.is_none() {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"no block\n",
            "GET",
        );
    }
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::BlockTree {
        uuid,
        line,
        source: query_value(&request.query, "source").map(PathBuf::from),
        reply,
    });
    match asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
    {
        Some(answer) => send(
            stream,
            "200 OK",
            "application/json",
            answer.to_string().as_bytes(),
            "GET",
        ),
        None => send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"busy\n",
            "GET",
        ),
    }
}

/// The address a plugin's `host.openPage` or `host.openInSidebar` goes to: of the page the
/// query's `name` finds, or of the page that holds the block whose `id::` is the query's
/// `uuid`, as `{ "route": "/Apple/" }`, or `null` when there is none.
fn address(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "GET");
    }
    let name = query_value(&request.query, "name");
    let uuid = query_value(&request.query, "uuid");
    if name.is_none() && uuid.is_none() {
        return send(stream, "400 Bad Request", "text/plain", b"no name\n", "GET");
    }
    let wait = Duration::from_secs(5);
    let (reply, answer) = channel();
    let Some(found) = shared
        .main
        .send(ToMain::Address { name, uuid, reply })
        .ok()
        .and_then(|()| answer.recv_timeout(wait).ok())
    else {
        return send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"busy\n",
            "GET",
        );
    };
    // The site names the address as it names a journal key's: the file's, a page with no
    // file's, or an empty page's.
    let route = found.and_then(|(path, title)| {
        let (reply, answer) = channel();
        shared
            .site
            .send(ToSite::Address { path, title, reply })
            .ok()
            .and_then(|()| answer.recv_timeout(wait).ok())
            .flatten()
    });
    let answer = json!({ "route": route.map(|route| format!("/{route}")) }).to_string();
    send(
        stream,
        "200 OK",
        "application/json",
        answer.as_bytes(),
        "GET",
    )
}

/// What a plugin's `host.getUserConfigs` and `host.getCurrentGraph` answer, less the theme and
/// the language, which the browser adds: the garden's settings, read from `logseq/config.edn`
/// now, with Logseq 0.10.15's keys, and the graph as `{ url, name, path }`. Logseq names a
/// folder's graph `logseq_local_` and the folder.
fn configs(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "GET");
    }
    let answer = configs_answer(&shared.root).to_string();
    send(
        stream,
        "200 OK",
        "application/json",
        answer.as_bytes(),
        "GET",
    )
}

/// The body of [`configs`] for the garden at `root`.
fn configs_answer(root: &Path) -> Value {
    use logseq_gardener_sdk::garden_settings::{GardenSettings, TaskWorkflow};
    let (settings, _) = GardenSettings::read(root);
    let folder = root.canonicalize().unwrap_or_else(|_| root.to_owned());
    let path = folder.to_string_lossy().into_owned();
    let url = format!("logseq_local_{path}");
    let name = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (workflow, todo) = match settings.task_workflow {
        TaskWorkflow::Now => ("now", "LATER"),
        TaskWorkflow::Todo => ("todo", "TODO"),
    };
    json!({
        "configs": {
            "preferredFormat": settings.preferred_format,
            "preferredWorkflow": workflow,
            "preferredTodo": todo,
            "preferredDateFormat": settings.journal_title_format,
            "preferredStartOfWeek": settings.start_of_week,
            "currentGraph": url,
            "showBrackets": settings.show_brackets,
            "enabledJournals": settings.features.journals,
            "enabledFlashcards": settings.features.flashcards,
            "me": null,
        },
        "graph": { "url": url, "name": name, "path": path },
    })
}

/// The body of a `host.createPage` call, with Logseq's argument names.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreatePageBody {
    name: String,
    #[serde(default)]
    properties: Properties,
    #[serde(default)]
    redirect: Option<bool>,
    #[serde(default)]
    format: Option<Value>,
}

/// A plugin's properties in the order the plugin gave them, as Logseq writes them. Anything
/// other than an object gives none.
#[derive(Default)]
struct Properties(Vec<(String, Value)>);

impl<'de> Deserialize<'de> for Properties {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visit;
        impl<'de> serde::de::Visitor<'de> for Visit {
            type Value = Properties;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("properties")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Properties, A::Error> {
                let mut pairs = Vec::new();
                while let Some(pair) = map.next_entry::<String, Value>()? {
                    pairs.push(pair);
                }
                Ok(Properties(pairs))
            }
            fn visit_unit<E>(self) -> Result<Properties, E> {
                Ok(Properties::default())
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Properties, A::Error> {
                while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
                Ok(Properties::default())
            }
        }
        deserializer.deserialize_any(Visit)
    }
}

/// Make a page for a plugin's `host.createPage`, and answer with the page and, when the
/// browser should go to it, its route. The route waits for the site to be prepared again after
/// the new file, so it exists when the browser asks for it.
fn create_page(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let Ok(body) = serde_json::from_slice::<CreatePageBody>(&request.body) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad page\n",
            "POST",
        );
    };
    // A format that is not text, such as a number, is no format Logseq writes either.
    let format = body
        .format
        .filter(|format| !format.is_null())
        .map(|format| match format {
            Value::String(format) => format,
            other => other.to_string(),
        });
    let wait = Duration::from_secs(5);
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::CreatePage {
        name: body.name,
        properties: body.properties.0,
        redirect: body.redirect.unwrap_or(true),
        format,
        reply,
    });
    let Some((page, go)) = asked.ok().and_then(|()| answer.recv_timeout(wait).ok()) else {
        return send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"busy\n",
            "POST",
        );
    };
    let route = go.and_then(|(path, title)| {
        let (reply, answer) = channel();
        shared
            .site
            .send(ToSite::Created { path, title, reply })
            .ok()
            .and_then(|()| answer.recv_timeout(wait).ok())
            .flatten()
    });
    let answer = json!({ "page": page, "route": route.map(|route| format!("/{route}")) });
    send(
        stream,
        "200 OK",
        "application/json",
        answer.to_string().as_bytes(),
        "POST",
    )
}

/// The body of a settings write: the plugin, the tag of the file the browser read, and the
/// new text.
#[derive(Deserialize)]
struct SettingsBody {
    id: String,
    tag: String,
    text: String,
}

/// `GET` answers the text and tag of the settings files of the plugins in the query's `ids`,
/// and with `tags` waits for one of them to change; `POST` writes a plugin's settings. Serves
/// only the plugins `:lsg/live-plugins` lists, leaving others out of a `GET` answer and
/// refusing a `POST` for one, and only with the token.
fn settings(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    let method = request.method.as_str();
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", method);
    }
    let list = |name: &str| {
        query_value(&request.query, name)
            .map(|value| value.split(',').map(str::to_owned).collect::<Vec<String>>())
    };
    let body = (method == "POST")
        .then(|| serde_json::from_slice::<SettingsBody>(&request.body).ok())
        .flatten();
    let ids = list("ids").unwrap_or_default();
    let allowed = super::settings::garden_ids(&shared.root);
    let answer = match body {
        Some(body) => {
            if let Some(reason) = super::settings::refusal(&body.id, &allowed) {
                return send(
                    stream,
                    "403 Forbidden",
                    "text/plain",
                    format!("{reason}\n").as_bytes(),
                    method,
                );
            }
            super::settings::put(&body.id, &body.tag, &body.text)
        }
        None if method == "GET" => {
            let tags = list("tags");
            let (ids, tags) = super::settings::listed(&ids, tags.as_deref(), &allowed);
            super::settings::get(&ids, tags.as_deref())
        }
        None => {
            return send(
                stream,
                "400 Bad Request",
                "text/plain",
                b"bad settings request\n",
                method,
            );
        }
    };
    send(
        stream,
        "200 OK",
        "application/json",
        answer.to_string().as_bytes(),
        method,
    )
}

/// The body of a page menu request: the page and the item to run.
#[derive(Deserialize)]
struct PageMenuBody {
    source: PathBuf,
    item: String,
}

/// `GET` answers the state of the page in the query's `source` that labels the page items of
/// More; `POST` runs the item its body names on the page its body names.
fn page_menu(
    stream: &mut TcpStream,
    shared: &Shared,
    request: &Request,
    method: &str,
) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", method);
    }
    let asked = if method == "GET" {
        query_value(&request.query, "source").map(|source| (PathBuf::from(source), None))
    } else {
        serde_json::from_slice::<PageMenuBody>(&request.body)
            .ok()
            .and_then(|body| Some((body.source, Some(PageItem::from_word(&body.item)?))))
    };
    let Some((path, item)) = asked else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad page menu request\n",
            method,
        );
    };
    let (reply, answer) = channel();
    let result = shared
        .main
        .send(ToMain::PageMenu { path, item, reply })
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
        .unwrap_or_else(|| json!({ "result": "timeout" }));
    send(
        stream,
        "200 OK",
        "application/json",
        result.to_string().as_bytes(),
        method,
    )
}

/// The body of a rename request: the page the view shows, the new name, and whether to rename
/// or only to say what the name would do. A plugin's `host.renamePage` names the page to
/// rename in `page`, and always renames.
#[derive(Deserialize)]
struct RenameBody {
    source: PathBuf,
    #[serde(default)]
    page: Option<String>,
    name: String,
    #[serde(default)]
    run: bool,
}

/// Say what a new name would do to the page the body names, or rename the page. After a
/// rename the answer holds the `route` of the page the browser goes to, in place of its file
/// and title.
fn rename(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let Ok(body) = serde_json::from_slice::<RenameBody>(&request.body) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad rename request\n",
            "POST",
        );
    };
    let (reply, answer) = channel();
    let mut result = shared
        .main
        .send(ToMain::Rename {
            path: body.source,
            page: body.page,
            name: body.name,
            run: body.run,
            reply,
        })
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(15)).ok())
        .unwrap_or_else(|| json!({ "result": "timeout" }));
    if let (Some(path), Some(title)) = (
        result
            .get("path")
            .and_then(Value::as_str)
            .map(PathBuf::from),
        result
            .get("title")
            .and_then(Value::as_str)
            .map(str::to_owned),
    ) {
        let (reply, answer) = channel();
        let route = shared
            .site
            .send(ToSite::Created { path, title, reply })
            .ok()
            .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
            .flatten();
        if let Some(map) = result.as_object_mut() {
            map.remove("path");
            map.remove("title");
            map.insert(
                "route".to_owned(),
                json!(route.map(|route| format!("/{route}"))),
            );
        }
    }
    send(
        stream,
        "200 OK",
        "application/json",
        result.to_string().as_bytes(),
        "POST",
    )
}

/// The export options of a `/_lsg/live/export` request, or `None` when one is not a value the
/// dialog sends: `indent` is `dashes`, `spaces` or `no-indent`; `remove` is a comma-separated
/// list of `page-ref`, `emphasis`, `tag` and `property`; `newline` is `true` or `false`; and
/// `level` is `all` or a number from 1.
fn export_options(query: &str) -> Option<ExportOptions> {
    let mut options = ExportOptions::default();
    if let Some(indent) = query_value(query, "indent") {
        options.indent_style = IndentStyle::parse(&indent)?;
    }
    for word in query_value(query, "remove").unwrap_or_default().split(',') {
        match word {
            "" => {}
            "page-ref" => options.remove_page_refs = true,
            "emphasis" => options.remove_emphasis = true,
            "tag" => options.remove_tags = true,
            "property" => options.remove_properties = true,
            _ => return None,
        }
    }
    options.newline_after_block = match query_value(query, "newline").as_deref() {
        None | Some("false") => false,
        Some("true") => true,
        Some(_) => return None,
    };
    options.level = match query_value(query, "level").as_deref() {
        None | Some("all") => None,
        Some(level) => Some(level.parse::<u32>().ok().filter(|&n| n > 0)?),
    };
    Some(options)
}

fn export(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "GET");
    }
    let query = &request.query;
    let path = query_value(query, "source").map(PathBuf::from);
    let line = query_value(query, "line").and_then(|line| line.parse().ok());
    let version = query_value(query, "version").and_then(|version| version.parse().ok());
    let lines = query_value(query, "lines")
        .unwrap_or_default()
        .split(',')
        .filter(|line| !line.is_empty())
        .map(|line| line.trim().parse::<usize>())
        .collect::<Result<Vec<usize>, _>>();
    let format = query_value(query, "format").and_then(|format| ExportFormat::parse(&format));
    let (Some(path), Some(line), Some(version), Ok(lines), Some(format), Some(options)) =
        (path, line, version, lines, format, export_options(query))
    else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad export\n",
            "GET",
        );
    };
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::Export {
        path,
        line,
        version,
        lines,
        format,
        options,
        reply,
    });
    match asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
    {
        Some(Ok(text)) => send(
            stream,
            "200 OK",
            "application/json",
            json!({ "text": text }).to_string().as_bytes(),
            "GET",
        ),
        Some(Err(reason)) => send(
            stream,
            "409 Conflict",
            "application/json",
            json!({ "result": reason }).to_string().as_bytes(),
            "GET",
        ),
        None => send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"busy\n",
            "GET",
        ),
    }
}

/// The body of a completion request from the block editor.
#[derive(Deserialize)]
struct CompleteBody {
    source: PathBuf,
    line: usize,
    version: i32,
    content: String,
    caret: usize,
    /// The labels of the `/` commands the page's plugins registered, in registration order.
    #[serde(default)]
    plugins: Vec<String>,
}

fn complete(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    if !authorized(request, shared) {
        return send(stream, "403 Forbidden", "text/plain", b"no token\n", "POST");
    }
    let Ok(body) = serde_json::from_slice::<CompleteBody>(&request.body) else {
        return send(
            stream,
            "400 Bad Request",
            "text/plain",
            b"bad completion\n",
            "POST",
        );
    };
    let (reply, answer) = channel();
    let asked = shared.main.send(ToMain::Complete {
        path: body.source,
        line: body.line,
        version: body.version,
        content: body.content,
        caret: body.caret,
        plugins: body.plugins,
        reply,
    });
    match asked
        .ok()
        .and_then(|()| answer.recv_timeout(Duration::from_secs(5)).ok())
    {
        Some(Ok(items)) => send(
            stream,
            "200 OK",
            "application/json",
            items.to_string().as_bytes(),
            "POST",
        ),
        Some(Err(reason)) => send(
            stream,
            "409 Conflict",
            "application/json",
            json!({ "result": reason }).to_string().as_bytes(),
            "POST",
        ),
        None => send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"busy\n",
            "POST",
        ),
    }
}

/// Stream updates to the page at `route` as server-sent events until the browser leaves.
fn events(mut stream: TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    let route = query_value(&request.query, "route").unwrap_or_default();
    let serial = query_value(&request.query, "serial")
        .and_then(|serial| serial.parse().ok())
        .unwrap_or(0);
    let (sender, updates) = channel();
    if shared
        .site
        .send(ToSite::Subscribe {
            route,
            serial,
            events: sender,
        })
        .is_err()
    {
        return send(
            &mut stream,
            "503 Service Unavailable",
            "text/plain",
            b"stopping\n",
            "GET",
        );
    }
    // Send each update at once: without it, the last part of a large update waits for the
    // browser to acknowledge the part before it.
    stream.set_nodelay(true)?;
    stream.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: keep-alive\r\n\r\n",
    )?;
    stream.flush()?;
    loop {
        match updates.recv_timeout(KEEP_ALIVE) {
            Ok(update) => write!(stream, "data: {update}\n\n")?,
            Err(RecvTimeoutError::Timeout) => stream.write_all(b": still here\n\n")?,
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
        stream.flush()?;
    }
}

fn open(stream: &mut TcpStream, shared: &Shared, request: &Request) -> std::io::Result<()> {
    let file = PathBuf::from(query_value(&request.query, "file").unwrap_or_default());
    let relative = relative_to(&file, &shared.root);
    let (reply, answer) = channel();
    let asked = shared.site.send(ToSite::Open(relative, reply));
    match asked.ok().and_then(|()| answer.recv().ok()) {
        Some(Ok(route)) => {
            let head = format!(
                "HTTP/1.1 302 Found\r\nLocation: /{route}\r\nCache-Control: no-store\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(head.as_bytes())
        }
        Some(Err(notice)) => send(
            stream,
            "404 Not Found",
            "text/html; charset=utf-8",
            notice_page(&notice).as_bytes(),
            &request.method,
        ),
        None => send(
            stream,
            "503 Service Unavailable",
            "text/plain",
            b"the live view is stopping\n",
            &request.method,
        ),
    }
}

/// `file` relative to the garden root, whichever of them is written through a symbolic link.
fn relative_to(file: &Path, root: &Path) -> PathBuf {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_owned());
    file.canonicalize()
        .ok()
        .and_then(|file| file.strip_prefix(&root).ok().map(Path::to_path_buf))
        .or_else(|| file.strip_prefix(&root).ok().map(Path::to_path_buf))
        .unwrap_or_else(|| file.to_owned())
}

fn file(stream: &mut TcpStream, shared: &Shared, route: &str, method: &str) -> std::io::Result<()> {
    let route = site_route(route);
    let (reply, answer) = channel();
    let asked = shared.site.send(ToSite::Get(route.clone(), reply));
    let bytes = match asked.ok().and_then(|()| answer.recv().ok()).flatten() {
        Some(Answer::Ready(bytes)) => Some(bytes),
        // Wait here, not on the site thread, so other pages answer meanwhile.
        Some(later @ Answer::Later(_)) => later.wait(),
        None => None,
    };
    match bytes {
        Some(bytes) => send(stream, "200 OK", content_type(&route), &bytes, method),
        None => send(
            stream,
            "404 Not Found",
            "text/html; charset=utf-8",
            notice_page(&format!(
                "This garden has no page at /{route}. Open a page from Neovim with \\V, or start from the home page at /."
            ))
            .as_bytes(),
            method,
        ),
    }
}

fn send(
    stream: &mut TcpStream,
    status: &str,
    kind: &str,
    body: &[u8],
    method: &str,
) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    if method != "HEAD" {
        stream.write_all(body)?;
    }
    stream.flush()
}

/// A small page that says why there is nothing to show.
fn notice_page(text: &str) -> String {
    let text = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>lsg live view</title></head><body style=\"font:16px/1.5 system-ui,sans-serif;max-width:40rem;margin:3rem auto;padding:0 1rem\"><p>{text}</p></body></html>\n"
    )
}
