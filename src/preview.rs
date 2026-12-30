//! `lsg preview`: serve a garden's pages on this computer, rendered as `lsg publish` renders
//! them, from the files on disk.
//!
//! Each preparation of the garden runs [`preview_site`] on a thread of its own. The main
//! thread forwards the connection threads' requests to the newest finished preparation, and
//! after a change renders each changed page from its new text against that preparation, so a
//! saved page shows at once. It then prepares the garden again in the background, and the new
//! preparation takes over when it is done. Pages already sent stay in a cache, which each new
//! preparation empties, so a page comes back without rendering it again.
//!
//! Each page carries a tag naming its bytes, and its reload script waits on
//! `/_lsg/revision?route=…&seen=TAG`, so a page reloads when its own bytes change.

use std::collections::{BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use logseq_gardener_sdk::{
    garden_settings::GardenSettings,
    index::{ASSETS_DIRECTORY, CONFIG_PATH},
    page_urls::PageUrlError,
    publishing::NamespaceSelection,
    site::serving::{self, content_type, percent_decode},
    site::{Answer, PreviewSite, SiteError, preview_site},
};
use notify::{RecursiveMode, Watcher};

use crate::cli::{Failure, Response};

mod shared;

/// How long the garden must be quiet after a change before the changed pages are rendered and
/// the garden is prepared again, so a save that writes several files does this once.
const QUIET: Duration = Duration::from_millis(150);

/// How often the watcher compares modification times where it has no file events.
const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// How long a reload request waits for its page to change before it answers anyway.
const RELOAD_WAIT: Duration = Duration::from_secs(25);

#[cfg(target_os = "macos")]
type GardenWatcher = logseq_gardener_lsp::poll::PollWatcher;
#[cfg(not(target_os = "macos"))]
type GardenWatcher = notify::RecommendedWatcher;

/// Where to serve and what.
pub struct Request {
    pub graph: Option<PathBuf>,
    pub port: u16,
    /// Serve in this process, without the garden's shared server.
    pub alone: bool,
    /// Run the shared server of this garden, as `lsg preview` starts it.
    pub serve_garden: Option<PathBuf>,
}

pub(crate) fn failure(message: String, code: u8) -> Failure {
    Failure {
        message,
        code,
        diagnostics: String::new(),
    }
}

/// What the main thread hears: a request from a connection, a change, or news from a
/// preparation's thread.
enum Event {
    /// The reply may be [`Answer::Later`], which the connection's thread waits on.
    Get(String, Sender<Option<Answer>>),
    Open(PathBuf, Sender<Result<String, String>>),
    /// A file changed, by its path, or something the watcher could not name.
    Changed(Option<PathBuf>),
    /// An editor saved the file at this path, so there is no need to wait for more changes.
    Saved(PathBuf),
    /// Preparation `id` is done and answers jobs sent to `jobs`; `summary` says how it went.
    Ready {
        id: u64,
        jobs: Sender<Job>,
        summary: String,
    },
    /// Preparation `id` failed, or its thread stopped before it was done.
    Failed {
        id: u64,
        error: Result<SiteError, String>,
    },
}

/// What a preparation's thread is asked to do.
enum Job {
    Get(String, Sender<Option<Answer>>),
    Open(PathBuf, Sender<Result<String, String>>),
    /// Render each file from its text: the routes and bytes, or the first file that cannot be
    /// rendered alone and why.
    Render(Vec<(PathBuf, String)>, Sender<Rendering>),
}

/// The routes and bytes of rendered pages, or the file that cannot be rendered alone and why.
type Rendering = Result<Vec<(String, Vec<u8>)>, (PathBuf, String)>;

/// What the connection threads share.
struct Shared {
    /// Counts preparations.
    revision: AtomicU64,
    /// Files already sent, by route.
    cache: Mutex<HashMap<String, Vec<u8>>>,
    /// Counts changes to the bytes served, and wakes the reload requests that wait on it.
    changes: (Mutex<u64>, Condvar),
    events: Mutex<Sender<Event>>,
    root: PathBuf,
    log: Log,
}

impl Shared {
    /// Wake every reload request, so each compares its page again.
    fn wake(&self) {
        let (count, condvar) = &self.changes;
        *count.lock().expect("changes lock") += 1;
        condvar.notify_all();
    }
}

pub fn run(request: Request) -> Result<Response, Failure> {
    if let Some(root) = request.serve_garden {
        #[cfg(unix)]
        return shared::serve_garden(&root);
        #[cfg(not(unix))]
        {
            let _ = root;
            return Err(failure(
                "lsg preview shares a server only on Linux and macOS".to_owned(),
                1,
            ));
        }
    }
    let root = match request.graph {
        Some(graph) => graph,
        None => {
            let here = std::env::current_dir().map_err(|error| {
                failure(format!("cannot read the working directory: {error}"), 1)
            })?;
            here.ancestors()
                .find(|folder| folder.join(CONFIG_PATH).is_file())
                .map(Path::to_path_buf)
                .ok_or_else(|| {
                    failure(
                        format!(
                            "no logseq/config.edn at or above {}; pass --graph PATH; use 'lsg preview help'",
                            here.display()
                        ),
                        2,
                    )
                })?
        }
    };
    let root = root.canonicalize().map_err(|error| {
        failure(
            format!("cannot read the garden at {}: {error}", root.display()),
            1,
        )
    })?;
    // Windows always serves alone.
    #[cfg(not(unix))]
    let _ = request.alone;
    #[cfg(unix)]
    if !request.alone && request.port == 0 {
        match shared::join(&root) {
            shared::Joined::Ended(result) => return result,
            shared::Joined::Alone(reason) => {
                eprintln!("lsg preview: serving this garden alone: {reason}");
            }
        }
    }
    let preview = Preview::start(&root, listen(request.port)?, Log::default())?;
    read_paths(preview.saved());
    // The address is the first line, so an editor can open a page as soon as it reads it.
    println!("{}", preview.address);
    let _ = std::io::stdout().flush();
    preview.run()
}

/// Listen on `port` of `127.0.0.1`, or on a free port when it is 0.
fn listen(port: u16) -> Result<TcpListener, Failure> {
    TcpListener::bind(("127.0.0.1", port))
        .map_err(|error| failure(format!("cannot listen on 127.0.0.1:{port}: {error}"), 1))
}

/// How many of its latest messages a shared server sends an editor that joins.
const LOG_REPLAY: usize = 200;

/// Where the preview's messages go: stderr, and each editor of a shared server.
#[derive(Clone, Default)]
struct Log {
    state: Arc<Mutex<LogState>>,
}

#[derive(Default)]
struct LogState {
    sessions: HashMap<usize, Box<dyn Write + Send>>,
    /// The latest messages, so an editor that joins after the garden was prepared still
    /// sees what preparing it said.
    recent: std::collections::VecDeque<String>,
}

impl Log {
    /// Print `message` on stderr and send it to every session, forgetting a session that
    /// cannot take it.
    fn line(&self, message: &str) {
        eprintln!("{message}");
        let mut state = self.state.lock().expect("log lock");
        if state.recent.len() == LOG_REPLAY {
            state.recent.pop_front();
        }
        state.recent.push_back(message.to_owned());
        state
            .sessions
            .retain(|_, writer| writer.write_all(format!("{message}\n").as_bytes()).is_ok());
    }
}

/// A preview that listens and watches the garden, ready to prepare it and answer.
struct Preview {
    root: PathBuf,
    address: String,
    folders: Folders,
    shared: Arc<Shared>,
    events: Receiver<Event>,
    sender: Sender<Event>,
    _watcher: GardenWatcher,
}

impl Preview {
    /// Watch the garden at `root` and answer the browser's requests on `listener`.
    fn start(root: &Path, listener: TcpListener, log: Log) -> Result<Self, Failure> {
        let address = listener
            .local_addr()
            .map_err(|error| failure(format!("cannot read the server's address: {error}"), 1))?;
        let (sender, events) = channel();
        let folders = Folders::read(root);
        let watcher = watch(root, &folders, sender.clone())
            .map_err(|error| failure(format!("cannot watch the garden for changes: {error}"), 1))?;
        let shared = Arc::new(Shared {
            revision: AtomicU64::new(0),
            cache: Mutex::new(HashMap::new()),
            changes: (Mutex::new(0), Condvar::new()),
            events: Mutex::new(sender.clone()),
            root: root.to_owned(),
            log,
        });
        {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    let shared = Arc::clone(&shared);
                    std::thread::spawn(move || {
                        let _ = respond(stream, &shared);
                    });
                }
            });
        }
        Ok(Self {
            root: root.to_owned(),
            address: format!("http://{address}/"),
            folders,
            shared,
            events,
            sender,
            _watcher: watcher,
        })
    }

    /// Tell the preview that an editor saved the file at a path.
    fn saved(&self) -> impl Fn(PathBuf) + Clone + Send + 'static {
        let sender = self.sender.clone();
        move |path| {
            let _ = sender.send(Event::Saved(path));
        }
    }

    /// Prepare the garden and answer requests until the first preparation fails.
    fn run(self) -> Result<Response, Failure> {
        serve(
            &self.root,
            self.folders,
            &self.shared,
            &self.events,
            &self.sender,
        )
    }
}

/// Treat each line of standard input as the path of a changed file, so an editor can say it
/// saved a file without waiting for the watcher. The end of input stops only this reader.
fn read_paths(saved: impl Fn(PathBuf) + Send + 'static) {
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            let line = line.trim();
            if !line.is_empty() {
                saved(line.into());
            }
        }
    });
}

/// A page rendered from new text, served until a preparation that read the text takes over.
struct Rendered {
    bytes: Vec<u8>,
    /// The change batch it came from.
    batch: u64,
}

/// What the main thread keeps.
struct Server<'s> {
    root: &'s Path,
    shared: &'s Shared,
    sender: &'s Sender<Event>,
    left_out: BTreeSet<String>,
    /// The newest finished preparation.
    current: Option<Sender<Job>>,
    /// Requests that came before the first preparation finished.
    waiting: Vec<Event>,
    /// The running preparation's id and the newest change batch it read.
    preparing: Option<(u64, u64)>,
    next_id: u64,
    /// A change came while a preparation ran, so another must follow it.
    again: bool,
    /// Changes since the last batch, and when the last one came.
    changed: BTreeSet<PathBuf>,
    unnamed_change: bool,
    changed_at: Option<Instant>,
    batch: u64,
    rendered: HashMap<String, Rendered>,
    /// Each page file's text when it was last reported changed.
    texts: HashMap<PathBuf, String>,
    /// The folders the watcher watches.
    folders: Folders,
}

/// Prepare the garden and answer requests, rendering changed pages and preparing again after
/// every change, until the first preparation fails for a reason other than two pages that
/// share a title or a URL.
fn serve(
    root: &Path,
    folders: Folders,
    shared: &Shared,
    events: &Receiver<Event>,
    sender: &Sender<Event>,
) -> Result<Response, Failure> {
    let mut server = Server {
        root,
        shared,
        sender,
        left_out: BTreeSet::new(),
        current: None,
        waiting: Vec::new(),
        preparing: None,
        next_id: 0,
        again: false,
        changed: BTreeSet::new(),
        unnamed_change: false,
        changed_at: None,
        batch: 0,
        rendered: HashMap::new(),
        texts: HashMap::new(),
        folders,
    };
    server.prepare();
    loop {
        let event = match server.changed_at {
            Some(at) => match events.recv_timeout(QUIET.saturating_sub(at.elapsed())) {
                Ok(event) => event,
                Err(RecvTimeoutError::Timeout) => {
                    server.changes_settled();
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return Ok(String::new().into()),
            },
            None => match events.recv() {
                Ok(event) => event,
                Err(_) => return Ok(String::new().into()),
            },
        };
        server.handle(event)?;
    }
}

impl Server<'_> {
    /// Start a preparation on a thread of its own, reading every change batch so far.
    fn prepare(&mut self) {
        self.next_id += 1;
        let id = self.next_id;
        self.preparing = Some((id, self.batch));
        let root = self.root.to_owned();
        let left_out: Vec<String> = self.left_out.iter().cloned().collect();
        let sender = self.sender.clone();
        std::thread::spawn(move || prepare(id, &root, &left_out, &sender));
    }

    /// Send `job` to the newest preparation, or keep it until a preparation is done. When the
    /// newest preparation's thread has stopped, prepare the garden again.
    fn forward(&mut self, job: Job) {
        let job = match &self.current {
            Some(jobs) => match jobs.send(job) {
                Ok(()) => return,
                Err(std::sync::mpsc::SendError(job)) => job,
            },
            None => job,
        };
        if self.current.take().is_some() {
            self.shared
                .log
                .line("lsg preview: the prepared garden stopped answering; preparing it again");
        }
        self.waiting.push(match job {
            Job::Get(route, reply) => Event::Get(route, reply),
            Job::Open(source, reply) => Event::Open(source, reply),
            Job::Render(..) => return,
        });
        if self.preparing.is_none() {
            self.prepare();
        }
    }

    fn handle(&mut self, event: Event) -> Result<(), Failure> {
        match event {
            Event::Get(route, reply) => {
                if let Some(page) = self.rendered.get(&route) {
                    let _ = reply.send(Some(Answer::Ready(page.bytes.clone())));
                } else {
                    self.forward(Job::Get(route, reply));
                }
            }
            Event::Open(source, reply) => self.forward(Job::Open(source, reply)),
            Event::Changed(path) => {
                match path.map(|path| self.relative(&path)) {
                    Some(Some(path)) => {
                        self.changed.insert(path);
                    }
                    Some(None) => {}
                    None => self.unnamed_change = true,
                }
                self.changed_at = Some(Instant::now());
            }
            Event::Saved(path) => {
                // The editor names every file it writes; keep the ones the watcher watches.
                if let Some(path) = self.relative(&path)
                    && self.folders.covers(&path)
                {
                    self.changed.insert(path);
                    // The editor has finished writing, so settle now.
                    self.changed_at = Some(
                        Instant::now()
                            .checked_sub(QUIET)
                            .unwrap_or_else(Instant::now),
                    );
                }
            }
            Event::Ready { id, jobs, summary } => {
                if self.preparing.is_some_and(|(running, _)| running == id) {
                    let (_, read) = self.preparing.take().expect("a running preparation");
                    // Dropping the old sender lets the old preparation's thread finish.
                    self.current = Some(jobs);
                    self.rendered.retain(|_, page| page.batch > read);
                    let revision = {
                        let mut cache = self.shared.cache.lock().expect("cache lock");
                        cache.clear();
                        self.shared.revision.fetch_add(1, Ordering::SeqCst) + 1
                    };
                    self.shared.wake();
                    self.shared
                        .log
                        .line(&format!("lsg preview: {summary}, revision {revision}"));
                    for event in std::mem::take(&mut self.waiting) {
                        self.handle(event)?;
                    }
                    if std::mem::take(&mut self.again) {
                        self.prepare();
                    }
                }
            }
            Event::Failed { id, error } => {
                if !self.preparing.is_some_and(|(running, _)| running == id) {
                    return Ok(());
                }
                self.preparing = None;
                let clash = error.as_ref().ok().and_then(clashing_title);
                let error = match error {
                    Ok(error) => error.to_string(),
                    Err(error) => error,
                };
                match clash {
                    Some(title) if self.left_out.insert(title.clone()) => {
                        self.shared
                            .log
                            .line(&format!("lsg preview: left out {title}: {error}"));
                        self.prepare();
                    }
                    _ if self.current.is_none() => {
                        return Err(failure(format!("cannot prepare the garden: {error}"), 1));
                    }
                    // Keep serving the newest preparation; the next change tries again.
                    _ => {
                        self.shared
                            .log
                            .line(&format!("lsg preview: cannot prepare the garden: {error}"));
                        if std::mem::take(&mut self.again) {
                            self.prepare();
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// The path of `path` inside the garden, or `None` when it is outside the garden or the
    /// watcher ignores it.
    fn relative(&self, path: &Path) -> Option<PathBuf> {
        let absolute = if path.is_absolute() {
            path.to_owned()
        } else {
            self.root.join(path)
        };
        // A deleted file has no canonical path; its folder may.
        let absolute = absolute.canonicalize().unwrap_or_else(|_| {
            match (absolute.parent(), absolute.file_name()) {
                (Some(folder), Some(name)) => folder
                    .canonicalize()
                    .map_or_else(|_| absolute.clone(), |folder| folder.join(name)),
                _ => absolute.clone(),
            }
        });
        let inside = absolute.strip_prefix(self.root).ok()?;
        watched(self.root, &absolute).then(|| inside.to_owned())
    }

    /// The garden has been quiet since the last change: render the changed pages from their
    /// new text, then prepare the garden again.
    fn changes_settled(&mut self) {
        self.changed_at = None;
        let changed = std::mem::take(&mut self.changed);
        let unnamed = std::mem::take(&mut self.unnamed_change);
        // A page's text, or `None` for a file that is not a page Markdown file or is gone.
        let mut files: Vec<(PathBuf, Option<String>)> = Vec::new();
        for path in changed {
            // A folder changes when a file in it is written, added or removed, and the watcher
            // reports that file too.
            if self.root.join(&path).is_dir() {
                continue;
            }
            let is_markdown = path.extension().is_some_and(|extension| extension == "md");
            let text = is_markdown
                .then(|| std::fs::read_to_string(self.root.join(&path)).ok())
                .flatten();
            // The editor and the watcher both report a save; the second report changes nothing.
            if text.is_some() && self.texts.get(&path) == text.as_ref() {
                continue;
            }
            match &text {
                Some(text) => self.texts.insert(path.clone(), text.clone()),
                None => self.texts.remove(&path),
            };
            files.push((path, text));
        }
        if files.is_empty() && !unnamed {
            return;
        }
        self.batch += 1;
        if !unnamed {
            self.render(files);
        }
        if self.preparing.is_some() {
            self.again = true;
        } else {
            self.prepare();
        }
    }

    /// Render each changed file from its text against the newest preparation, when each one is
    /// a page it can render alone, and serve the pages from now on.
    fn render(&mut self, files: Vec<(PathBuf, Option<String>)>) {
        let Some(jobs) = &self.current else { return };
        let started = Instant::now();
        let names: Vec<String> = files
            .iter()
            .map(|(path, _)| path.display().to_string())
            .collect();
        let mut pages = Vec::new();
        for (path, text) in files {
            match text {
                Some(text) => pages.push((path, text)),
                None => {
                    self.shared.log.line(&format!(
                        "lsg preview: {} is not a page; the change shows once the garden is prepared again",
                        path.display()
                    ));
                    return;
                }
            }
        }
        let (reply, answer) = channel();
        if jobs.send(Job::Render(pages, reply)).is_err() {
            return;
        }
        match answer.recv() {
            Ok(Ok(pages)) => {
                // Only the page itself is replaced: the reference fragments a render adds are
                // named by the pages that link to it, which the new text does not change.
                {
                    let mut cache = self.shared.cache.lock().expect("cache lock");
                    for (route, bytes) in pages {
                        cache.insert(route.clone(), bytes.clone());
                        self.rendered.insert(
                            route,
                            Rendered {
                                bytes,
                                batch: self.batch,
                            },
                        );
                    }
                }
                self.shared.wake();
                self.shared.log.line(&format!(
                    "lsg preview: rendered {} from its new text in {} ms",
                    names.join(", "),
                    started.elapsed().as_millis()
                ));
            }
            Ok(Err((path, reason))) => self.shared.log.line(&format!(
                "lsg preview: the change to {} shows once the garden is prepared again: {reason}",
                path.display()
            )),
            Err(_) => {}
        }
    }
}

/// Prepare the garden on this thread, tell the main thread, and answer its jobs until it
/// drops the sender.
fn prepare(id: u64, root: &Path, left_out: &[String], sender: &Sender<Event>) {
    /// Tells the main thread when the preparation stops before it is done, such as after a
    /// panic, so the preview neither waits forever nor stops preparing.
    struct Unfinished<'s> {
        id: u64,
        sender: &'s Sender<Event>,
        done: bool,
    }
    impl Drop for Unfinished<'_> {
        fn drop(&mut self) {
            if !self.done {
                let _ = self.sender.send(Event::Failed {
                    id: self.id,
                    error: Err("the preparation stopped before it was done".to_owned()),
                });
            }
        }
    }
    let mut unfinished = Unfinished {
        id,
        sender,
        done: false,
    };
    let started = Instant::now();
    let (settings, _) = GardenSettings::read(root);
    let excluded: Vec<&str> = left_out.iter().map(String::as_str).collect();
    let selection = match NamespaceSelection::new(&[], &excluded) {
        Ok(selection) => selection.including_all(),
        Err(error) => {
            unfinished.done = true;
            let _ = sender.send(Event::Failed {
                id,
                error: Err(format!("cannot leave out a page: {error}")),
            });
            return;
        }
    };
    let options = serving::local_options();
    let result = preview_site(
        root,
        settings.filename_format,
        &selection,
        &options,
        &mut |site| {
            let phases: Vec<String> = site
                .report()
                .timings
                .phases()
                .iter()
                .map(|phase| format!("{} {} ms", phase.phase, phase.elapsed.as_millis()))
                .collect();
            let summary = format!(
                "prepared {} pages in {} ms ({})",
                site.report().pages,
                started.elapsed().as_millis(),
                phases.join(", ")
            );
            let (jobs, queue) = channel();
            unfinished.done = true;
            if sender.send(Event::Ready { id, jobs, summary }).is_ok() {
                answer(site, &queue);
            }
        },
    );
    if let Err(error) = result {
        unfinished.done = true;
        let _ = sender.send(Event::Failed {
            id,
            error: Ok(error),
        });
    }
}

/// The title to leave out when two pages share a title or a URL: every page with it goes.
fn clashing_title(error: &SiteError) -> Option<String> {
    match error {
        SiteError::Collision { title, .. } => Some(title.clone()),
        SiteError::PageUrl(PageUrlError::Collision { second, .. }) => Some(second.clone()),
        SiteError::PageUrl(PageUrlError::Reserved { title, .. }) => Some(title.clone()),
        _ => None,
    }
}

/// Answer the main thread's jobs from one prepared site until the main thread moves on to a
/// newer preparation.
fn answer(site: &mut PreviewSite<'_>, jobs: &Receiver<Job>) {
    for job in jobs {
        match job {
            Job::Get(route, reply) => {
                let _ = reply.send(site.answer(&route));
            }
            Job::Open(source, reply) => {
                let answer = match site.route(&source) {
                    Some(route) => Ok(route.to_owned()),
                    None => Err(site.notice(&source).map_or_else(
                        || {
                            format!(
                                "{} is not a page of this garden that lsg publishes.",
                                source.display()
                            )
                        },
                        |notice| format!("{}: {notice}.", source.display()),
                    )),
                };
                let _ = reply.send(answer);
            }
            Job::Render(files, reply) => {
                let mut pages = Vec::new();
                let mut failed = None;
                for (path, text) in files {
                    let Some(route) = site.route(&path).map(str::to_owned) else {
                        failed = Some((path, "it is not a page of the prepared site".to_owned()));
                        break;
                    };
                    match site.render_text(&path, &text) {
                        Ok(bytes) => pages.push((route, bytes)),
                        Err(reason) => {
                            failed = Some((path, reason.to_string()));
                            break;
                        }
                    }
                }
                let _ = reply.send(failed.map_or(Ok(pages), Err));
            }
        }
    }
}

/// The folders the preview watches: the note folders and `assets/` with their subfolders, and
/// `logseq/`, the garden root and each other folder that holds a Markdown file Logseq reads,
/// without their subfolders.
struct Folders {
    recursive: Vec<PathBuf>,
    flat: BTreeSet<PathBuf>,
}

impl Folders {
    fn read(root: &Path) -> Self {
        // The note folders `logseq/config.edn` names when the preview starts.
        let notes = logseq_gardener_sdk::note_folders::NoteFolders::read(root).0;
        let recursive: Vec<PathBuf> = notes
            .iter()
            .map(PathBuf::from)
            .chain([PathBuf::from(ASSETS_DIRECTORY)])
            .collect();
        let mut flat = BTreeSet::from([PathBuf::new()]);
        if let Some(folder) = Path::new(CONFIG_PATH).parent() {
            flat.insert(folder.to_owned());
        }
        let outside =
            logseq_gardener_sdk::garden::outside_note_files(root, &notes).unwrap_or_default();
        for folder in outside.iter().filter_map(|path| path.parent()) {
            if !recursive.iter().any(|name| folder.starts_with(name)) {
                flat.insert(folder.to_owned());
            }
        }
        Self { recursive, flat }
    }

    /// Whether the watcher sees a change to `path`, relative to the garden root.
    fn covers(&self, path: &Path) -> bool {
        self.recursive.iter().any(|folder| path.starts_with(folder))
            || path
                .parent()
                .is_some_and(|folder| self.flat.contains(folder))
    }
}

/// Watch the pages folder, the journals folder and `assets/` and their subfolders, `logseq/`
/// for `config.edn`, and the root and each other folder that holds a Markdown file Logseq
/// reads, as `lsg lsp` does.
fn watch(root: &Path, folders: &Folders, sender: Sender<Event>) -> notify::Result<GardenWatcher> {
    let sender = Mutex::new(sender);
    let garden = root.to_owned();
    let mut watcher = GardenWatcher::new(
        move |event: notify::Result<notify::Event>| {
            let Ok(event) = event else { return };
            if matches!(event.kind, notify::EventKind::Access(_)) {
                return;
            }
            let sender = sender.lock().expect("sender lock");
            // An event that names no file, such as a rescan, may have changed any page.
            if event.paths.is_empty() {
                let _ = sender.send(Event::Changed(None));
            }
            for path in event.paths.iter().filter(|path| watched(&garden, path)) {
                let _ = sender.send(Event::Changed(Some(path.clone())));
            }
        },
        notify::Config::default().with_poll_interval(POLL_INTERVAL),
    )?;
    for folder in &folders.recursive {
        let path = root.join(folder);
        if path.is_dir() {
            watcher.watch(&path, RecursiveMode::Recursive)?;
        }
    }
    for folder in &folders.flat {
        let path = root.join(folder);
        if path.is_dir() {
            watcher.watch(&path, RecursiveMode::NonRecursive)?;
        }
    }
    Ok(watcher)
}

/// Whether a change to `path` can change a page of the garden at `root`: no hidden file or
/// folder inside the garden, such as an editor's swap file, and no backup Logseq writes. Only
/// the part of the path inside the garden counts, so a garden kept in a hidden folder, such as
/// `~/.notes/garden`, is still watched.
fn watched(root: &Path, path: &Path) -> bool {
    let inside = path.strip_prefix(root).unwrap_or(path);
    !inside.components().any(|component| {
        let name = component.as_os_str().to_string_lossy();
        name.starts_with('.') || name == "bak" || name.ends_with('~')
    })
}

/// Read one request from `stream` and answer it.
fn respond(stream: TcpStream, shared: &Shared) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    // The headers say nothing the server uses; read them so the browser sees an answer.
    let mut header = String::new();
    while reader.read_line(&mut header)? > 2 {
        header.clear();
    }
    let mut words = line.split_whitespace();
    let method = words.next().unwrap_or_default();
    let target = words.next().unwrap_or("/");
    let mut stream = stream;
    if method != "GET" && method != "HEAD" {
        return send(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain",
            b"GET only\n",
            method,
        );
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let parameter = |name: &str| {
        query
            .split('&')
            .find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
            .map(percent_decode)
    };
    let route = path.trim_start_matches('/');
    if route == "_lsg/revision" {
        let answer = match parameter("route") {
            Some(route) => {
                let seen = parameter("seen").unwrap_or_default();
                wait_for_change(shared, &normalize(&route), &seen)
            }
            None => shared.revision.load(Ordering::SeqCst).to_string(),
        };
        return send(
            &mut stream,
            "200 OK",
            "text/plain",
            answer.as_bytes(),
            method,
        );
    }
    if route == "_lsg/open" {
        let file = PathBuf::from(parameter("file").unwrap_or_default());
        let relative = file
            .canonicalize()
            .ok()
            .and_then(|file| file.strip_prefix(&shared.root).ok().map(Path::to_path_buf))
            .unwrap_or(file);
        let (reply, answer) = channel();
        let sent = shared
            .events
            .lock()
            .expect("events lock")
            .send(Event::Open(relative, reply));
        return match sent.ok().and_then(|()| answer.recv().ok()) {
            Some(Ok(route)) => {
                let head = format!(
                    "HTTP/1.1 302 Found\r\nLocation: /{route}\r\nCache-Control: no-store\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                stream.write_all(head.as_bytes())
            }
            // The file may become a page after the next preparation, so look again then.
            Some(Err(notice)) => send(
                &mut stream,
                "404 Not Found",
                "text/html; charset=utf-8",
                notice_page(&notice)
                    .replacen(
                        "</head>",
                        &format!(
                            "{}</head>",
                            revision_script(shared.revision.load(Ordering::SeqCst))
                        ),
                        1,
                    )
                    .as_bytes(),
                method,
            ),
            None => send(
                &mut stream,
                "503 Service Unavailable",
                "text/plain",
                b"the preview is stopping\n",
                method,
            ),
        };
    }
    let route = normalize(route);
    let Some(bytes) = bytes_at(shared, &route) else {
        let notice = format!(
            "This garden has no page at /{route}. Open a page from your editor, or start from the home page at /."
        );
        let page = notice_page(&notice).replacen(
            "</head>",
            &format!("{}</head>", reload_script(&route, NO_PAGE)),
            1,
        );
        return send(
            &mut stream,
            "404 Not Found",
            "text/html; charset=utf-8",
            page.as_bytes(),
            method,
        );
    };
    let kind = content_type(&route);
    if kind.starts_with("text/html") {
        let html = String::from_utf8_lossy(&bytes).replacen(
            "</head>",
            &format!("{}</head>", reload_script(&route, &tag(&bytes))),
            1,
        );
        return send(&mut stream, "200 OK", kind, html.as_bytes(), method);
    }
    send(&mut stream, "200 OK", kind, &bytes, method)
}

/// The route a request path names: a folder's `index.html` is the folder's page, and the one
/// at the root is the home page.
fn normalize(route: &str) -> String {
    match route {
        "" => "index.html".to_owned(),
        route => match route.strip_suffix("/index.html") {
            Some(folder) => format!("{folder}/"),
            None => route.to_owned(),
        },
    }
}

/// The bytes the preview serves at `route` now, from the cache or the newest preparation.
fn bytes_at(shared: &Shared, route: &str) -> Option<Vec<u8>> {
    let revision = shared.revision.load(Ordering::SeqCst);
    let cached = shared.cache.lock().expect("cache lock").get(route).cloned();
    if cached.is_some() {
        return cached;
    }
    let (reply, answer) = channel();
    let sent = shared
        .events
        .lock()
        .expect("events lock")
        .send(Event::Get(route.to_owned(), reply));
    // Wait here, not on the main thread, so other pages answer meanwhile.
    let bytes = sent
        .ok()
        .and_then(|()| answer.recv().ok())
        .flatten()?
        .wait()?;
    // A newer preparation emptied the cache; leave it for the new files.
    let mut cache = shared.cache.lock().expect("cache lock");
    if shared.revision.load(Ordering::SeqCst) == revision {
        cache
            .entry(route.to_owned())
            .or_insert_with(|| bytes.clone());
    }
    Some(bytes)
}

/// What a reload request answers for a route the preview has no file at.
const NO_PAGE: &str = "-";

/// A short name for `bytes`, which changes when they change.
fn tag(bytes: &[u8]) -> String {
    let mut hasher = std::hash::DefaultHasher::new();
    bytes.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The tag of the bytes at `route` once it differs from `seen`, or after [`RELOAD_WAIT`].
fn wait_for_change(shared: &Shared, route: &str, seen: &str) -> String {
    let deadline = Instant::now() + RELOAD_WAIT;
    let (count, condvar) = &shared.changes;
    loop {
        let before = *count.lock().expect("changes lock");
        let now = bytes_at(shared, route).map_or_else(|| NO_PAGE.to_owned(), |bytes| tag(&bytes));
        let left = deadline.saturating_duration_since(Instant::now());
        if now != seen || left.is_zero() {
            return now;
        }
        let guard = count.lock().expect("changes lock");
        // A change between reading the bytes and taking the lock has already counted.
        if *guard == before {
            let _ = condvar
                .wait_timeout_while(guard, left, |count| *count == before)
                .expect("changes lock");
        }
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

/// The script that reloads the page once the preview serves other bytes at its route.
/// A hidden tab stops asking, so its waiting request does not hold one of the few connections
/// a browser opens to the preview.
fn reload_script(route: &str, tag: &str) -> String {
    // `</` cannot end the script early inside the strings.
    let route = serde_json::to_string(route)
        .unwrap_or_default()
        .replace("</", "<\\/");
    format!(
        "<script data-lsg-preview>(()=>{{const route={route},seen='{tag}';const wait=async()=>{{if(document.hidden){{await new Promise(done=>document.addEventListener('visibilitychange',done,{{once:true}}));return wait()}}try{{const r=await fetch('/_lsg/revision?route='+encodeURIComponent(route)+'&seen='+seen,{{cache:'no-store'}});if((await r.text())!==seen){{location.reload();return}}}}catch(e){{await new Promise(done=>setTimeout(done,1000))}}wait()}};wait()}})()</script>"
    )
}

/// The script that reloads a page once the garden has been prepared again.
fn revision_script(revision: u64) -> String {
    format!(
        "<script data-lsg-preview>(()=>{{const seen='{revision}';setInterval(async()=>{{try{{const r=await fetch('/_lsg/revision',{{cache:'no-store'}});if((await r.text())!==seen)location.reload()}}catch(e){{}}}},1000)}})()</script>"
    )
}

/// A small page that says why there is nothing to show.
fn notice_page(text: &str) -> String {
    let text = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>lsg preview</title></head><body style=\"font:16px/1.5 system-ui,sans-serif;max-width:40rem;margin:3rem auto;padding:0 1rem\"><p>{text}</p></body></html>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_hidden_files_and_backups() {
        let root = Path::new("/g");
        assert!(watched(root, Path::new("/g/pages/Apple.md")));
        assert!(!watched(root, Path::new("/g/pages/.Apple.md.swp")));
        assert!(!watched(root, Path::new("/g/logseq/bak/pages/Apple.md")));
    }

    #[test]
    fn watches_a_garden_kept_in_a_hidden_folder() {
        let root = Path::new("/home/me/.notes/garden");
        assert!(watched(
            root,
            Path::new("/home/me/.notes/garden/pages/Apple.md")
        ));
        assert!(!watched(
            root,
            Path::new("/home/me/.notes/garden/pages/.Apple.md.swp")
        ));
    }
}
