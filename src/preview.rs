//! `lsg preview`: serve a garden's pages on this computer, rendered as `lsg publish` renders
//! them, from the files on disk.
//!
//! The main thread prepares the garden with [`preview_site`] and answers the connection
//! threads' requests from the prepared garden until a file changes; then it prepares the
//! garden again. Pages already sent stay in a cache, which each new preparation empties, so a
//! page comes back without rendering it again and keeps being served while the garden is
//! prepared again.

use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use logseq_gardener_sdk::{
    garden_settings::GardenSettings,
    index::{ASSETS_DIRECTORY, CONFIG_PATH},
    page_urls::PageUrlError,
    publishing::NamespaceSelection,
    site::{Answer, PageUrls, PreviewSite, SearchOptions, SiteError, SiteOptions, preview_site},
};
use notify::{RecursiveMode, Watcher};

use crate::cli::{Failure, Response};

/// How long the garden must be quiet after a change before it is prepared again, so a save
/// that writes several files prepares it once.
const QUIET: Duration = Duration::from_millis(150);

/// How often the watcher compares modification times where it has no file events.
const POLL_INTERVAL: Duration = Duration::from_secs(1);

#[cfg(target_os = "macos")]
type GardenWatcher = notify::PollWatcher;
#[cfg(not(target_os = "macos"))]
type GardenWatcher = notify::RecommendedWatcher;

/// Where to serve and what.
pub struct Request {
    pub graph: Option<PathBuf>,
    pub port: u16,
}

fn failure(message: String, code: u8) -> Failure {
    Failure {
        message,
        code,
        diagnostics: String::new(),
    }
}

/// What the main thread hears: a request from a connection, or a change on disk.
enum Event {
    /// The reply may be [`Answer::Later`], which the connection's thread waits on.
    Get(String, Sender<Option<Answer>>),
    Open(PathBuf, Sender<Result<String, String>>),
    Changed,
}

/// What the connection threads share.
struct Shared {
    /// Counts preparations; the page's reload script compares it.
    revision: AtomicU64,
    /// Files already sent in this revision, by route.
    cache: Mutex<HashMap<String, Vec<u8>>>,
    events: Mutex<Sender<Event>>,
    root: PathBuf,
}

pub fn run(request: Request) -> Result<Response, Failure> {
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
    let listener = TcpListener::bind(("127.0.0.1", request.port)).map_err(|error| {
        failure(
            format!("cannot listen on 127.0.0.1:{}: {error}", request.port),
            1,
        )
    })?;
    let address = listener
        .local_addr()
        .map_err(|error| failure(format!("cannot read the server's address: {error}"), 1))?;
    let (sender, events) = channel();
    let _watcher = watch(&root, sender.clone())
        .map_err(|error| failure(format!("cannot watch the garden for changes: {error}"), 1))?;
    let shared = Arc::new(Shared {
        revision: AtomicU64::new(0),
        cache: Mutex::new(HashMap::new()),
        events: Mutex::new(sender),
        root: root.clone(),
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
    // The address is the first line, so an editor can open a page as soon as it reads it.
    println!("http://{address}/");
    let _ = std::io::stdout().flush();
    serve(&root, &shared, &events)
}

/// Prepare the garden and answer requests, again after every change, until preparing fails
/// for a reason other than two pages that share a title or a URL.
fn serve(root: &Path, shared: &Shared, events: &Receiver<Event>) -> Result<Response, Failure> {
    let mut left_out: BTreeSet<String> = BTreeSet::new();
    loop {
        let started = Instant::now();
        let (settings, _) = GardenSettings::read(root);
        let excluded: Vec<&str> = left_out.iter().map(String::as_str).collect();
        let selection = NamespaceSelection::new(&[], &excluded)
            .map_err(|error| failure(format!("cannot leave out a page: {error}"), 1))?
            .including_all();
        let options = SiteOptions {
            journals: true,
            layout_cache: layout_cache(|name| std::env::var_os(name)),
            page_urls: PageUrls::Readable,
            // Only the person who runs the preview sees it, and they asked for the page.
            every_page: true,
            // Built the first time a page asks, so a garden that nobody searches costs nothing.
            search: Some(SearchOptions::default()),
            ..SiteOptions::default()
        };
        let mut changed = false;
        let result = preview_site(
            root,
            settings.filename_format,
            &selection,
            &options,
            &mut |site| {
                // Under the cache's lock, so a late graph file can't land in the new cache.
                let revision = {
                    let mut cache = shared.cache.lock().expect("cache lock");
                    cache.clear();
                    shared.revision.fetch_add(1, Ordering::SeqCst) + 1
                };
                let phases: Vec<String> = site
                    .report()
                    .timings
                    .phases()
                    .iter()
                    .map(|phase| format!("{} {} ms", phase.phase, phase.elapsed.as_millis()))
                    .collect();
                eprintln!(
                    "lsg preview: prepared {} pages in {} ms ({}), revision {revision}",
                    site.report().pages,
                    started.elapsed().as_millis(),
                    phases.join(", ")
                );
                changed = answer(site, shared, events);
            },
        );
        match result {
            Ok(_) if changed => continue,
            Ok(_) => return Ok(String::new().into()),
            Err(error) => match clashing_title(&error) {
                Some(title) if left_out.insert(title.clone()) => {
                    eprintln!("lsg preview: left out {title}: {error}");
                }
                _ => {
                    return Err(failure(format!("cannot prepare the garden: {error}"), 1));
                }
            },
        }
    }
}

/// The folder that keeps the graph view's layout between preparations and runs:
/// `lsg/graph-layout` in `$XDG_CACHE_HOME`, `~/.cache` or, on Windows, `%LOCALAPPDATA%`.
/// `None` when none of them names an absolute folder, and the graph is laid out every time.
fn layout_cache(var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let absolute = |name: &str| {
        var(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let base = absolute("XDG_CACHE_HOME").or_else(|| {
        if cfg!(windows) {
            absolute("LOCALAPPDATA")
        } else {
            absolute("HOME").map(|home| home.join(".cache"))
        }
    })?;
    Some(base.join("lsg").join("graph-layout"))
}

/// The title to leave out when two pages share a title or a URL: every page with it goes.
fn clashing_title(error: &SiteError) -> Option<String> {
    match error {
        SiteError::Collision { title } => Some(title.clone()),
        SiteError::PageUrl(PageUrlError::Collision { second, .. }) => Some(second.clone()),
        SiteError::PageUrl(PageUrlError::Reserved { title, .. }) => Some(title.clone()),
        _ => None,
    }
}

/// Answer requests until a file changes and the garden has been quiet for [`QUIET`].
/// Returns `false` when every sender is gone.
fn answer(site: &mut PreviewSite<'_>, shared: &Shared, events: &Receiver<Event>) -> bool {
    let mut changed_at: Option<Instant> = None;
    loop {
        let event = match changed_at {
            Some(at) => match events.recv_timeout(QUIET.saturating_sub(at.elapsed())) {
                Ok(event) => event,
                Err(RecvTimeoutError::Timeout) => return true,
                Err(RecvTimeoutError::Disconnected) => return false,
            },
            None => match events.recv() {
                Ok(event) => event,
                Err(_) => return false,
            },
        };
        match event {
            Event::Changed => changed_at = Some(Instant::now()),
            Event::Get(route, reply) => {
                let answer = site.answer(&route);
                if let Some(Answer::Ready(bytes)) = &answer {
                    shared
                        .cache
                        .lock()
                        .expect("cache lock")
                        .insert(route, bytes.clone());
                }
                let _ = reply.send(answer);
            }
            Event::Open(source, reply) => {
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
        }
    }
}

/// Watch the pages folder, the journals folder and `assets/` and their subfolders, `logseq/`
/// for `config.edn`, and the root and each other folder that holds a Markdown file Logseq
/// reads, as `lsg lsp` does.
fn watch(root: &Path, sender: Sender<Event>) -> notify::Result<GardenWatcher> {
    let sender = Mutex::new(sender);
    let garden = root.to_owned();
    let mut watcher = GardenWatcher::new(
        move |event: notify::Result<notify::Event>| {
            let Ok(event) = event else { return };
            if matches!(event.kind, notify::EventKind::Access(_)) {
                return;
            }
            if event.paths.iter().any(|path| watched(&garden, path)) {
                let _ = sender.lock().expect("sender lock").send(Event::Changed);
            }
        },
        notify::Config::default().with_poll_interval(POLL_INTERVAL),
    )?;
    // The note folders `logseq/config.edn` names when the preview starts.
    let folders = logseq_gardener_sdk::note_folders::NoteFolders::read(root).0;
    for folder in folders.iter().chain([Path::new(ASSETS_DIRECTORY)]) {
        let path = root.join(folder);
        if path.is_dir() {
            watcher.watch(&path, RecursiveMode::Recursive)?;
        }
    }
    if let Some(folder) = root.join(CONFIG_PATH).parent() {
        watcher.watch(folder, RecursiveMode::NonRecursive)?;
    }
    // The site also has a page for each Markdown file elsewhere that Logseq reads, so watch
    // the root and the folders that hold one, without their subfolders.
    watcher.watch(root, RecursiveMode::NonRecursive)?;
    let outside =
        logseq_gardener_sdk::garden::outside_note_files(root, &folders).unwrap_or_default();
    let parents: std::collections::BTreeSet<&Path> =
        outside.iter().filter_map(|path| path.parent()).collect();
    for folder in parents {
        let covered = folders
            .iter()
            .chain([Path::new(ASSETS_DIRECTORY)])
            .any(|name| folder.starts_with(name));
        let path = root.join(folder);
        if !covered && !folder.as_os_str().is_empty() && path.is_dir() {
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
    let route = path.trim_start_matches('/');
    let revision = shared.revision.load(Ordering::SeqCst);
    if route == "_lsg/revision" {
        return send(
            &mut stream,
            "200 OK",
            "text/plain",
            revision.to_string().as_bytes(),
            method,
        );
    }
    if route == "_lsg/open" {
        let file = query
            .split('&')
            .find_map(|pair| pair.strip_prefix("file="))
            .map(percent_decode)
            .unwrap_or_default();
        let file = PathBuf::from(file);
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
            Some(Err(notice)) => send(
                &mut stream,
                "404 Not Found",
                "text/html; charset=utf-8",
                notice_page(&notice).as_bytes(),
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
    let route = match route {
        "" => "index.html".to_owned(),
        // A folder's `index.html` is the folder's page; the one at the root is the home page.
        route => match route.strip_suffix("/index.html") {
            Some(folder) => format!("{folder}/"),
            None => route.to_owned(),
        },
    };
    let cached = shared
        .cache
        .lock()
        .expect("cache lock")
        .get(&route)
        .cloned();
    let bytes = match cached {
        Some(bytes) => Some(bytes),
        None => {
            let (reply, answer) = channel();
            let sent = shared
                .events
                .lock()
                .expect("events lock")
                .send(Event::Get(route.clone(), reply));
            match sent.ok().and_then(|()| answer.recv().ok()).flatten() {
                Some(Answer::Ready(bytes)) => Some(bytes),
                // Wait here, not on the main thread, so other pages answer meanwhile.
                Some(later @ Answer::Later(_)) => {
                    let bytes = later.wait();
                    // A newer preparation emptied the cache; leave it for the new files.
                    if let Some(bytes) = &bytes {
                        let mut cache = shared.cache.lock().expect("cache lock");
                        if shared.revision.load(Ordering::SeqCst) == revision {
                            cache.insert(route.clone(), bytes.clone());
                        }
                    }
                    bytes
                }
                None => None,
            }
        }
    };
    let Some(bytes) = bytes else {
        let notice = format!(
            "This garden has no page at /{route}. Open a page from your editor, or start from the home page at /."
        );
        return send(
            &mut stream,
            "404 Not Found",
            "text/html; charset=utf-8",
            notice_page(&notice).as_bytes(),
            method,
        );
    };
    let kind = content_type(&route);
    if kind.starts_with("text/html") {
        let html = String::from_utf8_lossy(&bytes).replacen(
            "</head>",
            &format!("{}</head>", reload_script(revision)),
            1,
        );
        return send(&mut stream, "200 OK", kind, html.as_bytes(), method);
    }
    send(&mut stream, "200 OK", kind, &bytes, method)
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

/// The script that reloads the page once the garden has been prepared again.
fn reload_script(revision: u64) -> String {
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
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>lsg preview</title>{}</head><body style=\"font:16px/1.5 system-ui,sans-serif;max-width:40rem;margin:3rem auto;padding:0 1rem\"><p>{text}</p></body></html>\n",
        reload_script(0)
    )
}

fn content_type(route: &str) -> &'static str {
    let extension = route
        .rsplit_once('.')
        .map_or("", |(_, extension)| extension);
    if route.ends_with('/') || route == "index.html" {
        return "text/html; charset=utf-8";
    }
    match extension.to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Decode `%XX` escapes and `+` in a query value.
fn percent_decode(text: &str) -> String {
    fn hex(byte: u8) -> Option<u8> {
        (byte as char)
            .to_digit(16)
            .and_then(|digit| u8::try_from(digit).ok())
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let escaped = (bytes[index] == b'%')
            .then(|| Some(hex(*bytes.get(index + 1)?)? * 16 + hex(*bytes.get(index + 2)?)?))
            .flatten();
        match (escaped, bytes[index]) {
            (Some(byte), _) => {
                out.push(byte);
                index += 3;
            }
            (None, b'+') => {
                out.push(b' ');
                index += 1;
            }
            (None, byte) => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_a_file_path() {
        assert_eq!(
            percent_decode("%2Fhome%2Fg%2Fpages%2FFruit___Apple.md"),
            "/home/g/pages/Fruit___Apple.md"
        );
        assert_eq!(percent_decode("a+b%"), "a b%");
        assert_eq!(percent_decode("caf%C3%A9"), "café");
    }

    #[test]
    fn names_the_content_type_of_a_route() {
        assert_eq!(content_type("Fruit/Apple/"), "text/html; charset=utf-8");
        assert_eq!(content_type("lsg-site.css"), "text/css; charset=utf-8");
        assert_eq!(content_type("assets/photo.PNG"), "image/png");
    }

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

    #[test]
    fn keeps_the_layout_in_the_user_cache_folder() {
        fn from(
            pairs: Vec<(&'static str, &'static str)>,
        ) -> impl Fn(&str) -> Option<std::ffi::OsString> {
            move |name| {
                pairs
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| std::ffi::OsString::from(value))
            }
        }
        let home = if cfg!(windows) {
            ("LOCALAPPDATA", "C:\\Users\\me\\AppData\\Local")
        } else {
            ("HOME", "/home/me")
        };
        let fallback = if cfg!(windows) {
            PathBuf::from("C:\\Users\\me\\AppData\\Local")
        } else {
            PathBuf::from("/home/me/.cache")
        };
        let xdg = if cfg!(windows) { "C:\\cache" } else { "/cache" };
        assert_eq!(
            layout_cache(from(vec![("XDG_CACHE_HOME", xdg), home])),
            Some(PathBuf::from(xdg).join("lsg").join("graph-layout"))
        );
        assert_eq!(
            layout_cache(from(vec![("XDG_CACHE_HOME", "relative"), home])),
            Some(fallback.join("lsg").join("graph-layout")),
            "a relative XDG_CACHE_HOME is ignored, as the XDG specification says"
        );
        assert_eq!(layout_cache(from(vec![])), None);
    }
}
