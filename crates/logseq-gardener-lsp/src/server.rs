//! Startup, the main loop and shutdown, for one editor or for every editor of a garden.
//!
//! The server keeps what belongs to the garden in [`Shared`]: the index, the query cache,
//! the file watcher, the plugins and the live view. What belongs to one editor lives in its
//! [`Session`]: its connection, its open buffers and what the server last sent it. A
//! handler gets a [`Server`], which joins the shared part with the session it answers, so a
//! message it sends can only reach that session's editor.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Select, Sender};
use logseq_gardener_sdk::first_party::FirstParty;
use logseq_gardener_sdk::index::{
    BlockHint, BlockLens, CONFIG_PATH, EmbedView, GardenIndex, IndexedDocument, QueryIndex,
};
use lsp_server::{Connection, ErrorCode, Message, Notification, Request, RequestId, Response};
use lsp_types::notification::{LogMessage, Notification as _, ShowMessage};
use lsp_types::request::{Request as _, Shutdown};
use lsp_types::{
    ClientCapabilities, Diagnostic, InitializeParams, InitializeResult, LogMessageParams,
    MessageType, ServerInfo, ShowMessageParams,
};

use crate::capabilities::server_capabilities;
use crate::dispatch;
use crate::features::live;
use crate::features::plugins;
use crate::features::rename::Merge;
use crate::features::sync;
use crate::features::watch::{self, Watching};
use crate::memory;
use crate::positions::{Encoding, Paths, uri_to_path};
use crate::progress::Progress;

/// How a session ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exit {
    /// The client sent `shutdown` and then `exit`.
    Clean,
    /// The session ended another way; the message says how.
    Failed(String),
}

/// What every session of the garden shares.
pub(crate) struct Shared {
    pub(crate) index: GardenIndex,
    /// The references `{{query …}}` reads, kept between requests.
    pub(crate) queries: QueryIndex,
    /// The garden root the index reads, which the watcher and the live view use.
    pub(crate) paths: Paths,
    pub(crate) watching: Watching,
    /// The first-party plugins `:lsg/plugins` turns on, in id order.
    pub(crate) plugins: Vec<FirstParty>,
    /// The live web view, once `lsg.liveView` has started it.
    pub(crate) live: Option<live::Live>,
    pub(crate) load_milliseconds: f64,
    /// Whether the server serves editors through a socket, as one server for the garden.
    pub(crate) shared: bool,
    /// For each path whose text in the index came from an editor's buffer, the session whose
    /// change the index holds.
    pub(crate) holders: HashMap<PathBuf, u32>,
    /// How many buffer changes the server has seen, which orders the sessions' changes.
    pub(crate) changes: u64,
    /// How many sessions the server serves.
    pub(crate) sessions: usize,
}

/// What belongs to one editor.
pub(crate) struct Session {
    /// The session's number, from 1; 0 is a placeholder that reaches no editor.
    pub(crate) id: u32,
    sender: Sender<Message>,
    receiver: Receiver<Message>,
    pub(crate) client: ClientCapabilities,
    /// The garden root as this editor names it, which may differ from the shared root by a
    /// symbolic link.
    pub(crate) paths: Paths,
    pub(crate) encoding: Encoding,
    /// The text of each open document, by URI, including documents the garden does not hold.
    pub(crate) buffers: HashMap<String, String>,
    /// The parse of each open buffer the index holds no document for, such as the Journals
    /// view, by URI. The index gains nothing from them.
    pub(crate) detached: HashMap<String, IndexedDocument>,
    /// The parse of each open buffer whose text differs from the text the index holds for
    /// its file, because another editor changed the file last, by URI.
    pub(crate) own: HashMap<String, IndexedDocument>,
    /// The version the client last gave each open document, by URI.
    pub(crate) versions: HashMap<String, i32>,
    /// When this session last changed each open file, in [`Shared::changes`], by path
    /// relative to the garden root.
    pub(crate) changed: HashMap<PathBuf, u64>,
    /// The diagnostics last published for each open document and for each document with a
    /// published problem, by path relative to the garden root.
    pub(crate) published: BTreeMap<PathBuf, Vec<Diagnostic>>,
    /// The inlay hints and the embeds' lines of each open document after the last
    /// change to the index, by path relative to the garden root.
    pub(crate) hints: BTreeMap<PathBuf, (Vec<BlockHint>, Vec<EmbedView>)>,
    /// The block reference lenses of each open document after the last change to the index,
    /// by path relative to the garden root.
    pub(crate) lenses: BTreeMap<PathBuf, Vec<BlockLens>>,
    /// The merge the last rename answered with, until the editor has deleted the renamed
    /// page's file.
    pub(crate) merge: Option<Merge>,
    next_request: i32,
    /// Whether the client sent `shutdown`.
    shut_down: bool,
}

impl Session {
    fn new(
        id: u32,
        connection: Connection,
        client: ClientCapabilities,
        paths: Paths,
        encoding: Encoding,
    ) -> Self {
        Self {
            id,
            sender: connection.sender,
            receiver: connection.receiver,
            client,
            paths,
            encoding,
            buffers: HashMap::new(),
            detached: HashMap::new(),
            own: HashMap::new(),
            versions: HashMap::new(),
            changed: HashMap::new(),
            published: BTreeMap::new(),
            hints: BTreeMap::new(),
            lenses: BTreeMap::new(),
            merge: None,
            next_request: 0,
            shut_down: false,
        }
    }

    /// A session that reaches no editor, for work the server does when no editor asked,
    /// such as reading a file that changed on disk while no editor is connected.
    fn nobody(paths: Paths) -> Self {
        let (sender, receiver) = crossbeam_channel::unbounded();
        Self::new(
            0,
            Connection { sender, receiver },
            ClientCapabilities::default(),
            paths,
            Encoding::Utf16,
        )
    }

    /// The URIs under which this session has the file at `path` open.
    pub(crate) fn uris_of(&self, path: &Path) -> Vec<String> {
        self.buffers
            .keys()
            .filter(|uri| self.paths.relative_uri(uri).as_deref() == Some(path))
            .cloned()
            .collect()
    }

    /// The text of the file at `path` in this session's buffer, when it has the file open.
    pub(crate) fn text_of(&self, path: &Path) -> Option<&String> {
        self.buffers
            .iter()
            .find(|(uri, _)| self.paths.relative_uri(uri).as_deref() == Some(path))
            .map(|(_, text)| text)
    }
}

/// A handler's view of the server: the shared part and the session it answers.
pub(crate) struct Server<'a> {
    pub(crate) shared: &'a mut Shared,
    pub(crate) session: &'a mut Session,
    /// Every other session, which a change to the index reaches through [`Server::each`].
    others: &'a mut BTreeMap<u32, Session>,
}

/// The document a request at a URI is about: the session's own parse of text that differs
/// from the index's, else the indexed document of a file the garden holds, else the parse
/// of an open buffer the index holds no document for, so a buffer such as the Journals view
/// answers as a page does. `None` when none exists.
pub(crate) fn open_document<'a>(
    index: &'a GardenIndex,
    session: &'a Session,
    uri: &str,
) -> Option<&'a IndexedDocument> {
    session
        .own
        .get(uri)
        .or_else(|| {
            session
                .paths
                .relative_uri(uri)
                .and_then(|path| index.document(&path))
        })
        .or_else(|| session.detached.get(uri))
}

impl Server<'_> {
    /// The document a request at a URI is about, as [`open_document`] finds it.
    pub(crate) fn open_document(&self, uri: &str) -> Option<&IndexedDocument> {
        open_document(&self.shared.index, self.session, uri)
    }

    /// Parse an open buffer again when the index holds no document for it or holds other
    /// text for it, or forget its parse when the index holds its text or it is closed.
    pub(crate) fn detach(&mut self, uri: &str) {
        let session = &mut *self.session;
        let path = session.paths.relative_uri(uri);
        let indexed = path
            .as_deref()
            .and_then(|path| self.shared.index.document(path));
        match (session.buffers.get(uri), indexed) {
            (Some(text), None) => {
                let document = self
                    .shared
                    .index
                    .detached(&path.unwrap_or_default(), text.clone());
                session.detached.insert(uri.to_owned(), document);
                session.own.remove(uri);
            }
            (Some(text), Some(indexed)) if indexed.source() != text => {
                if session.own.get(uri).is_none_or(|own| own.source() != text) {
                    let document = self
                        .shared
                        .index
                        .detached(&path.unwrap_or_default(), text.clone());
                    session.own.insert(uri.to_owned(), document);
                }
                session.detached.remove(uri);
            }
            _ => {
                session.detached.remove(uri);
                session.own.remove(uri);
            }
        }
    }

    /// The files of the garden this session has open, relative to the garden root.
    /// Completion's page names leave out what these files write.
    pub(crate) fn open_paths(&self) -> std::collections::BTreeSet<PathBuf> {
        self.session
            .buffers
            .keys()
            .filter_map(|uri| self.session.paths.relative_uri(uri))
            .filter(|path| self.shared.index.holds(path))
            .collect()
    }

    /// Build completion's page names for this session's open files, so its next keystroke
    /// finds them ready.
    pub(crate) fn build_page_names(&self) {
        self.shared.index.build_page_names_for(&self.open_paths());
    }

    /// [`Self::detach`] each buffer of this session that holds the file at `path`.
    pub(crate) fn detach_path(&mut self, path: &Path) {
        for uri in self.session.uris_of(path) {
            self.detach(&uri);
        }
    }

    /// The document a `file:` URI names: the session's own parse when its text differs
    /// from the index's, else the indexed document.
    pub(crate) fn document(&self, uri: &str) -> Option<&IndexedDocument> {
        self.session.own.get(uri).or_else(|| {
            self.shared
                .index
                .document(&self.session.paths.relative_uri(uri)?)
        })
    }

    /// Run `f` for this session and then for every other session, each in its own view.
    pub(crate) fn each(&mut self, mut f: impl FnMut(&mut Server<'_>)) {
        f(self);
        let ids: Vec<u32> = self.others.keys().copied().collect();
        for id in ids {
            let Some(mut session) = self.others.remove(&id) else {
                continue;
            };
            let mut none = BTreeMap::new();
            f(&mut Server {
                shared: &mut *self.shared,
                session: &mut session,
                others: &mut none,
            });
            self.others.insert(id, session);
        }
    }

    /// The other sessions.
    pub(crate) fn others(&self) -> impl Iterator<Item = &Session> {
        self.others.values()
    }

    /// Write a line to the client's log for this server.
    pub(crate) fn log(&self, message: &str) {
        self.notify::<LogMessage>(LogMessageParams {
            typ: MessageType::INFO,
            message: message.to_owned(),
        });
    }

    pub(crate) fn notify<N: lsp_types::notification::Notification>(&self, params: N::Params) {
        let notification = Notification::new(N::METHOD.to_owned(), params);
        let _ = self.session.sender.send(notification.into());
    }

    /// Send a notification of `lsg`'s own, which `lsp_types` does not name.
    pub(crate) fn notify_raw(&self, method: &str, params: serde_json::Value) {
        let notification = Notification::new(method.to_owned(), params);
        let _ = self.session.sender.send(notification.into());
    }

    /// Send a request to the client and answer with its id. The main loop ignores the
    /// client's answer, except to an edit the live view waits on.
    pub(crate) fn request<R: lsp_types::request::Request>(
        &mut self,
        params: R::Params,
    ) -> RequestId {
        let id = self.request_id();
        let request = Request::new(id.clone(), R::METHOD.to_owned(), params);
        let _ = self.session.sender.send(request.into());
        id
    }

    /// Send a request of `lsg`'s own, which `lsp_types` does not name, and answer with its id.
    pub(crate) fn request_raw(&mut self, method: &str, params: serde_json::Value) -> RequestId {
        let id = self.request_id();
        let request = Request::new(id.clone(), method.to_owned(), params);
        let _ = self.session.sender.send(request.into());
        id
    }

    /// Ask the client to apply `params.edit`, unless the edit would change a page whose
    /// text in the index is another editor's unsaved text: the edit's ranges come from that
    /// text, and applying them to this editor's copy could damage the page.
    pub(crate) fn apply_edit(
        &mut self,
        params: lsp_types::ApplyWorkspaceEditParams,
    ) -> crate::dispatch::Answer<RequestId> {
        sync::check_edit(self, &params.edit)?;
        Ok(self.request::<lsp_types::request::ApplyWorkspaceEdit>(params))
    }

    /// Show a message to the person.
    pub(crate) fn show(&self, typ: MessageType, message: &str) {
        self.notify::<ShowMessage>(ShowMessageParams {
            typ,
            message: message.to_owned(),
        });
    }

    /// The id of the server's next request to this session. It names the session, so the
    /// ids of requests to different editors differ.
    fn request_id(&mut self) -> RequestId {
        self.session.next_request += 1;
        RequestId::from(format!(
            "lsg-{}-{}",
            self.session.id, self.session.next_request
        ))
    }

    /// Watch the note folders the settings name. `again` first stops the watchers that an
    /// earlier call started, for when the settings move the folders. A shared server
    /// watches the files itself, so its watcher outlasts any one editor.
    pub(crate) fn start_watching(&mut self, again: bool) {
        let sender = self.session.sender.clone();
        let mut send = |request: Request| {
            let _ = sender.send(request.into());
        };
        if again && matches!(self.shared.watching, Watching::Client) {
            let request = self.request_id();
            watch::stop(&mut send, request);
        }
        // Dropping the server's own watcher stops it.
        self.shared.watching = Watching::Nobody;
        let request = self.request_id();
        let folders = self.shared.index.note_folders().clone();
        let outside = self.shared.index.outside_folders();
        let client = if self.shared.shared {
            ClientCapabilities::default()
        } else {
            self.session.client.clone()
        };
        let (watching, problem) = watch::start(
            &client,
            &self.shared.paths,
            &folders,
            &outside,
            &mut send,
            request,
        );
        self.shared.watching = watching;
        if let Some(problem) = problem {
            self.log(&problem);
        }
    }

    /// Read the settings and every file, reporting progress under `title` to this session.
    /// Open buffers keep their text. A garden that cannot be read keeps the index it had.
    pub(crate) fn load(&mut self, title: &str) {
        let started = Instant::now();
        let request = self.request_id();
        let mut progress = self.progress(request, title);
        let result = self
            .shared
            .index
            .reload(&mut |done, total| progress.report(done, total));
        progress.end(format!("{} pages and journals", self.shared.index.len()));
        self.shared.queries.changed_all();
        // The settings may have changed how a buffer parses, or the index may now hold it.
        self.each(|server| {
            let open: Vec<String> = server.session.buffers.keys().cloned().collect();
            for uri in open {
                server.detach(&uri);
            }
        });
        match result {
            Ok(()) => self.shared.load_milliseconds = milliseconds(started),
            Err(error) => self.log(&format!("cannot read the garden: {error}")),
        }
    }

    fn progress(&self, request: RequestId, title: &str) -> Progress {
        let supported = self
            .session
            .client
            .window
            .as_ref()
            .and_then(|window| window.work_done_progress)
            == Some(true);
        let token = format!("lsg/index/{request}");
        Progress::begin(&self.session.sender, supported, request, token, title)
    }
}

fn milliseconds(started: Instant) -> f64 {
    (started.elapsed().as_secs_f64() * 10_000.0).round() / 10.0
}

/// The nearest directory at or above `start` that holds `logseq/config.edn`.
pub(crate) fn garden_root(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|folder| folder.join(CONFIG_PATH).is_file())
        .map(Path::to_path_buf)
}

/// The folder the client started the server for: its first workspace folder, else its root
/// URI, else its root path.
#[allow(deprecated)] // `root_uri` and `root_path` are what older clients send.
pub(crate) fn client_folder(params: &InitializeParams) -> Option<PathBuf> {
    params
        .workspace_folders
        .as_ref()
        .and_then(|folders| folders.first())
        .and_then(|folder| uri_to_path(folder.uri.as_str()))
        .or_else(|| uri_to_path(params.root_uri.as_ref()?.as_str()))
        .or_else(|| params.root_path.as_ref().map(PathBuf::from))
}

/// A client that finished `initialize` and `initialized`.
pub(crate) struct Opened {
    connection: Connection,
    params: InitializeParams,
    encoding: Encoding,
    /// The garden root as the client names it.
    root: PathBuf,
}

/// Answer the client's `initialize` request and wait for `initialized`. `garden`, for a
/// shared server, is the garden root with symbolic links resolved that the client's folder
/// must be in. On failure the client was told why, and has gone.
fn open(connection: Connection, garden: Option<&Path>) -> Result<Opened, Exit> {
    let (id, params) = match connection.initialize_start() {
        Ok(start) => start,
        Err(error) => {
            return Err(Exit::Failed(format!(
                "the client sent no initialize request: {error}"
            )));
        }
    };
    let params: InitializeParams = match serde_json::from_value(params) {
        Ok(params) => params,
        Err(error) => {
            return Err(refuse(
                &connection,
                id,
                format!("cannot read the initialize request: {error}"),
            ));
        }
    };
    let Some(folder) = client_folder(&params) else {
        return Err(refuse(
            &connection,
            id,
            "lsg lsp needs a workspace folder or root URI inside a Logseq garden, a folder that holds logseq/config.edn".to_owned(),
        ));
    };
    let Some(root) = garden_root(&folder) else {
        return Err(refuse(
            &connection,
            id,
            format!(
                "{} is not inside a Logseq garden: no folder at or above it holds logseq/config.edn",
                folder.display()
            ),
        ));
    };
    if let Some(garden) = garden
        && root.canonicalize().ok().as_deref() != Some(garden)
    {
        return Err(refuse(
            &connection,
            id,
            format!(
                "this lsg lsp serves {}, not {}",
                garden.display(),
                root.display()
            ),
        ));
    }
    let encoding = Encoding::negotiate(
        params
            .capabilities
            .general
            .as_ref()
            .and_then(|general| general.position_encodings.as_deref()),
    );
    let result = InitializeResult {
        capabilities: server_capabilities(encoding),
        server_info: Some(ServerInfo {
            name: "lsg".to_owned(),
            version: Some(crate::VERSION.to_owned()),
        }),
    };
    // Sends the response, then waits for the client's `initialized` notification.
    let result = serde_json::to_value(result).unwrap_or_default();
    if let Err(error) = connection.initialize_finish(id, result) {
        return Err(Exit::Failed(format!(
            "the client did not finish initializing: {error}"
        )));
    }
    Ok(Opened {
        connection,
        params,
        encoding,
        root,
    })
}

/// Every session of the server and what they share.
pub(crate) struct Hub {
    pub(crate) shared: Shared,
    pub(crate) sessions: BTreeMap<u32, Session>,
    next_session: u32,
}

impl Hub {
    /// Load the garden for the first client, reporting progress to it. On failure the
    /// client was told why, and has gone.
    fn load(opened: Opened, garden: PathBuf, shared: bool) -> Result<Self, Exit> {
        let started = Instant::now();
        let supported = opened
            .params
            .capabilities
            .window
            .as_ref()
            .and_then(|window| window.work_done_progress)
            == Some(true);
        let mut progress = Progress::begin(
            &opened.connection.sender,
            supported,
            RequestId::from("lsg-1-0".to_owned()),
            "lsg/index/0".to_owned(),
            "Reading the garden",
        );
        let index = match GardenIndex::load_with_progress(&garden, &mut |done, total| {
            progress.report(done, total)
        }) {
            Ok(index) => index,
            Err(error) => {
                let message = format!("lsg lsp cannot read the garden: {error}");
                let params = ShowMessageParams {
                    typ: MessageType::ERROR,
                    message: message.clone(),
                };
                let shown = Notification::new(ShowMessage::METHOD.to_owned(), params);
                let _ = opened.connection.sender.send(shown.into());
                wait_for_the_client_to_leave(&opened.connection);
                return Err(Exit::Failed(message));
            }
        };
        progress.end(format!("{} pages and journals", index.len()));
        let mut hub = Self {
            shared: Shared {
                index,
                queries: QueryIndex::with_clock(std::sync::Arc::new(crate::clock::SystemClock)),
                paths: Paths::new(garden),
                watching: Watching::Nobody,
                plugins: Vec::new(),
                live: None,
                load_milliseconds: milliseconds(started),
                shared,
                holders: HashMap::new(),
                changes: 0,
                sessions: 0,
            },
            sessions: BTreeMap::new(),
            next_session: 0,
        };
        let id = hub.add(opened);
        hub.view(id, |server| {
            plugins::read(server, true);
            server.start_watching(false);
        });
        Ok(hub)
    }

    /// Add a session for a client that finished initializing, and answer with its number.
    fn add(&mut self, opened: Opened) -> u32 {
        self.next_session += 1;
        let id = self.next_session;
        let session = Session::new(
            id,
            opened.connection,
            opened.params.capabilities,
            Paths::new(opened.root),
            opened.encoding,
        );
        self.sessions.insert(id, session);
        self.shared.sessions = self.sessions.len();
        id
    }

    /// Run `f` in the view of the session numbered `id`, or of a session that reaches no
    /// editor when there is none.
    pub(crate) fn view<R>(&mut self, id: u32, f: impl FnOnce(&mut Server<'_>) -> R) -> R {
        let mut session = self
            .sessions
            .remove(&id)
            .unwrap_or_else(|| Session::nobody(self.shared.paths.clone()));
        let result = f(&mut Server {
            shared: &mut self.shared,
            session: &mut session,
            others: &mut self.sessions,
        });
        if session.id != 0 {
            self.sessions.insert(session.id, session);
        }
        result
    }

    /// The first session's number, or 0 when no editor is connected.
    pub(crate) fn first(&self) -> u32 {
        self.sessions.keys().next().copied().unwrap_or(0)
    }

    /// Handle one message from session `id`. Answers how the session ended, when it did.
    fn handle(&mut self, id: u32, message: Message) -> Option<Exit> {
        let ended = self.view(id, |server| match message {
            Message::Request(request) => {
                if server.session.shut_down {
                    let response = Response::new_err(
                        request.id,
                        ErrorCode::InvalidRequest as i32,
                        "the server is shutting down".to_owned(),
                    );
                    let _ = server.session.sender.send(response.into());
                    return None;
                }
                if request.method == Shutdown::METHOD {
                    server.session.shut_down = true;
                    let answer = Response::new_ok(request.id, serde_json::Value::Null);
                    let _ = server.session.sender.send(answer.into());
                    return None;
                }
                let Request { id, method, params } = request;
                let response = match dispatch::request(server, &method, params) {
                    Some(Ok(result)) => Response::new_ok(id, result),
                    Some(Err(error)) => Response::new_err(id, error.code, error.message),
                    None => Response::new_err(
                        id,
                        ErrorCode::MethodNotFound as i32,
                        format!("lsg lsp does not answer {method}"),
                    ),
                };
                let _ = server.session.sender.send(response.into());
                None
            }
            Message::Notification(notification) => {
                if notification.method == "exit" {
                    return Some(if server.session.shut_down {
                        Exit::Clean
                    } else {
                        Exit::Failed("the client sent exit without shutdown".to_owned())
                    });
                }
                if !server.session.shut_down {
                    dispatch::notification(server, &notification.method, notification.params);
                }
                None
            }
            // Answers to the server's own requests; only the live view's edits wait on one.
            Message::Response(response) => {
                live::response(server, &response);
                None
            }
        });
        if ended.is_some() {
            self.end(id);
        }
        ended
    }

    /// Forget session `id`, closing each buffer it held open, so the index takes another
    /// editor's text or the file's.
    fn end(&mut self, id: u32) {
        self.view(id, |server| {
            let open: Vec<String> = server.session.buffers.keys().cloned().collect();
            for uri in open {
                sync::close(server, &uri);
            }
            live::session_ended(server);
        });
        self.sessions.remove(&id);
        self.shared.sessions = self.sessions.len();
    }
}

/// Serve one client on `connection` until it ends the session.
pub fn serve(connection: Connection) -> Exit {
    let opened = match open(connection, None) {
        Ok(opened) => opened,
        Err(exit) => return exit,
    };
    let garden = opened.root.clone();
    let mut hub = match Hub::load(opened, garden, false) {
        Ok(hub) => hub,
        Err(exit) => return exit,
    };
    run(&mut hub, None)
}

/// How a shared server takes new sessions and when it exits.
pub struct Sharing {
    /// Each new client's connection, before `initialize`.
    pub incoming: Receiver<Connection>,
    /// How long the server waits after its last session ends before it exits.
    pub idle: Duration,
    /// Whether the server's socket is still its own; once it is not, the server accepts no
    /// new session and exits when its last session ends.
    pub still_listening: Box<dyn Fn() -> bool + Send>,
}

/// How long a new shared server waits for the relay that started it.
const START_WAIT: Duration = Duration::from_secs(10);

/// How often a shared server checks that its socket is still its own.
const SOCKET_CHECK: Duration = Duration::from_secs(2);

/// Serve every client of the garden at `garden`, a root with symbolic links resolved, that
/// arrives on `sharing.incoming`, until the server has had no session for `sharing.idle`.
pub fn serve_shared(garden: PathBuf, sharing: Sharing) -> Exit {
    // Each client initializes on a thread of its own, so a slow client holds up no other.
    let (ready, opened) = crossbeam_channel::unbounded::<Opened>();
    {
        let garden = garden.clone();
        let incoming = sharing.incoming.clone();
        std::thread::Builder::new()
            .name("lsg-sessions".to_owned())
            .spawn(move || {
                for connection in incoming {
                    let ready = ready.clone();
                    let garden = garden.clone();
                    let _ = std::thread::Builder::new()
                        .name("lsg-initialize".to_owned())
                        .spawn(move || {
                            if let Ok(opened) = open(connection, Some(&garden)) {
                                let _ = ready.send(opened);
                            }
                        });
                }
            })
            .ok();
    }
    // The relay that started the server connects at once; a server no editor reaches
    // exits after the idle time.
    let Ok(first) = opened.recv_timeout(sharing.idle.max(START_WAIT)) else {
        return Exit::Failed("no editor connected".to_owned());
    };
    let mut hub = match Hub::load(first, garden, true) {
        Ok(hub) => hub,
        Err(exit) => return exit,
    };
    run(
        &mut hub,
        Some(Waiting {
            opened,
            idle: sharing.idle,
            still_listening: sharing.still_listening,
        }),
    )
}

/// What the main loop of a shared server waits on besides its sessions.
struct Waiting {
    opened: Receiver<Opened>,
    idle: Duration,
    still_listening: Box<dyn Fn() -> bool + Send>,
}

/// What the main loop received.
enum Event {
    Message(u32, Message),
    Gone(u32),
    Opened(Box<Opened>),
    File(notify::Result<notify::Event>),
    Live(live::ToMain),
    Timeout,
}

fn run(hub: &mut Hub, mut waiting: Option<Waiting>) -> Exit {
    let mut idle_since: Option<Instant> = None;
    let mut next_check = Instant::now() + SOCKET_CHECK;
    let mut listening = true;
    // When to give the operating system back the memory the last messages freed.
    let mut release_at: Option<Instant> = None;
    loop {
        let sessions: Vec<(u32, Receiver<Message>)> = hub
            .sessions
            .iter()
            .map(|(id, session)| (*id, session.receiver.clone()))
            .collect();
        let events: Option<Receiver<notify::Result<notify::Event>>> = match &hub.shared.watching {
            Watching::Server { events, .. } => Some(events.clone()),
            _ => None,
        };
        let live_requests = hub.shared.live.as_ref().map(|view| view.requests.clone());
        let opened = waiting
            .as_ref()
            .filter(|_| listening)
            .map(|waiting| waiting.opened.clone());
        let mut deadline = hub.view(hub.first(), |server| live::deadline(server));
        let mut earlier = |when: Instant| {
            deadline = Some(deadline.map_or(when, |deadline| deadline.min(when)));
        };
        if let Some(when) = release_at {
            earlier(when);
        }
        if let Some(waiting) = &waiting {
            if let Some(since) = idle_since {
                earlier(since + waiting.idle);
            }
            if listening {
                earlier(next_check);
            }
        }

        let event = {
            let mut select = Select::new();
            for (_, receiver) in &sessions {
                select.recv(receiver);
            }
            let events_at = events.as_ref().map(|events| select.recv(events));
            let live_at = live_requests.as_ref().map(|live| select.recv(live));
            let opened_at = opened.as_ref().map(|opened| select.recv(opened));
            let operation = match deadline {
                Some(deadline) => select.select_deadline(deadline).ok(),
                None => Some(select.select()),
            };
            match operation {
                None => Event::Timeout,
                Some(operation) => {
                    let index = operation.index();
                    if let Some((id, receiver)) = sessions.get(index) {
                        match operation.recv(receiver) {
                            Ok(message) => Event::Message(*id, message),
                            Err(_) => Event::Gone(*id),
                        }
                    } else if Some(index) == events_at {
                        match operation.recv(events.as_ref().expect("selected")) {
                            Ok(event) => Event::File(event),
                            Err(_) => Event::Timeout,
                        }
                    } else if Some(index) == live_at {
                        match operation.recv(live_requests.as_ref().expect("selected")) {
                            Ok(request) => Event::Live(request),
                            Err(_) => Event::Timeout,
                        }
                    } else if Some(index) == opened_at {
                        match operation.recv(opened.as_ref().expect("selected")) {
                            Ok(new) => Event::Opened(Box::new(new)),
                            Err(_) => {
                                listening = false;
                                Event::Timeout
                            }
                        }
                    } else {
                        Event::Timeout
                    }
                }
            }
        };

        let worked = !matches!(event, Event::Timeout);
        match event {
            Event::Message(id, message) => {
                if let Some(exit) = hub.handle(id, message)
                    && waiting.is_none()
                {
                    return exit;
                }
            }
            Event::Gone(id) => {
                let shut_down = hub
                    .sessions
                    .get(&id)
                    .is_some_and(|session| session.shut_down);
                hub.end(id);
                if waiting.is_none() {
                    return Exit::Failed(
                        if shut_down {
                            "the client closed the connection after shutdown without exit"
                        } else {
                            "the client closed the connection without shutdown"
                        }
                        .to_owned(),
                    );
                }
            }
            Event::Opened(new) => {
                let id = hub.add(*new);
                hub.view(id, plugins::announce);
            }
            Event::File(event) => {
                watch::server_event(hub, event);
            }
            Event::Live(request) => live::request(hub, request),
            Event::Timeout => {
                hub.view(hub.first(), live::expire);
            }
        }
        if worked {
            release_at = Some(Instant::now() + memory::IDLE);
        } else if release_at.is_some_and(|when| Instant::now() >= when) {
            memory::release_freed();
            release_at = None;
        }

        if let Some(waiting) = &mut waiting {
            let now = Instant::now();
            if listening && now >= next_check {
                next_check = now + SOCKET_CHECK;
                if !(waiting.still_listening)() {
                    listening = false;
                }
            }
            if hub.sessions.is_empty() {
                if !listening {
                    return Exit::Clean;
                }
                let since = *idle_since.get_or_insert(now);
                if now >= since + waiting.idle {
                    return Exit::Clean;
                }
            } else {
                idle_since = None;
            }
        }
    }
}

/// Answer `initialize` with an error the client shows, then wait for the client to go away.
fn refuse(connection: &Connection, id: RequestId, message: String) -> Exit {
    let response = Response::new_err(id, ErrorCode::RequestFailed as i32, message.clone());
    let _ = connection.sender.send(response.into());
    wait_for_the_client_to_leave(connection);
    Exit::Failed(message)
}

/// Answer nothing more until the client sends `exit` or closes the connection, so the
/// message that explains the failure reaches the client before the process ends.
fn wait_for_the_client_to_leave(connection: &Connection) {
    for message in &connection.receiver {
        match message {
            Message::Notification(notification) if notification.method == "exit" => break,
            Message::Request(request) => {
                let response = Response::new_err(
                    request.id,
                    ErrorCode::ServerNotInitialized as i32,
                    "the server did not start".to_owned(),
                );
                let _ = connection.sender.send(response.into());
            }
            _ => {}
        }
    }
}
