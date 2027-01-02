//! Changes made outside the editor, by the Logseq app, git or another program.
//!
//! A client that supports dynamic registration watches the files and sends
//! `workspace/didChangeWatchedFiles`. For any other client the server watches the garden's
//! folders itself and handles the events in the main loop. Both end in [`changed`].
//!
//! The server's watcher uses the operating system's file events on Linux and Windows. On
//! macOS it compares the files' modification times, sizes and inodes every
//! [`POLL_INTERVAL`], with [`crate::poll::PollWatcher`].

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crossbeam_channel::{Receiver, unbounded};
use logseq_gardener_sdk::index::{ASSETS_DIRECTORY, CONFIG_PATH, IndexedDocument};
use logseq_gardener_sdk::note_folders::NoteFolders;
use lsp_server::{Request, RequestId};
use lsp_types::request::{RegisterCapability, Request as _, UnregisterCapability};
use lsp_types::{
    ClientCapabilities, DidChangeWatchedFilesParams, DidChangeWatchedFilesRegistrationOptions,
    FileSystemWatcher, GlobPattern, OneOf, Registration, RegistrationParams, RelativePattern,
    Unregistration, UnregistrationParams, Uri,
};
use notify::{RecursiveMode, Watcher};

/// How often the server looks for changed files where it has no file events.
const POLL_INTERVAL: Duration = Duration::from_secs(2);

#[cfg(target_os = "macos")]
type GardenWatcher = crate::poll::PollWatcher;
#[cfg(not(target_os = "macos"))]
type GardenWatcher = notify::RecommendedWatcher;

use crate::features::{code_lens, diagnostics, inlay_hints, plugins, rename, tokens};
use crate::positions::{Paths, path_to_uri, uri_to_path};
use crate::server::{Hub, Server};

/// Who watches the garden's files.
pub(crate) enum Watching {
    /// The client, which sends `workspace/didChangeWatchedFiles`.
    Client,
    /// The server. The watcher stops when this value drops.
    Server {
        _watcher: GardenWatcher,
        events: Receiver<notify::Result<notify::Event>>,
    },
    /// Nobody: the client cannot, and the server's watcher failed to start.
    Nobody,
}

impl Watching {
    /// The word `lsg/status` reports.
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Client => "client",
            Self::Server { .. } => "server",
            Self::Nobody => "none",
        }
    }
}

/// The id of the server's registration of `workspace/didChangeWatchedFiles`.
/// The garden's stylesheet, which the live view loads after `lsg`'s own styles.
const CUSTOM_CSS_PATH: &str = "logseq/custom.css";

const REGISTRATION: &str = "lsg-watch-garden";

/// Ask the client to watch the garden's Markdown files when it can register that; otherwise
/// start a watcher in the server, which also watches `outside`, the folders relative to the
/// root that hold a Markdown file outside the note folders. Returns a message for the log
/// when neither works.
pub(crate) fn start(
    capabilities: &ClientCapabilities,
    paths: &Paths,
    folders: &NoteFolders,
    outside: &BTreeSet<PathBuf>,
    send: &mut dyn FnMut(Request),
    request: RequestId,
) -> (Watching, Option<String>) {
    let client = capabilities
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.did_change_watched_files.as_ref());
    if client.is_some_and(|files| files.dynamic_registration == Some(true)) {
        let relative = client.is_some_and(|files| files.relative_pattern_support == Some(true));
        let root_uri = path_to_uri(paths.root());
        // Logseq reads Markdown files from every folder, so `**/*.md` covers the note
        // folders too; [`changed`] passes over the files the index does not hold. The live
        // view restyles its pages when `logseq/custom.css` changes.
        let watchers = [
            "**/*.md".to_owned(),
            CONFIG_PATH.to_owned(),
            CUSTOM_CSS_PATH.to_owned(),
        ]
        .into_iter()
        .chain([format!("{ASSETS_DIRECTORY}/**")])
        .map(|pattern| FileSystemWatcher {
            glob_pattern: match root_uri.parse::<Uri>() {
                Ok(base) if relative => GlobPattern::Relative(RelativePattern {
                    base_uri: OneOf::Right(base),
                    pattern,
                }),
                _ => GlobPattern::String(format!(
                    "{}/{pattern}",
                    paths.root().to_string_lossy().replace('\\', "/")
                )),
            },
            // Create, change and delete.
            kind: None,
        })
        .collect();
        let options = DidChangeWatchedFilesRegistrationOptions { watchers };
        let params = RegistrationParams {
            registrations: vec![Registration {
                id: REGISTRATION.to_owned(),
                method: "workspace/didChangeWatchedFiles".to_owned(),
                register_options: serde_json::to_value(options).ok(),
            }],
        };
        send(Request::new(
            request,
            RegisterCapability::METHOD.to_owned(),
            params,
        ));
        return (Watching::Client, None);
    }
    match watch(paths.resolved_root(), folders, outside) {
        Ok(watching) => (watching, None),
        Err(error) => (
            Watching::Nobody,
            Some(format!(
                "cannot watch the garden for changes made outside the editor: {error}"
            )),
        ),
    }
}

/// Ask the client to stop the watchers [`start`] registered, before registering new ones.
pub(crate) fn stop(send: &mut dyn FnMut(Request), request: RequestId) {
    let params = UnregistrationParams {
        unregisterations: vec![Unregistration {
            id: REGISTRATION.to_owned(),
            method: "workspace/didChangeWatchedFiles".to_owned(),
        }],
    };
    send(Request::new(
        request,
        UnregisterCapability::METHOD.to_owned(),
        params,
    ));
}

/// Watch the pages folder, the journals folder and `assets/` and their subfolders,
/// `logseq/` for `config.edn`, and the root and each folder of `outside` without their
/// subfolders. A new folder elsewhere, beneath a folder that is not the root, is noticed when
/// the server starts again.
fn watch(
    root: &Path,
    folders: &NoteFolders,
    outside: &BTreeSet<PathBuf>,
) -> notify::Result<Watching> {
    let (sender, events) = unbounded();
    let mut watcher = GardenWatcher::new(
        move |event| {
            let _ = sender.send(event);
        },
        notify::Config::default().with_poll_interval(POLL_INTERVAL),
    )?;
    for folder in folders.iter().chain([Path::new(ASSETS_DIRECTORY)]) {
        let path = root.join(folder);
        if path.is_dir() {
            watcher.watch(&path, RecursiveMode::Recursive)?;
        }
    }
    if let Some(folder) = root.join(CONFIG_PATH).parent() {
        watcher.watch(folder, RecursiveMode::NonRecursive)?;
    }
    watcher.watch(root, RecursiveMode::NonRecursive)?;
    for folder in outside {
        let path = root.join(folder);
        let covered = folders
            .iter()
            .chain([Path::new(ASSETS_DIRECTORY)])
            .any(|name| folder.starts_with(name));
        if !covered && !folder.as_os_str().is_empty() && path.is_dir() {
            watcher.watch(&path, RecursiveMode::NonRecursive)?;
        }
    }
    Ok(Watching::Server {
        _watcher: watcher,
        events,
    })
}

pub(crate) fn did_change_watched_files(server: &mut Server, params: DidChangeWatchedFilesParams) {
    let paths = params
        .changes
        .iter()
        .filter_map(|change| uri_to_path(change.uri.as_str()))
        .collect();
    changed(server, paths);
}

/// Handle one event from the server's own watcher, together with every event already
/// waiting, so a burst of events reads each path once.
pub(crate) fn server_event(hub: &mut Hub, first: notify::Result<notify::Event>) {
    let mut paths = BTreeSet::new();
    let mut add = |event: notify::Result<notify::Event>| match event {
        // Reading a file is an event on some systems; it changes nothing.
        Ok(event) if !event.kind.is_access() => paths.extend(event.paths),
        _ => {}
    };
    add(first);
    if let Watching::Server { events, .. } = &hub.shared.watching {
        events.try_iter().for_each(add);
    }
    hub.view(hub.first(), |server| changed(server, paths));
}

/// Bring the index, the published diagnostics and the client's inlay hints up to date with
/// absolute paths that were created, changed or deleted. A path beneath `assets/` changes
/// only the diagnostics of the documents that link to it.
pub(crate) fn changed(server: &mut Server, paths: BTreeSet<PathBuf>) {
    // Logseq reads nothing beneath a folder or file whose name starts with a dot, such as
    // `.git`.
    let paths: BTreeSet<PathBuf> = paths
        .iter()
        .filter_map(|path| server.shared.paths.relative(path))
        .filter(|path| {
            !path
                .components()
                .any(|part| part.as_os_str().as_encoded_bytes().starts_with(b"."))
        })
        .collect();
    if !paths.is_empty() {
        crate::features::live::disk_changed(server);
    }
    if paths.contains(Path::new(CONFIG_PATH)) {
        // New settings can change every title, so everything is read again.
        let before = tokens::token_settings(server);
        let folders = server.shared.index.note_folders().clone();
        server.load("Reading the garden again");
        if *server.shared.index.note_folders() != folders {
            // The settings moved the note folders, so the watchers follow them.
            server.start_watching(true);
        }
        plugins::read(server, false);
        server.each(|server| {
            diagnostics::refresh(server, &[]);
            inlay_hints::refresh(server, None);
            code_lens::refresh(server, None);
            tokens::refresh(server, &before);
        });
        return;
    }
    // A Markdown file outside the note folders that the index does not hold yet may be new;
    // listing them again tells whether git ignores it.
    let folders = server.shared.index.note_folders().clone();
    let markdown = |path: &Path| path.extension().is_some_and(|extension| extension == "md");
    if paths
        .iter()
        .any(|path| markdown(path) && !folders.holds(path) && !server.shared.index.holds(path))
        && let Err(error) = server.shared.index.refresh_outside()
    {
        server.log(&format!("cannot read {error}"));
    }
    // The documents whose text may have changed.
    let mut documents = Vec::new();
    for path in &paths {
        if path.starts_with(ASSETS_DIRECTORY) && !markdown(path) {
            // The index reads no asset file but Markdown. The diagnostics below ask again
            // which linked files exist.
            continue;
        }
        let result = if server.shared.index.holds(path) {
            documents.push(path.clone());
            server.shared.index.refresh_file(path)
        } else if !markdown(path) && (path.components().count() > 1 || !folders.holds(path)) {
            // A folder that was created, renamed or deleted, or a file that is no page. An
            // event for a note folder itself says only that an entry was added or removed,
            // and that entry has its own event.
            let result = server.shared.index.refresh_folder(path);
            server.shared.queries.changed_all();
            let beneath = server.shared.index.documents().map(IndexedDocument::path);
            documents.extend(
                beneath
                    .filter(|document| document.starts_with(path))
                    .map(Path::to_path_buf),
            );
            result
        } else {
            Ok(())
        };
        if let Err(error) = result {
            server.log(&format!("cannot read {error}"));
        }
    }
    for path in &documents {
        server.shared.queries.changed(path);
    }
    server.each(|server| {
        diagnostics::refresh(server, &documents);
        inlay_hints::refresh(server, None);
        code_lens::refresh(server, None);
        for path in &paths {
            rename::show_merged(server, path);
        }
    });
}
