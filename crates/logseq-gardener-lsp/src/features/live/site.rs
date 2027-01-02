//! The live view's site thread: it prepares the garden as `lsg preview` does, answers the
//! connection threads' requests, renders each page a browser shows from its buffer's text,
//! and sends each browser what changed.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use logseq_gardener_sdk::garden_settings::{GardenSettings, read_live_plugins};
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::serving::{content_type, local_options};
use logseq_gardener_sdk::site::{Answer, PreviewSite, RoutePage, preview_site};
use logseq_gardener_sdk::transclusion::{id_blocks, uuids_in};
use serde_json::{Value, json};

use super::http::VisitPage;
use super::page::Main;

/// Why a new page the browser shows no longer follows the buffers: no open buffer names it.
const NEW_PAGE_GONE: &str =
    "No open page links to this page now, so it shows as it was until you save.";

/// How long the garden must be quiet after a change on disk before it is prepared again, as
/// `lsg preview` waits.
const QUIET: Duration = Duration::from_millis(150);

/// What the site thread hears.
pub(crate) enum ToSite {
    /// A route a browser asks for, answered with the bytes to send.
    Get(String, Sender<Option<Answer>>),
    /// The page at a route: its file or its title; `None` when the route is no page.
    Page(String, Sender<Option<VisitPage>>),
    /// The route of a source file, or why it has none.
    Open(PathBuf, Sender<Result<String, String>>),
    /// The text and version of an open buffer, by its path in the garden.
    Snapshot {
        path: PathBuf,
        text: String,
        version: i32,
    },
    /// The buffer of a file closed; its page shows the file again.
    Closed(PathBuf),
    /// A file of the garden changed on disk.
    Changed,
    /// Neovim entered the buffer of this file: each browser on another page opens its page.
    Follow(PathBuf),
    /// Neovim's cursor is in the block of this file that starts at this line, counted from 1.
    Cursor(PathBuf, u64),
    /// Neovim's current window zooms into the block of this file that starts at this line,
    /// counted from 1, or shows the whole page.
    Zoom(PathBuf, Option<u64>),
    /// Following was turned off, or another editor leads: forget every cursor line, and tell
    /// each browser to drop its mark.
    ForgetCursors,
    /// The route of the page at `path`, titled `title`, that a journal key or a plugin's
    /// `host.openPage` or `host.createPage` opens: its file's page, the page of that title
    /// with no file, or an empty page when no file or name gives `title` a page; `None` when
    /// another page holds the empty page's route.
    Address {
        path: PathBuf,
        title: String,
        reply: Sender<Option<String>>,
    },
    /// The route of the page a plugin's `host.createPage` made, at `path` and titled `title`,
    /// or `None` when it has none. When a file change waits to be prepared, such as the new
    /// page's own file, the answer waits for that preparation.
    Created {
        path: PathBuf,
        title: String,
        reply: Sender<Option<String>>,
    },
    /// A browser that shows the page at `route`, drawn as render `serial`, waits for updates.
    Subscribe {
        route: String,
        serial: u64,
        events: Sender<String>,
    },
}

/// What a browser was last sent for a page.
struct Shown {
    main: Main,
    /// Counts the renders of the page, so a browser can tell whether it missed one.
    serial: u64,
    /// The buffer's version the page was drawn from; `None` when it shows the file.
    version: Option<i32>,
    /// Why the newest text is not drawn, until a render succeeds.
    waiting: Option<String>,
    /// The page metadata its head gives plugins, as last sent to the browser.
    metadata: Option<String>,
    /// The address of the garden's `custom.css` its head links, as last sent to the browser.
    styles: Option<String>,
}

/// The address of the garden's `custom.css` that a page's head links, such as
/// `custom.css?v=…`, which changes when the file does.
fn custom_styles(html: &str) -> Option<String> {
    const OPEN: &str = "<link rel=\"stylesheet\" href=\"custom.css";
    let head = &html[..html.find("</head>")?];
    let start = head.find(OPEN)? + OPEN.len() - "custom.css".len();
    let end = start + head[start..].find('"')?;
    Some(head[start..end].to_owned())
}

/// The JSON of the page metadata a page's head gives plugins, when it has plugins.
fn page_metadata(html: &str) -> Option<String> {
    const OPEN: &str = " data-lsg-page>";
    let start = html.find(OPEN)? + OPEN.len();
    let end = start + html[start..].find("</script>")?;
    Some(html[start..end].to_owned())
}

/// What the thread keeps between preparations.
struct State {
    token: String,
    snapshots: HashMap<PathBuf, (String, i32)>,
    subscribers: Vec<(String, Sender<String>)>,
    shown: HashMap<String, Shown>,
    serial: u64,
    /// The line of the block under Neovim's cursor, by the source path of its page, until
    /// following is turned off or another editor leads.
    cursors: HashMap<PathBuf, u64>,
    /// The first line of the block Neovim's current window zooms into, or `None` for the whole
    /// page, by the source path of its page, until following is turned off or another editor
    /// leads.
    zooms: HashMap<PathBuf, Option<u64>>,
    /// Why the garden can't be prepared, until a preparation succeeds.
    failure: Option<String>,
    /// The routes the view served a new page at, a page with no file that a buffer's
    /// unsaved text names, until the garden is prepared again.
    new_pages: BTreeSet<String>,
    /// The title and the file of each empty page the view drew, by route, until a preparation
    /// gives the route a page, as the save of that file does.
    empty_pages: HashMap<String, (String, PathBuf)>,
    /// Whether the garden's journals are on, as `:feature/enable-journals?` says.
    journals: bool,
    /// The browsers that subscribed while the garden couldn't be prepared: the route, the
    /// serial and the updates of each. They join once the garden is prepared again.
    pending: Vec<(String, u64, Sender<String>)>,
    /// The `Created` questions that wait for the next preparation.
    created: Vec<(PathBuf, String, Sender<Option<String>>)>,
}

/// Prepare the garden at `root` and answer `events` until every sender is gone.
pub(crate) fn run(root: &Path, token: String, events: &Receiver<ToSite>) {
    let mut state = State {
        token,
        snapshots: HashMap::new(),
        subscribers: Vec::new(),
        shown: HashMap::new(),
        serial: 0,
        cursors: HashMap::new(),
        zooms: HashMap::new(),
        failure: None,
        pending: Vec::new(),
        created: Vec::new(),
        new_pages: BTreeSet::new(),
        empty_pages: HashMap::new(),
        journals: true,
    };
    let mut left_out: BTreeSet<String> = BTreeSet::new();
    loop {
        let started = Instant::now();
        let (settings, _) = GardenSettings::read(root);
        let excluded: Vec<&str> = left_out.iter().map(String::as_str).collect();
        let Ok(selection) = NamespaceSelection::new(&[], &excluded) else {
            return;
        };
        let selection = selection.including_all();
        let plugins = match garden_plugins(root) {
            Ok(plugins) => plugins,
            Err(reason) => {
                if state.wait_for_disk(&reason, events) {
                    continue;
                }
                return;
            }
        };
        let options = logseq_gardener_sdk::site::SiteOptions {
            source_anchors: true,
            live_host: Some(super::LIVE_HOST_ROUTE.to_owned()),
            plugins,
            // The view prepares the garden after each save, so it runs no plugin's command.
            refuse_build_commands: true,
            ..local_options()
        };
        let mut changed = false;
        let result = preview_site(
            root,
            settings.filename_format,
            &selection,
            &options,
            &mut |site| {
                eprintln!(
                    "lsg lsp: the live view prepared {} pages in {} ms",
                    site.report().pages,
                    started.elapsed().as_millis()
                );
                state.failure = None;
                state.new_pages.clear();
                // An empty page stays until its own file gives it a page; the page is drawn
                // again when a browser asks for it.
                // A saved file whose page lands at another address, such as a title the file
                // name can't hold, ends the empty page too.
                state.empty_pages.retain(|route, (_, file)| {
                    site.page(route).is_none() && site.route(file).is_none()
                });
                state.journals = settings.features.journals;
                // Each browser gets its page as the new preparation draws it. A page that no
                // browser subscribes to isn't drawn, so the view forgets what it showed: a
                // browser that subscribes to it later gets the page whole.
                let routes: BTreeSet<String> = state
                    .subscribers
                    .iter()
                    .map(|(route, _)| route.clone())
                    .collect();
                state.shown.retain(|route, _| routes.contains(route));
                for route in routes {
                    state.redraw(site, &route);
                }
                for (route, serial, events) in std::mem::take(&mut state.pending) {
                    state.subscribe(Some(site), route, serial, events);
                }
                for (path, title, reply) in std::mem::take(&mut state.created) {
                    let _ = reply.send(state.page_route(site, &path, &title));
                }
                changed = state.answer(site, events);
            },
        );
        match result {
            Ok(_) if changed => {}
            Ok(_) => return,
            Err(error) => match clashing_title(&error) {
                Some(title) if left_out.insert(title.clone()) => {
                    eprintln!("lsg lsp: the live view left out {title}: {error}");
                }
                _ => {
                    if !state.wait_for_disk(&error.to_string(), events) {
                        return;
                    }
                }
            },
        }
    }
}

/// The manifests `:lsg/live-plugins` lists, or why the live view can't load them.
fn garden_plugins(root: &Path) -> Result<Vec<PathBuf>, String> {
    read_live_plugins(root).map_err(|error| error.to_string())
}

/// The route of a page a plugin made: its file's, or the route a name gives a page with no
/// file.
fn clashing_title(error: &logseq_gardener_sdk::site::SiteError) -> Option<String> {
    use logseq_gardener_sdk::page_urls::PageUrlError;
    use logseq_gardener_sdk::site::SiteError;
    match error {
        SiteError::Collision { title, .. } => Some(title.clone()),
        SiteError::PageUrl(PageUrlError::Collision { second, .. }) => Some(second.clone()),
        SiteError::PageUrl(PageUrlError::Reserved { title, .. }) => Some(title.clone()),
        _ => None,
    }
}

impl State {
    /// Keep what an event says while no preparation can answer it.
    fn keep(&mut self, event: ToSite) {
        match event {
            ToSite::Snapshot {
                path,
                text,
                version,
            } => {
                self.snapshots.insert(path, (text, version));
            }
            ToSite::Closed(path) => {
                self.snapshots.remove(&path);
            }
            ToSite::Subscribe {
                route,
                serial,
                events,
            } => self.subscribe(None, route, serial, events),
            ToSite::Cursor(path, line) => {
                self.cursors.insert(path, line);
            }
            ToSite::Zoom(path, line) => {
                self.zooms.insert(path, line);
            }
            ToSite::ForgetCursors => {
                self.cursors.clear();
                self.zooms.clear();
                self.broadcast(&json!({ "cursor": null }));
            }
            ToSite::Get(_, reply) => {
                let _ = reply.send(None);
            }
            ToSite::Page(_, reply) => {
                let _ = reply.send(None);
            }
            ToSite::Address { reply, .. } => {
                let _ = reply.send(None);
            }
            ToSite::Created { path, title, reply } => self.created.push((path, title, reply)),
            ToSite::Open(_, reply) => {
                let _ = reply.send(Err("the live view cannot prepare the garden".to_owned()));
            }
            // A browser can't follow before the garden is prepared.
            ToSite::Changed | ToSite::Follow(_) => {}
        }
    }

    /// Tell every browser why the garden cannot be prepared, then keep what events say until a
    /// file changes on disk. Returns `false` when every sender is gone.
    fn wait_for_disk(&mut self, reason: &str, events: &Receiver<ToSite>) -> bool {
        eprintln!("lsg lsp: the live view cannot prepare the garden: {reason}");
        self.fail(&format!("cannot prepare the garden: {reason}"));
        loop {
            match events.recv() {
                Ok(ToSite::Changed) => return true,
                Ok(other) => self.keep(other),
                Err(_) => return false,
            }
        }
    }

    /// Tell every browser that the garden cannot be prepared, and remember why for the
    /// browsers that subscribe before it can.
    fn fail(&mut self, reason: &str) {
        self.failure = Some(reason.to_owned());
        // Each page now shows this reason, so the next redraw tells the browser the page's own.
        for shown in self.shown.values_mut() {
            shown.waiting = Some(reason.to_owned());
        }
        let message = json!({ "wait": reason }).to_string();
        self.subscribers
            .retain(|(_, events)| events.send(message.clone()).is_ok());
        self.pending
            .retain(|(_, _, events)| events.send(message.clone()).is_ok());
    }

    /// Answer events until a file changes on disk and the garden has been quiet for
    /// [`QUIET`]. Returns `false` when every sender is gone.
    fn answer(&mut self, site: &mut PreviewSite<'_>, events: &Receiver<ToSite>) -> bool {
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
            // Take every event already waiting, so a burst of changes renders each page once.
            let mut batch = vec![event];
            batch.extend(events.try_iter());
            let mut redraw: BTreeSet<PathBuf> = BTreeSet::new();
            // The ids of the blocks each change wrote, gave or took away: a page that refers to
            // one shows the block, so it redraws too.
            let mut changed_ids: BTreeSet<String> = BTreeSet::new();
            let mut subscriptions = Vec::new();
            let mut cursors = BTreeSet::new();
            let mut zooms = BTreeSet::new();
            let mut forget = false;
            let mut follow = None;
            for event in batch {
                match event {
                    ToSite::Changed => changed_at = Some(Instant::now()),
                    ToSite::Snapshot {
                        path,
                        text,
                        version,
                    } => {
                        let old = self.snapshots.get(&path).map(|(old, _)| old.as_str());
                        changed_ids.extend(changed_blocks(old, Some(&text)));
                        self.snapshots.insert(path.clone(), (text, version));
                        redraw.insert(path);
                    }
                    ToSite::Closed(path) => {
                        if let Some((old, _)) = self.snapshots.remove(&path) {
                            changed_ids.extend(changed_blocks(Some(&old), None));
                        }
                        redraw.insert(path);
                    }
                    ToSite::Get(route, reply) => {
                        let _ = reply.send(self.get(site, &route));
                    }
                    ToSite::Page(route, reply) => {
                        let page = match site.page(&route) {
                            Some(RoutePage::File(path)) => Some(VisitPage::File(path.to_owned())),
                            Some(RoutePage::Title(title)) => {
                                Some(VisitPage::Title(title.to_owned()))
                            }
                            None => match self.empty_pages.get(&route) {
                                Some((title, _)) => Some(VisitPage::Title(title.clone())),
                                None => self
                                    .new_page(site, &route)
                                    .map(|(title, _)| VisitPage::Title(title)),
                            },
                        };
                        let _ = reply.send(page);
                    }
                    ToSite::Address { path, title, reply } => {
                        let _ = reply.send(self.page_route(site, &path, &title));
                    }
                    ToSite::Created { path, title, reply } => {
                        if changed_at.is_some() {
                            self.created.push((path, title, reply));
                        } else {
                            let _ = reply.send(self.page_route(site, &path, &title));
                        }
                    }
                    // Only the page Neovim entered last matters: a browser sent to one page
                    // leaves before it could hear of the next. The follow remembers how many
                    // of the batch's subscriptions came before it.
                    ToSite::Follow(path) => {
                        if let Some(route) = self.route_of(site, &path) {
                            follow = Some((route, subscriptions.len()));
                        }
                    }
                    ToSite::Cursor(path, line) => {
                        self.cursors.insert(path.clone(), line);
                        cursors.insert(path);
                    }
                    ToSite::Zoom(path, line) => {
                        self.zooms.insert(path.clone(), line);
                        zooms.insert(path);
                    }
                    ToSite::ForgetCursors => {
                        self.cursors.clear();
                        cursors.clear();
                        self.zooms.clear();
                        zooms.clear();
                        forget = true;
                    }
                    ToSite::Open(source, reply) => {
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
                    // A browser joins after this batch's changes are drawn, so its serial
                    // says whether it missed one.
                    ToSite::Subscribe {
                        route,
                        serial,
                        events,
                    } => subscriptions.push((route, serial, events)),
                }
            }
            // Redraw each page a browser was given, even before the browser subscribes, so
            // a browser that subscribes after a change learns of it from the serial.
            let mut routes: BTreeSet<String> = redraw
                .iter()
                .filter_map(|path| self.route_of(site, path))
                .collect();
            // A page that embeds may show a whole page of a changed buffer.
            if !redraw.is_empty() {
                for (path, (text, _)) in &self.snapshots {
                    let shows = text.contains("{{embed")
                        || !changed_ids.is_empty()
                            && uuids_in(text).any(|id| changed_ids.contains(&id));
                    if shows && let Some(route) = site.route(path) {
                        routes.insert(route.to_owned());
                    }
                }
            }
            // A new page's references follow the buffers' text.
            if !redraw.is_empty() {
                routes.extend(self.new_pages.iter().cloned());
            }
            for route in routes {
                if self.shown.contains_key(&route) {
                    self.redraw(site, &route);
                }
            }
            // Each browser drops its mark when Neovim stops following, before a line the new
            // leader sent in the same batch marks a block again.
            if forget {
                self.broadcast(&json!({ "cursor": null }));
            }
            // A cursor line goes out after the redraw, so a new block is there to mark.
            for path in cursors {
                if let Some(route) = self.route_of(site, &path) {
                    let line = self.cursors[&path];
                    self.send(&route, json!({ "cursor": line }));
                }
            }
            // A zoom goes out after the redraw too, so the block it names is drawn.
            for path in zooms {
                if let Some(route) = self.route_of(site, &path) {
                    let line = self.zooms[&path];
                    self.send(&route, json!({ "zoom": line }));
                }
            }
            // A follow goes out after the subscriptions that came before it in the batch, so
            // those browsers hear of it, and before the ones that came after it, which
            // already show a page Neovim entered later.
            let before = follow.as_ref().map_or(subscriptions.len(), |(_, at)| *at);
            let after = subscriptions.split_off(before);
            for (route, serial, events) in subscriptions {
                self.subscribe(Some(site), route, serial, events);
            }
            if let Some((route, _)) = follow {
                self.follow(&route);
            }
            for (route, serial, events) in after {
                self.subscribe(Some(site), route, serial, events);
            }
        }
    }

    /// Add a browser that shows the page at `route`, drawn as render `serial`, and tell it what
    /// the view holds now that its page may not show: the page, why the garden or the newest
    /// text waits, the stylesheet and the cursor line.
    ///
    /// - When `site` is `None`, the garden can't be prepared. The browser hears why, and
    ///   subscribes again here once the garden is prepared.
    /// - A browser that missed a render gets its page whole, with its stylesheet.
    /// - One that missed none hears why the newest text waits, when it does, and the
    ///   stylesheet: while the text waits the page keeps its serial, even when the buffer or
    ///   `custom.css` changes after the page was served.
    /// - Each browser hears the line of the block under Neovim's cursor on the page, and the
    ///   zoom of Neovim's window, when Neovim sent them, after its page is drawn.
    fn subscribe(
        &mut self,
        site: Option<&mut PreviewSite<'_>>,
        route: String,
        serial: u64,
        events: Sender<String>,
    ) {
        let Some(site) = site else {
            if let Some(reason) = &self.failure {
                let _ = events.send(json!({ "wait": reason }).to_string());
            }
            self.pending.push((route, serial, events));
            return;
        };
        match self.shown.get(&route) {
            Some(shown) if shown.serial == serial => {
                if let Some(waiting) = &shown.waiting {
                    let caught_up = json!({ "wait": waiting, "styles": shown.styles });
                    let _ = events.send(caught_up.to_string());
                }
                self.subscribers.push((route.clone(), events.clone()));
            }
            _ => {
                self.shown.remove(&route);
                self.subscribers.push((route.clone(), events.clone()));
                self.redraw(site, &route);
            }
        }
        if let Some((_, line)) = self
            .cursors
            .iter()
            .find(|(path, _)| self.route_of(site, path).as_ref() == Some(&route))
        {
            let _ = events.send(json!({ "cursor": line }).to_string());
        }
        if let Some((_, line)) = self
            .zooms
            .iter()
            .find(|(path, _)| self.route_of(site, path).as_ref() == Some(&route))
        {
            // A page that opened at a zoom's address keeps it: the browser reads `remembered`.
            let _ = events.send(json!({ "zoom": line, "remembered": true }).to_string());
        }
    }

    /// The source path of the open buffer whose page is at `route`.
    fn source_of(&self, site: &PreviewSite<'_>, route: &str) -> Option<PathBuf> {
        self.snapshots
            .keys()
            .find(|path| self.route_of(site, path).as_deref() == Some(route))
            .cloned()
    }

    /// The route of the page of the file at `path`: the prepared site's, or the empty page's
    /// the view drew for the file before it was saved.
    fn route_of(&self, site: &PreviewSite<'_>, path: &Path) -> Option<String> {
        site.route(path).map(str::to_owned).or_else(|| {
            self.empty_pages
                .iter()
                .find(|(_, (_, file))| file == path)
                .map(|(route, _)| route.clone())
        })
    }

    /// Render the page at `route`: from its buffer when one is open, else from the prepared
    /// site. Returns the whole page, the cut `<main>`, the version and why the buffer's text
    /// is not drawn.
    fn render(
        &mut self,
        site: &mut PreviewSite<'_>,
        route: &str,
    ) -> Option<(String, Main, Option<i32>, Option<String>)> {
        let empty_page = self.empty_pages.get(route).map(|(title, _)| title.clone());
        if let Some(path) = self.source_of(site, route) {
            let (text, version) = self.snapshots[&path].clone();
            // A buffer for an empty page's file, which isn't saved yet: its one empty block
            // takes edits, and once the buffer holds text, the page draws the text as a page
            // of that file, so each later edit lands as on any page (issue #2593).
            if let Some(title) = &empty_page
                && site.route(&path).is_none()
            {
                let html = self.empty_page(site, route, title)?;
                if text.trim().is_empty() {
                    let html = with_empty_page_hint(&html);
                    let text = super::blocks::shown_text(&text).into_owned();
                    let main = Main::of_page(&html, Some(&text))?;
                    return Some((html, main, Some(version), None));
                }
                let shown = super::blocks::shown_text(&text).into_owned();
                let unsaved: Vec<(&Path, &str)> = self
                    .snapshots
                    .iter()
                    .filter(|(other, _)| **other != path)
                    .map(|(other, (text, _))| (other.as_path(), text.as_str()))
                    .collect();
                match site.render_unsaved_page(&path, title, route, &shown, &unsaved) {
                    Ok(bytes) => {
                        let html = String::from_utf8_lossy(&bytes).into_owned();
                        let main = Main::of_page(&html, Some(&shown))?;
                        return Some((html, main, Some(version), None));
                    }
                    Err(reason) => {
                        // The block takes no edit now, so it shows no hint to click.
                        let main = Main::of_page(&html, None)?;
                        let waiting =
                            format!("This change shows after you save the page: {reason}.");
                        return Some((html, main, None, Some(waiting)));
                    }
                }
            }
            // A page with no blocks draws as one empty block to click into, as in Logseq.
            let empty = text.trim().is_empty();
            let text = super::blocks::shown_text(&text).into_owned();
            // References and embeds show other buffers' blocks as they stand unsaved.
            let unsaved: Vec<(&Path, &str)> = self
                .snapshots
                .iter()
                .filter(|(other, _)| **other != path)
                .map(|(other, (text, _))| (other.as_path(), text.as_str()))
                .collect();
            match site.render_text_with(&path, &text, &unsaved) {
                Ok(bytes) => {
                    let mut html = String::from_utf8_lossy(&bytes).into_owned();
                    if empty {
                        html = with_empty_page_hint(&html);
                    }
                    let main = Main::of_page(&html, Some(&text))?;
                    return Some((html, main, Some(version), None));
                }
                Err(reason) => {
                    let html = String::from_utf8_lossy(&site.get(route)?).into_owned();
                    let main = Main::of_page(&html, None)?;
                    let waiting = format!("This change shows after you save the page: {reason}.");
                    return Some((html, main, None, Some(waiting)));
                }
            }
        }
        if let Some(title) = &empty_page {
            let html = with_empty_page_hint(&self.empty_page(site, route, title)?);
            let main = Main::of_page(&html, None)?;
            return Some((html, main, None, None));
        }
        let html = match site.get(route) {
            Some(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            None => {
                let (_, html) = self.new_page(site, route)?;
                self.new_pages.insert(route.to_owned());
                html
            }
        };
        let main = Main::of_page(&html, None)?;
        Some((html, main, None, None))
    }

    /// The route of the page at `path`, titled `title`, that a journal key or a plugin's
    /// `host.openPage` or `host.createPage` goes to: the page of its file, the page a name
    /// gives it, or an empty page, drawn once until the garden is prepared again.
    fn page_route(
        &mut self,
        site: &mut PreviewSite<'_>,
        path: &Path,
        title: &str,
    ) -> Option<String> {
        if let Some(route) = site.route(path).or_else(|| site.fileless_route(title)) {
            return Some(route.to_owned());
        }
        let key = logseq_gardener_sdk::page_names::lookup_key(title);
        // The same name in another letter case goes to the same page, whose file becomes the
        // one this call opens in Neovim.
        if let Some((route, (_, file))) = self
            .empty_pages
            .iter_mut()
            .find(|(_, (other, _))| logseq_gardener_sdk::page_names::lookup_key(other) == key)
        {
            path.clone_into(file);
            return Some(route.clone());
        }
        let route = site.render_empty_page(title)?;
        self.empty_pages
            .insert(route.clone(), (title.to_owned(), path.to_owned()));
        Some(route)
    }

    /// The HTML of the empty page at `route`, titled `title`, drawn again when a preparation
    /// for another file's save forgot it.
    fn empty_page(&self, site: &mut PreviewSite<'_>, route: &str, title: &str) -> Option<String> {
        let bytes = match site.get(route) {
            Some(bytes) => bytes,
            None => {
                site.render_empty_page(title)?;
                site.get(route)?
            }
        };
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// The title and HTML of the page with no file that an open buffer's newest text gives
    /// `route`, a route the prepared site lacks, as Logseq opens a page as soon as a block
    /// names it (issue #2452).
    fn new_page(&self, site: &mut PreviewSite<'_>, route: &str) -> Option<(String, String)> {
        // A missing reference fragment is no page.
        if route.contains("_refs/") {
            return None;
        }
        // Buffers in path order, so the same buffer answers each time when two name the page.
        let mut paths: Vec<&PathBuf> = self.snapshots.keys().collect();
        paths.sort();
        for path in paths {
            let text = &self.snapshots[path].0;
            let text = super::blocks::shown_text(text);
            let unsaved: Vec<(&Path, &str)> = self
                .snapshots
                .iter()
                .filter(|(other, _)| *other != path)
                .map(|(other, (text, _))| (other.as_path(), text.as_str()))
                .collect();
            if let Some((title, bytes)) = site.render_new_page(path, &text, &unsaved, route) {
                return Some((title, String::from_utf8_lossy(&bytes).into_owned()));
            }
        }
        None
    }

    /// The bytes of the file at `route`; a page carries the live view's script.
    fn get(&mut self, site: &mut PreviewSite<'_>, route: &str) -> Option<Answer> {
        if !content_type(route).starts_with("text/html") {
            return site.answer(route);
        }
        let Some((html, main, version, waiting)) = self.render(site, route) else {
            return site.answer(route);
        };
        self.serial += 1;
        let serial = self.serial;
        let source = self.source_of(site, route);
        let page = page_with_script(
            &html,
            &main,
            &self.token,
            route,
            serial,
            version,
            source.as_deref(),
            waiting.as_deref(),
            self.journals,
        );
        self.shown.insert(
            route.to_owned(),
            Shown {
                main,
                serial,
                version,
                waiting,
                metadata: page_metadata(&html),
                styles: custom_styles(&html),
            },
        );
        Some(Answer::Ready(page.into_bytes()))
    }

    /// Render the page at `route` again and send each browser that shows it what changed.
    fn redraw(&mut self, site: &mut PreviewSite<'_>, route: &str) {
        let Some((html, main, version, waiting)) = self.render(site, route) else {
            // A new page that no buffer names now keeps its last drawing until the save, and
            // stops costing a render on each change.
            if self.new_pages.remove(route) {
                if let Some(shown) = self.shown.get_mut(route) {
                    shown.waiting = Some(NEW_PAGE_GONE.to_owned());
                }
                self.send(route, json!({ "wait": NEW_PAGE_GONE }));
            }
            return;
        };
        let metadata = page_metadata(&html);
        let styles = custom_styles(&html);
        let source = self.source_of(site, route);
        let mut update = match self.shown.get(route) {
            // Keep the last drawing of the buffer for as long as the newest text waits for a
            // save, and tell the browser only when the reason or the stylesheet changes.
            Some(shown) if waiting.is_some() && shown.version.is_some() => {
                let mut update = serde_json::Map::new();
                if shown.waiting != waiting {
                    update.insert("wait".to_owned(), json!(waiting));
                }
                if shown.styles != styles {
                    update.insert("styles".to_owned(), json!(styles));
                }
                if !update.is_empty() {
                    self.send(route, Value::Object(update));
                }
                if let Some(shown) = self.shown.get_mut(route) {
                    shown.waiting = waiting;
                    shown.styles = styles;
                }
                return;
            }
            Some(shown) => {
                let mut update = shown.main.update(&main);
                // A page redrawn because another buffer changed may draw the same as before.
                if update.is_empty()
                    && styles == shown.styles
                    && metadata == shown.metadata
                    && version == shown.version
                    && waiting == shown.waiting
                {
                    return;
                }
                // A saved `custom.css` restyles the page in place.
                if styles != shown.styles {
                    update.insert("styles".to_owned(), json!(styles));
                }
                // A plugin reads the page metadata, so send it when the change altered it.
                if metadata != shown.metadata
                    && let Some(value) = metadata
                        .as_deref()
                        .and_then(|text| serde_json::from_str::<Value>(text).ok())
                {
                    update.insert("page".to_owned(), value);
                }
                update
            }
            None => {
                let mut whole = serde_json::Map::new();
                whole.insert("main".to_owned(), json!(main.html()));
                whole.insert("styles".to_owned(), json!(styles));
                if let Some(value) = metadata
                    .as_deref()
                    .and_then(|text| serde_json::from_str::<Value>(text).ok())
                {
                    whole.insert("page".to_owned(), value);
                }
                whole
            }
        };
        self.serial += 1;
        update.insert("serial".to_owned(), json!(self.serial));
        update.insert("version".to_owned(), json!(version));
        update.insert("wait".to_owned(), json!(waiting));
        update.insert(
            "source".to_owned(),
            json!(source.map(|path| path.to_string_lossy().into_owned())),
        );
        self.shown.insert(
            route.to_owned(),
            Shown {
                main,
                serial: self.serial,
                version,
                waiting,
                metadata,
                styles,
            },
        );
        self.send(route, Value::Object(update));
    }

    /// Send each browser that shows a page other than `route` to `route`.
    fn follow(&mut self, route: &str) {
        let message = json!({ "follow": format!("/{route}") }).to_string();
        self.subscribers
            .retain(|(shown, events)| shown == route || events.send(message.clone()).is_ok());
    }

    /// Send `update` to every browser, and forget browsers that left.
    fn broadcast(&mut self, update: &Value) {
        let message = update.to_string();
        self.subscribers
            .retain(|(_, events)| events.send(message.clone()).is_ok());
    }

    /// Send `update` to each browser that shows `route`, and forget browsers that left.
    fn send(&mut self, route: &str, update: Value) {
        let message = update.to_string();
        self.subscribers
            .retain(|(shown, events)| shown != route || events.send(message.clone()).is_ok());
    }
}

/// `html`, a page drawn from the one empty block of [`super::blocks::shown_text`], with that
/// block marked `lsg-empty-page`, which `live.css` draws with Logseq's "Click here to edit..."
/// hint, as Logseq 0.10.15's `dummy-block` shows it.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148
fn with_empty_page_hint(html: &str) -> String {
    const BLOCK: &str = "<li><span id=\"source-block-0\"></span>";
    html.replacen(
        BLOCK,
        "<li class=\"lsg-empty-page\"><span id=\"source-block-0\"></span>",
        1,
    )
}

/// The ids of the blocks whose lines, with their children, differ between `old` and `new`, a
/// buffer's text before and after a change: what a reference or an embed of them shows.
fn changed_blocks(old: Option<&str>, new: Option<&str>) -> Vec<String> {
    let old = old.map(id_blocks).unwrap_or_default();
    let new = new.map(id_blocks).unwrap_or_default();
    old.keys()
        .chain(new.keys())
        .filter(|id| old.get(*id) != new.get(*id))
        .cloned()
        .collect()
}

/// The page with its `<main>` as `main` draws it and the live view's script and settings in
/// its `<head>`, in place of `lsg preview`'s reload script.
#[allow(clippy::too_many_arguments)]
fn page_with_script(
    html: &str,
    main: &Main,
    token: &str,
    route: &str,
    serial: u64,
    version: Option<i32>,
    source: Option<&Path>,
    waiting: Option<&str>,
    journals: bool,
) -> String {
    let settings = json!({
        "journals": journals,
        "token": token,
        "route": route,
        "serial": serial,
        "version": version,
        "source": source.map(|path| path.to_string_lossy().into_owned()),
        "wait": waiting,
    });
    // `</` cannot end the script early inside the JSON.
    let settings = settings.to_string().replace("</", "<\\/");
    let head = format!(
        "<script data-lsg-live type=\"application/json\">{settings}</script><style>{}</style></head>",
        super::LIVE_CSS,
    );
    // The script runs right after `</main>`, so it can keep a copy of `<main>` as the server
    // drew it before any page script or plugin changes it.
    let script = format!("<script data-lsg-live-script>{}</script>", *super::LIVE_JS);
    let page = match (html.find("<main"), html.rfind("</main>")) {
        (Some(open), Some(end)) => match html[open..].find('>') {
            Some(close) => format!(
                "{}{}</main>{script}{}",
                &html[..open + close + 1],
                main.html(),
                &html[end + "</main>".len()..]
            ),
            None => html.replacen("</body>", &(script + "</body>"), 1),
        },
        _ => html.replacen("</body>", &(script + "</body>"), 1),
    };
    page.replacen("</head>", &head, 1)
}

#[cfg(test)]
mod tests {
    use super::custom_styles;

    #[test]
    fn marks_the_empty_block_of_an_empty_page() {
        let page = "<main><ul class=\"outline\"><li><span id=\"source-block-0\"></span><a class=\"bullet\" href=\"#\"></a></li></ul></main>";
        assert_eq!(
            super::with_empty_page_hint(page),
            "<main><ul class=\"outline\"><li class=\"lsg-empty-page\"><span id=\"source-block-0\"></span><a class=\"bullet\" href=\"#\"></a></li></ul></main>"
        );
    }

    #[test]
    fn finds_the_gardens_stylesheet_in_the_head() {
        let page = "<head><link rel=\"stylesheet\" href=\"lsg-site.css\"><link rel=\"stylesheet\" href=\"custom.css?v=ab12\"></head><body><link rel=\"stylesheet\" href=\"custom.css?v=no\"></body>";
        assert_eq!(custom_styles(page).as_deref(), Some("custom.css?v=ab12"));
        assert_eq!(custom_styles("<head></head><body></body>"), None);
    }
}
