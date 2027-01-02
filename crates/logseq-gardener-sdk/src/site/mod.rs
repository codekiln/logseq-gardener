//! Generate a local HTML garden from explicitly selected Markdown pages.

mod all_pages;
mod assets;
mod code;
mod derived;
pub(crate) mod dialogue;
mod flashcards;
mod graph;
mod graph_layout;
mod hierarchy;
mod journals;
mod media;
mod old_urls;
mod outline;
mod page_diagnostics;
mod page_status;
mod plugins;
mod properties;
mod queries;
mod query_view;
mod readable;
mod references;
mod render;
mod search;
mod sequence;
pub mod serving;
pub use crate::page_urls::PageUrls;
pub use crate::search::SearchOptions;
mod shell;
mod url_safe_titles;

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::garden::{GardenLoadError, load_garden_timed};
use crate::garden_config as config;
use crate::garden_settings::{GardenSettings, SidebarCard, resolve_favorites, resolve_sidebar};
use crate::git_dates::GitDates;
use crate::journals::{JournalDate, parse_journal_reference};
use crate::page_list::{PageKind, PageSource, page_list};
use crate::page_names::lookup_key;
use crate::page_titles::{FilenameFormat, PageTitleError};
use crate::page_urls::{PageUrlError, check_reserved, is_readable, output_path, readable_title};
use crate::publication::{Publication, SelectError};
use crate::publishing::NamespaceSelection;
use crate::timing::{Stopwatch, Timings};

/// Logseq's page references, tags, outside links, emphasis, inline code, images and
/// macro warnings, added to every page.
const INLINE_STYLES: &str = include_str!("inline.css");
/// Block references, embed wells, page embed headers and nested shades.
const TRANSCLUSION_STYLES: &str = include_str!("transclusion.css");

/// Optional presentation settings for local publication.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteOptions {
    /// Local regular `.css` file copied to `custom.css` and loaded after built-in styles.
    /// Paths must have no symlink components. CSS resources resolve from the output root;
    /// only this file is copied. Choose CSS whose browser resource requests you trust.
    pub stylesheet: Option<PathBuf>,
    /// Unique selected page title or alias shown at index.html; page list moves to pages.html.
    pub homepage: Option<String>,
    /// Generate external search artifacts without loading a browser UI.
    pub search: Option<SearchOptions>,
    /// Publish journals as pages and, unless the garden disables journals, a journals feed.
    pub journals: bool,
    /// Date that decides which journals the feed lists; defaults to the UTC date of
    /// `SOURCE_DATE_EPOCH`, or of the system clock when that is unset.
    pub build_date: Option<JournalDate>,
    /// Directory that keeps the graph view's layout between builds, keyed by the graph's
    /// content; `None` lays the graph out on every build. Created when missing. It keeps a
    /// fixed number of the most recently used `graph-layout-*.bin` files and removes older
    /// ones, so one folder can serve several gardens.
    pub layout_cache: Option<PathBuf>,
    /// Plugin manifest files, checked by [`crate::plugins::read_plugins`] before output is
    /// created, together with the first-party plugins that the garden's `:lsg/plugins` key in
    /// `logseq/config.edn` turns on. With at least one plugin that has a browser module, every
    /// page carries plugin metadata and loads the browser host after first paint; with none,
    /// pages are unchanged. A manifest with a `build` section also runs its command once per
    /// build as a build plugin.
    pub plugins: Vec<PathBuf>,
    /// In-process build plugins. Their ids share one namespace with the manifests' ids. With
    /// none here and no manifest `build` section, the build does no plugin work.
    pub build_plugins: crate::contributions::BuildPlugins,
    /// Refuse a manifest in [`Self::plugins`] with a `build` section instead of running its
    /// command, as the live web view does. The check runs on the manifests the build reads, so
    /// a manifest changed after an earlier check can't run a command.
    pub refuse_build_commands: bool,
    /// How page files and links are named. [`PageUrls::Readable`] writes each page, journal and
    /// namespace page to `<title path>/index.html` and links to it as its
    /// [`readable_url`](crate::page_urls::readable_url); home, All pages, the journals feed and
    /// the graph view stay at the output root. A page whose title cannot form a safe path keeps
    /// its `p-<digest>.html` file and gets a diagnostic; colliding paths fail before output is
    /// created.
    pub page_urls: PageUrls,
    /// Redirect old page addresses to the pages this build publishes: `index.html` opens the
    /// page that a Logseq `#/page/<name>` link names, and with [`PageUrls::Readable`] each page
    /// gets a file at its old `p-<digest>.html` name that opens its readable URL. A redirect
    /// file whose name another generated file has fails before output is created.
    pub old_url_redirects: bool,
    /// Publish every selected page, as if each were marked `public:: true`: a page that
    /// `public:: false` or the garden's all-pages-public rule would withhold is published.
    pub every_page: bool,
    /// Mark every block of each page's own outline with `<span id="source-block-N">`, where
    /// `N` is the byte offset of the block's bullet in the text the page was rendered from.
    /// Without it, only the blocks that search or linked references open carry the anchor.
    /// The live web view turns it on to name each block by its line.
    pub source_anchors: bool,
    /// The URL of the live web view's part of the plugin host. When set, a preview loads the
    /// plugin host and the browser modules of the plugins the garden turns on, as a published
    /// site does, and each page's metadata names this URL, so the host imports it and leaves
    /// navigation to the browser. Publishing ignores it.
    pub live_host: Option<String>,
    /// Link the garden's `logseq/custom.css` after the built-in styles, as Logseq does, when
    /// [`Self::stylesheet`] is `None` and the file holds text. The link is
    /// `custom.css?v=<digest>`, so a changed file changes each page's head. Neither
    /// `logseq/` nor the file may be a symbolic link. The local views turn it on; publishing
    /// leaves it off.
    pub garden_stylesheet: bool,
}

/// A selected-source construct that could not be published faithfully.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteDiagnostic {
    /// Source file relative to the garden root.
    pub source: PathBuf,
    /// Explanation of the fallback rendered in the page.
    pub message: String,
}

/// Successful local publication, with diagnostics kept outside generated files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteReport {
    /// Selected page files, excluding journals, generated namespace pages and the index.
    pub pages: usize,
    /// Published journal files.
    pub journals: usize,
    /// Pages with no file that published blocks name, journals among them; not counted in
    /// `pages` or `journals`.
    pub reference_only_pages: usize,
    /// Number of distinct copied asset files.
    pub assets: usize,
    /// Journals skipped because journals were not requested or their names are not dates.
    pub skipped_journals: usize,
    /// Included pages withheld by the private-property or nesting visibility check, or
    /// because they are not marked `public:: true` in a garden that publishes only those.
    pub withheld_pages: usize,
    /// Unsupported or unresolved constructs in selected source.
    pub diagnostics: Vec<SiteDiagnostic>,
    /// Wall-clock time of each publication phase, in this order: `read` (finding and reading
    /// source files and checking options), `parse`, `index` (selection, names, references,
    /// queries and search records), `plugins` (waiting for build plugins), `render` (page and
    /// list documents), `history` (waiting for the git history read), `search` (search files),
    /// `graph` (waiting for graph layouts and neighbourhoods) and `write`. Waiting phases
    /// measure only the time the publisher waited for work that ran alongside other phases.
    /// Timings never affect the published files.
    pub timings: Timings,
}

/// A publication that could not complete.
#[derive(Debug)]
pub enum SiteError {
    /// Reading or parsing the garden failed.
    Garden(GardenLoadError),
    /// Deriving a page title failed.
    Title(PageTitleError),
    /// The output destination is existing or unsafe.
    InvalidOutput { path: PathBuf, reason: &'static str },
    /// A custom stylesheet has an invalid path or file type.
    InvalidStylesheet { path: PathBuf, reason: &'static str },
    /// The homepage does not resolve to one selected visible page.
    InvalidHomepage,
    /// Selected pages have ambiguous names or colliding output routes. `files` lists every
    /// file whose title collides, by path, when the collision comes from files.
    Collision { title: String, files: Vec<PathBuf> },
    /// A plugin manifest is invalid, names unusable files or repeats another plugin's id.
    InvalidPlugin(crate::plugins::PluginError),
    /// The garden's `:lsg/plugins` key is malformed or names a plugin this `lsg` does not ship.
    PluginKey(crate::garden_settings::PluginKeyError),
    /// The garden's `:lsg/install` key is malformed, or its icon failed a check.
    Install(crate::install::InstallError),
    /// The garden's `:lsg/favicon` key is malformed, or one of its files failed a check.
    Favicon(crate::favicon::FaviconError),
    /// The garden's `:lsg/offline` key is not `true` or `false`, or sits in the wrong place.
    Offline(crate::offline::OfflineError),
    /// The garden's `:lsg/redirects` key is malformed, or an entry names a page the build does
    /// not publish or an old name whose URL the build cannot redirect from.
    Redirects(crate::garden_settings::RedirectsError),
    /// A build plugin failed, repeated another plugin's id or returned a rejected contribution.
    BuildPlugin(crate::contributions::ContributionError),
    /// With readable URLs, a page's path collides with another page's or with a file the build
    /// writes at the output root.
    PageUrl(PageUrlError),
    /// A filesystem operation failed; a write failure can leave partial new output.
    Io { path: PathBuf, source: io::Error },
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Garden(error) => error.fmt(f),
            Self::Title(error) => error.fmt(f),
            Self::InvalidOutput { path, reason } | Self::InvalidStylesheet { path, reason } => {
                write!(f, "{}: {reason}", path.display())
            }
            Self::InvalidHomepage => write!(f, "homepage must identify one selected visible page"),
            Self::Collision { title, files } => crate::publication::collision(f, title, files),
            Self::InvalidPlugin(error) => error.fmt(f),
            Self::PluginKey(error) => error.fmt(f),
            Self::Install(error) => error.fmt(f),
            Self::Favicon(error) => error.fmt(f),
            Self::Offline(error) => error.fmt(f),
            Self::Redirects(error) => error.fmt(f),
            Self::BuildPlugin(error) => error.fmt(f),
            Self::PageUrl(error) => error.fmt(f),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl Error for SiteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Garden(error) => Some(error),
            Self::Title(error) => Some(error),
            Self::InvalidPlugin(error) => Some(error),
            Self::PluginKey(error) => Some(error),
            Self::Install(error) => Some(error),
            Self::Favicon(error) => Some(error),
            Self::Offline(error) => Some(error),
            Self::Redirects(error) => Some(error),
            Self::BuildPlugin(error) => Some(error),
            Self::PageUrl(error) => Some(error),
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

fn io_error(path: &Path, source: io::Error) -> SiteError {
    SiteError::Io {
        path: path.to_owned(),
        source,
    }
}

fn invalid_output(path: &Path, reason: &'static str) -> SiteError {
    SiteError::InvalidOutput {
        path: path.to_owned(),
        reason,
    }
}

fn fresh_destination(root: &Path, output: &Path) -> Result<PathBuf, SiteError> {
    match fs::symlink_metadata(output) {
        Ok(_) => {
            return Err(invalid_output(
                output,
                "output already exists; choose a fresh directory",
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(output, error)),
    }
    let name = output
        .file_name()
        .ok_or_else(|| invalid_output(output, "expected a new directory name"))?;
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = fs::canonicalize(parent).map_err(|error| io_error(parent, error))?;
    if parent.starts_with(root) {
        return Err(invalid_output(
            output,
            "output must be outside the source garden",
        ));
    }
    Ok(parent.join(name))
}

// Fixed routes avoid filename limits and title-derived path components. Check
// collisions separately; this digest is a deterministic identifier, not a secret.
// The same digest names search files.
use crate::search::digest;

fn stylesheet_contents(path: &Path) -> Result<Vec<u8>, SiteError> {
    let invalid = |reason| SiteError::InvalidStylesheet {
        path: path.to_owned(),
        reason,
    };
    if !path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("css"))
    {
        return Err(invalid("stylesheet must have a .css extension"));
    }
    let absolute = std::path::absolute(path).map_err(|error| io_error(path, error))?;
    let mut current = PathBuf::new();
    for component in absolute.components() {
        current.push(component);
        let metadata = fs::symlink_metadata(&current).map_err(|error| io_error(path, error))?;
        if metadata.file_type().is_symlink() {
            return Err(invalid("stylesheet path must have no symlink components"));
        }
    }
    if !fs::symlink_metadata(path)
        .map_err(|error| io_error(path, error))?
        .is_file()
    {
        return Err(invalid("stylesheet must be a regular file"));
    }
    fs::read(path).map_err(|error| io_error(path, error))
}

/// The garden's `logseq/custom.css`, or `None` when it is missing or empty. Logseq loads it
/// after its own styles:
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/ui.cljs#L110-L116
/// The symbolic link check covers the garden's `logseq/` folder and the file, not the folders
/// above the garden, which may be linked.
fn garden_stylesheet_contents(root: &Path) -> Result<Option<Vec<u8>>, SiteError> {
    let folder = root.join("logseq");
    let path = folder.join("custom.css");
    let invalid = |reason| SiteError::InvalidStylesheet {
        path: path.clone(),
        reason,
    };
    // A garden without the file loads as before, even when its `logseq/` folder is a link.
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error(&path, error)),
        Ok(_) => {}
    }
    for part in [&folder, &path] {
        let metadata = fs::symlink_metadata(part).map_err(|error| io_error(part, error))?;
        if metadata.file_type().is_symlink() {
            return Err(invalid("stylesheet path must have no symlink components"));
        }
    }
    if !fs::symlink_metadata(&path)
        .map_err(|error| io_error(&path, error))?
        .is_file()
    {
        return Err(invalid("stylesheet must be a regular file"));
    }
    let contents = fs::read(&path).map_err(|error| io_error(&path, error))?;
    Ok((!contents.is_empty()).then_some(contents))
}

fn html_document(
    title: &str,
    body: &str,
    stylesheet: Option<&str>,
    shell: &shell::Shell,
    route: &str,
    home: bool,
) -> String {
    let main = format!("<h1>{}</h1>{body}", render::escape(title));
    html_page(title, &main, stylesheet, shell, route, home, "")
}

/// A complete page whose `<main>` holds `main`; `head` is appended inside `<head>`.
fn html_page(
    title: &str,
    main: &str,
    stylesheet: Option<&str>,
    shell: &shell::Shell,
    route: &str,
    home: bool,
    head: &str,
) -> String {
    let dialogue_script = if main.contains(dialogue::CONTROL_ATTRIBUTE) {
        format!(
            "<link rel=\"lsg-dialogue\" href=\"{}\"><script data-lsg-dialogue-start>{}</script>",
            dialogue::SCRIPT_ROUTE,
            dialogue::STARTUP
        )
    } else {
        String::new()
    };
    let media_head = media::head(main);
    let properties_script = if shell.properties {
        let start = properties::STARTUP;
        let route = format!("lsg-properties-{}.mjs", digest(properties::SCRIPT));
        format!(
            "<link rel=\"lsg-properties\" href=\"{route}\"><script data-lsg-properties-start>{start}</script>"
        )
    } else {
        String::new()
    };
    let frame = shell.render(route, home);
    let shell_script = shell::SCRIPT_ROUTE;
    let title = render::escape(title);
    let stylesheet = stylesheet
        .map(|route| {
            format!(
                "<link rel=\"stylesheet\" href=\"{}\">",
                render::escape(route)
            )
        })
        .unwrap_or_default();
    let theme_start = theme_start();
    let fragments = fragments_script();
    let favicon_head = shell.favicon.as_deref().unwrap_or_default();
    let install_head = shell.install.as_deref().unwrap_or_default();
    let offline_head = if shell.offline {
        crate::offline::PAGE_HEAD
    } else {
        ""
    };
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{title}</title><script data-lsg-theme-script>{theme_start}</script><script defer src=\"{THEME_ROUTE}\"></script>{properties_script}<link rel=\"stylesheet\" href=\"{SITE_STYLES_ROUTE}\">{stylesheet}<script defer src=\"{shell_script}\"></script>{dialogue_script}{media_head}{head}{favicon_head}{install_head}{offline_head}</head><body>{frame}<main>{main}</main><script data-lsg-fragments>{fragments}</script></body></html>\n"
    )
}

/// Logseq's fuzzy score, `fuzzyScore`, as the site's search and All pages use it, for a
/// script that puts it in place of a `// __LSG_FUZZY__` line, such as the live view's.
pub fn with_fuzzy_score(script: &str) -> String {
    script.replacen(search::FUZZY_MARKER, include_str!("fuzzy.js"), 1)
}

/// The search styles, linked by every page when search is published.
pub(crate) const SEARCH_STYLES_ROUTE: &str = "lsg-search.css";
/// The search start-up, loaded with `defer` by every page when search is published.
pub(crate) const SEARCH_BOOT_ROUTE: &str = "lsg-search-boot.js";
/// The shared stylesheet every page links where its built-in styles were.
pub(crate) const SITE_STYLES_ROUTE: &str = "lsg-site.css";
/// The theme controller, loaded with `defer` after the inline part that runs before paint.
pub(crate) const THEME_ROUTE: &str = "lsg-theme.js";
/// Page layout rules that belong to no other stylesheet.
const BASE_STYLES: &str = "body{margin:0;font:16px/1.5 \"Source Sans 3\",\"Source Sans Pro\",system-ui,sans-serif;color:var(--lsg-text);background:var(--lsg-background)}main{max-width:810px;margin:0 auto;padding:8px 16px 48px}html[data-lsg-wide=true] main{max-width:1280px}@media(min-width:640px){main{padding-inline:32px}}a{color:var(--lsg-link)}a:focus-visible,summary:focus-visible{outline:2px solid var(--lsg-focus);outline-offset:3px}nav{margin-bottom:1.5rem}h1,h2,h3,h4,h5,h6{line-height:1.25;overflow-wrap:anywhere}li{margin:.25rem 0}pre{overflow:auto;background:var(--lsg-surface);padding:1rem}code{font-size:.9em}img,video{max-width:100%;height:auto}table{border-collapse:collapse}td,th{border:1px solid var(--lsg-border);padding:.4rem}.unsupported{color:var(--lsg-warning)}blockquote{border-left:3px solid var(--lsg-quote-border);margin-left:0;padding-left:1rem}.outline-collapsed{list-style:none}.outline-disclosure>summary{cursor:pointer;overflow-wrap:anywhere}.outline-disclosure>summary>:is(h1,h2,h3,h4,h5,h6){display:inline}.page-properties{margin-bottom:1.5rem}.page-properties summary{cursor:pointer}.page-properties dl{padding:.75rem;background:var(--lsg-surface)}.page-property{display:flex;flex-wrap:wrap;gap:.25rem .75rem;margin:.25rem 0;overflow-wrap:anywhere}.page-property dt{font-weight:600}.page-property dd{margin:0;min-width:0;overflow-wrap:anywhere}";

/// The built-in page styles, in the order pages carried them inline: theme, page layout,
/// navigation, outline, inline markup, code, transclusion, references and shell.
fn site_styles() -> String {
    [
        include_str!("theme.css"),
        BASE_STYLES,
        page_status::STYLES,
        outline::STYLES,
        INLINE_STYLES,
        code::STYLES,
        TRANSCLUSION_STYLES,
        references::STYLES,
        shell::STYLES,
    ]
    .concat()
}

/// The inline script that applies the saved layout and theme before the page paints.
fn theme_start() -> String {
    references::minify(include_str!("theme-start.js"))
        .trim_end()
        .to_owned()
}

/// The inline script at the end of the body that opens the block a link's fragment names.
fn fragments_script() -> String {
    references::minify(include_str!("fragments.js"))
        .trim_end()
        .to_owned()
}

/// The shared stylesheets and scripts every page names. Their names are fixed and their
/// contents depend only on the `lsg` version, so a garden edit never changes them.
fn shared_files() -> [(&'static str, String); 2] {
    [
        (SITE_STYLES_ROUTE, site_styles()),
        (THEME_ROUTE, references::minify(include_str!("theme.js"))),
    ]
}

/// Publish selected Markdown pages into an absent directory outside the garden.
///
/// Each selected title has a deterministic route. Unique selected titles and aliases
/// resolve to local page links.
/// Files containing parsed `public:: false` are withheld in full. Unless the garden sets
/// `:publishing/all-pages-public? true`, pages and journals that are not marked
/// `public:: true` are withheld too; see [`PublicPages`]. Journals are
/// counted and skipped unless [`SiteOptions::journals`] requests them. Unique explicit outline UUID references link to selected
/// targets. Selected page and block embeds expand within fixed limits. Ambiguous or unavailable references, embeds, and queries receive fallbacks
/// and diagnostics. Supported local assets are copied
/// only when requested by rendered content. Existing output is never replaced.
///
/// The caller chooses the graph's filename format and namespace policy. Input
/// planning precedes output creation; write failures can leave partial new output.
/// Source and destination parents must remain unchanged during generation.
pub fn publish_site(
    root: impl AsRef<Path>,
    output: impl AsRef<Path>,
    format: FilenameFormat,
    selection: &NamespaceSelection,
) -> Result<SiteReport, SiteError> {
    publish_site_with_options(root, output, format, selection, &SiteOptions::default())
}

/// Publish with optional custom CSS, preserving selection and destination protections.
///
/// Stylesheet validation and reading precede output creation. Existing callers may
/// continue using [`publish_site`] for built-in presentation. Filesystem paths must
/// remain stable during generation; write failures can leave partial new output.
pub fn publish_site_with_options(
    root: impl AsRef<Path>,
    output: impl AsRef<Path>,
    format: FilenameFormat,
    selection: &NamespaceSelection,
    options: &SiteOptions,
) -> Result<SiteReport, SiteError> {
    build_site(
        root.as_ref(),
        format,
        selection,
        options,
        Mode::Publish(output.as_ref()),
    )
}

/// Prepare the garden as [`publish_site_with_options`] does, then hand `serve` a
/// [`PreviewSite`] that renders each page when it is asked for, instead of writing the site.
///
/// The preview selects and renders pages exactly as publishing does with the same options, so
/// a page it returns is the page publishing writes, with these differences: it leaves out the
/// offline service worker, plugin modules, the flashcard widget and redirects from old
/// addresses. With [`SiteOptions::search`], the search files are built on their own thread the
/// first time a page asks for them, and the search finds every block it would find in the
/// published site. Nothing is written. When `serve` returns, so does this function, with the
/// report of the preparation.
pub fn preview_site(
    root: impl AsRef<Path>,
    format: FilenameFormat,
    selection: &NamespaceSelection,
    options: &SiteOptions,
    serve: &mut dyn FnMut(&mut PreviewSite<'_>),
) -> Result<SiteReport, SiteError> {
    build_site(
        root.as_ref(),
        format,
        selection,
        options,
        Mode::Preview(serve),
    )
}

/// Where a build's pages go.
enum Mode<'a> {
    /// Write every page into this new directory.
    Publish(&'a Path),
    /// Render a page when the caller asks for it.
    Preview(&'a mut dyn FnMut(&mut PreviewSite<'_>)),
}

/// A prepared garden that renders one page of its site at a time, from
/// [`preview_site`].
pub struct PreviewSite<'a> {
    sources: BTreeMap<PathBuf, String>,
    /// The title of each page with no file, such as a namespace parent, by route.
    fileless: BTreeMap<String, String>,
    /// The route of the page the home page shows, when the garden names one.
    home: Option<String>,
    notices: BTreeMap<PathBuf, String>,
    report: &'a SiteReport,
    render: &'a mut dyn FnMut(Ask<'_>) -> Reply,
}

/// What a [`PreviewSite`] is asked to render.
enum Ask<'r> {
    /// The file at a route.
    Route(&'r str),
    /// The page of a source file, from new text, with other pages' unsaved text.
    Text(&'r Path, &'r str, &'r [(&'r Path, &'r str)]),
    /// The page with no file that a source file's new text gives a route.
    NewPage(&'r Path, &'r str, &'r [(&'r Path, &'r str)], &'r str),
    /// The empty page with this title, which no file or name gives a page.
    EmptyPage(&'r str),
    /// The page a source file that isn't saved yet makes at a route, titled as given, from
    /// its text, with other pages' unsaved text.
    Unsaved(UnsavedPage<'r>),
}

/// What [`Ask::Unsaved`] renders: the source file, the title, the route, the text and other
/// pages' unsaved text.
struct UnsavedPage<'r> {
    source: &'r Path,
    title: &'r str,
    route: &'r str,
    text: &'r str,
    unsaved: &'r [(&'r Path, &'r str)],
}

/// The answer to an [`Ask`] of the same kind.
enum Reply {
    Route(Option<Answer>),
    Text(Result<Vec<u8>, PrepareAgain>),
    NewPage(Option<(String, Vec<u8>)>),
    EmptyPage(Option<String>),
}

/// Why [`PreviewSite::render_text`] cannot render a page from new text: the text changes
/// something the prepared site or other pages depend on, so the garden must be prepared again
/// with the text for the page to match what publishing writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrepareAgain {
    /// The file is not a page or journal of the prepared site, or the text makes no page.
    NotPrepared,
    /// The page's leading properties change, or whether it holds `public:: false`.
    PageProperties,
    /// The text removes a page name that is not another page with a file or a namespace page;
    /// adds a name whose page could change another page or take its title from another file,
    /// that sits under the page's own title or an alias, or that a query of the page listing
    /// pages could list; or changes how the page spells its own name. A name that makes a new
    /// page with no file otherwise renders.
    PageNames,
    /// The page's block ids change, or the prepared page lost an id an earlier file holds.
    BlockIds,
    /// Another page shows this page's blocks, through a block reference or an embed.
    Transcluded,
    /// The page shows a query, whose results the prepared site computed from the old text.
    Queries,
    /// Flashcards are on and the page holds cards, which the site counts.
    Flashcards,
    /// A build plugin's output for the page came from the old text.
    Plugins,
}

impl fmt::Display for PrepareAgain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotPrepared => "the file is not a page of the prepared site",
            Self::PageProperties => "the page's properties change",
            Self::PageNames => "the text adds or removes a page name the prepared site depends on",
            Self::BlockIds => "the page's block ids change",
            Self::Transcluded => "another page shows this page's blocks",
            Self::Queries => "the page shows a query",
            Self::Flashcards => "the page holds flashcards",
            Self::Plugins => "a build plugin changes the page",
        })
    }
}

impl Error for PrepareAgain {}

/// What the preview has at a route: the bytes, or a way to wait for bytes that another thread
/// is still computing, such as the graph's layout.
pub enum Answer {
    /// The file's bytes.
    Ready(Vec<u8>),
    /// Running the closure waits for the bytes. Any thread may run it, so the thread that
    /// renders pages need not wait.
    Later(Box<dyn FnOnce() -> Option<Vec<u8>> + Send>),
}

impl Answer {
    /// The bytes, waiting for them when they are still being computed.
    pub fn wait(self) -> Option<Vec<u8>> {
        match self {
            Self::Ready(bytes) => Some(bytes),
            Self::Later(wait) => wait(),
        }
    }
}

/// What a page of a [`PreviewSite`] is made from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutePage<'s> {
    /// The page's file, relative to the garden root.
    File(&'s Path),
    /// The title of a page with no file, such as a namespace parent or a page only
    /// references name.
    Title(&'s str),
}

impl PreviewSite<'_> {
    /// The page at `route`, a relative URL such as `Recipes/`: its file, or its title when it
    /// has none. `None` for a route that is no page, such as a list, the graph or an asset.
    pub fn page(&self, route: &str) -> Option<RoutePage<'_>> {
        // The home page shows the page `:default-home` names.
        let route = match (&self.home, route) {
            (Some(home), "index.html") => home.as_str(),
            _ => route,
        };
        if let Some((source, _)) = self.sources.iter().find(|(_, at)| at.as_str() == route) {
            return Some(RoutePage::File(source));
        }
        self.fileless
            .get(route)
            .map(|title| RoutePage::Title(title))
    }

    /// The route of the page published from `source`, a path relative to the garden root,
    /// such as `pages/Recipes.md`. The route is a relative URL, such as `Recipes/`.
    pub fn route(&self, source: &Path) -> Option<&str> {
        self.sources.get(source).map(String::as_str)
    }

    /// Why the file at `source` is not published, when the preparation said why.
    pub fn notice(&self, source: &Path) -> Option<&str> {
        self.notices.get(source).map(String::as_str)
    }

    /// The preparation's report: the number of pages, the diagnostics and the timings.
    pub fn report(&self) -> &SiteReport {
        self.report
    }

    /// The bytes of the file at `route`, a page or a file that a rendered page names, such as
    /// a script, a stylesheet, a reference fragment or a copied asset; `None` when the
    /// preview has no such file. A route a page names becomes available once that page has
    /// been rendered.
    pub fn get(&mut self, route: &str) -> Option<Vec<u8>> {
        self.answer(route)?.wait()
    }

    /// Like [`get`](Self::get), but a file that another thread is still computing comes
    /// back as [`Answer::Later`] at once, so the caller can wait for it elsewhere.
    pub fn answer(&mut self, route: &str) -> Option<Answer> {
        match (self.render)(Ask::Route(route)) {
            Reply::Route(answer) => answer,
            Reply::Text(_) | Reply::NewPage(_) | Reply::EmptyPage(_) => None,
        }
    }

    /// The page of `source`, a path relative to the garden root such as `pages/Recipes.md`,
    /// rendered from `text` instead of the file, such as an editor buffer that is not saved.
    ///
    /// The bytes are those [`get`](Self::get) would answer at the page's route had the garden
    /// been prepared with `text` in the file. No other page is read, only the assets the text
    /// names, and the prepared site
    /// keeps serving the file's page at the route; the files the rendered page names, such as
    /// its reference fragments and assets, become available from `get`. When the text changes
    /// something the prepared site or another page depends on, such as the page's title or a
    /// link to a page the site does not have, the answer is [`PrepareAgain`] with the reason.
    pub fn render_text(&mut self, source: &Path, text: &str) -> Result<Vec<u8>, PrepareAgain> {
        self.render_text_with(source, text, &[])
    }

    /// Like [`render_text`](Self::render_text), where `unsaved` holds other pages of the
    /// prepared site with their new text, such as an editor's other open buffers. A block
    /// reference or embed on the page shows those pages' blocks from that text, so a reference
    /// to an `id::` that only an unsaved text holds shows the block. Every other part of the
    /// page, such as its linked references, reads the other pages as prepared. A path that
    /// is not a page of the prepared site, or that is `source`, is ignored.
    pub fn render_text_with(
        &mut self,
        source: &Path,
        text: &str,
        unsaved: &[(&Path, &str)],
    ) -> Result<Vec<u8>, PrepareAgain> {
        match (self.render)(Ask::Text(source, text, unsaved)) {
            Reply::Text(answer) => answer,
            Reply::Route(_) | Reply::NewPage(_) | Reply::EmptyPage(_) => {
                Err(PrepareAgain::NotPrepared)
            }
        }
    }

    /// The page titled `title` at `route` that `source`, a file the prepared site has no page
    /// for yet, makes from `text`, such as the buffer of a new page's file before its first
    /// save, as Logseq 0.10.15 shows a new page's blocks as soon as they are typed.
    ///
    /// The bytes are those [`render_text_with`](Self::render_text_with) would answer had the
    /// garden been prepared with the page's file holding an empty line, then edited to `text`:
    /// the page shows its blocks, with no references, since no page names it. `route` is the
    /// route [`render_empty_page`](Self::render_empty_page) answered for `title`. When the
    /// text needs a preparation to draw right, the answer is [`PrepareAgain`] with the reason,
    /// as it is for a prepared page: for example, page properties, a name for the page itself
    /// or a query. [`PrepareAgain::NotPrepared`] answers when `source` has a page in the
    /// prepared site, when another page holds `route`, or when `text` is blank.
    /// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148
    pub fn render_unsaved_page(
        &mut self,
        source: &Path,
        title: &str,
        route: &str,
        text: &str,
        unsaved: &[(&Path, &str)],
    ) -> Result<Vec<u8>, PrepareAgain> {
        let ask = Ask::Unsaved(UnsavedPage {
            source,
            title,
            route,
            text,
            unsaved,
        });
        match (self.render)(ask) {
            Reply::Text(answer) => answer,
            Reply::Route(_) | Reply::NewPage(_) | Reply::EmptyPage(_) => {
                Err(PrepareAgain::NotPrepared)
            }
        }
    }

    /// The page with no file that `text`, the new text of `source`, gives `route`: its title
    /// and the bytes [`get`](Self::get) would answer at the route had the garden been prepared
    /// with `text` in the file, as Logseq opens a page as soon as a block names it. The files
    /// the page names, such as its reference fragments, become available from `get`.
    ///
    /// `None` when [`render_text_with`](Self::render_text_with) can't render the text, when
    /// the text gives no new page that route, or when the text holds a query or a deck, which
    /// the new page's references would show with the old text's results.
    pub fn render_new_page(
        &mut self,
        source: &Path,
        text: &str,
        unsaved: &[(&Path, &str)],
        route: &str,
    ) -> Option<(String, Vec<u8>)> {
        match (self.render)(Ask::NewPage(source, text, unsaved, route)) {
            Reply::NewPage(answer) => answer,
            Reply::Route(_) | Reply::Text(_) | Reply::EmptyPage(_) => None,
        }
    }

    /// The route of the page with no file titled `title`, in any letter case, such as a
    /// journal only a link names.
    pub fn fileless_route(&self, title: &str) -> Option<&str> {
        let key = lookup_key(title);
        self.fileless
            .iter()
            .find(|(_, other)| lookup_key(other) == key)
            .map(|(route, _)| route.as_str())
    }

    /// Draw the page titled `title`, which no file or name gives a page, as a page whose one
    /// block is empty, as Logseq 0.10.15 shows a page with no blocks, and answer with its
    /// route: the route publishing gives the title, so the page the file makes once saved
    /// takes the same address. A title in a journal format draws a journal page.
    /// [`get`](Self::get) then serves the page at that route. `None` when another page holds
    /// that route, or when `title` is blank.
    /// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148
    pub fn render_empty_page(&mut self, title: &str) -> Option<String> {
        match (self.render)(Ask::EmptyPage(title)) {
            Reply::EmptyPage(route) => route,
            Reply::Route(_) | Reply::Text(_) | Reply::NewPage(_) => None,
        }
    }
}

/// An edited page's visible properties and the metadata each first-party plugin gives it, by
/// plugin id.
type EditedMetadata<'e> = (
    &'e [(String, String)],
    &'e BTreeMap<String, serde_json::Map<String, serde_json::Value>>,
);

/// A copy of the page names that holds the new pages a page rendered from new text names:
/// the page's route, the copy and the new pages' titles.
type LiveNames = (
    String,
    crate::page_names::PageNameIndex<String>,
    Vec<String>,
);

/// What an edited page's render reads in place of the prepared page's parts.
struct EditedParts<'e, 'a> {
    /// The page names, with a page with no file for each name the new text adds.
    names: &'e crate::page_names::PageNameIndex<String>,
    properties: &'e properties::PropertyView,
    targets: &'e crate::transclusion::ReferenceTargets<String>,
    documents: &'e BTreeMap<String, crate::transclusion::EmbedPage<'a>>,
    source_anchors: BTreeSet<usize>,
    /// The anchors first-party build steps place on the page as the new text writes it.
    plugin_anchors: BTreeSet<usize>,
    /// The page's own query boxes, run against the garden with the new text, when the page
    /// shows a query.
    boxes: Option<&'e dyn PageQueries>,
}

/// The lines of the block whose bullet starts at byte `start` of `source`, up to the next
/// bullet: what a reference to the block can show.
fn own_lines(source: &str, start: usize) -> &str {
    let rest = source.get(start..).unwrap_or_default();
    let mut fenced = false;
    let mut end = 0;
    for (number, line) in rest.split_inclusive('\n').enumerate() {
        let line_start = line.trim_start();
        let bullet =
            line_start == "-" || line_start.starts_with("- ") || line_start.starts_with("-\n");
        if number > 0 && bullet && !fenced {
            break;
        }
        // A line inside a code fence that looks like a bullet belongs to the block.
        if line_start.trim_start_matches(['-', ' ']).starts_with("```") {
            fenced = !fenced;
        }
        end += line.len();
    }
    &rest[..end]
}

/// A page rendered from new text, and the files it names.
struct EditedPage {
    html: String,
    /// Reference fragments, query results and hierarchy files the page loads.
    files: Vec<(String, String)>,
    /// The assets the render copied, by route: their garden-relative path and contents.
    copied: BTreeMap<String, (PathBuf, Vec<u8>)>,
    /// The page with no file the new text gives the route a render asked for: its title, its
    /// HTML and the files it loads.
    new_page: Option<NewPage>,
}

/// A page with no file that new text names: its title, its HTML and the files it loads.
type NewPage = (String, String, Vec<(String, String)>);

/// Which pages show blocks of which other pages: a block reference `((…))` shows the first
/// line of a block, and an embed `{{embed …}}` shows a page or a block with its children.
/// For each page, the other pages that show its blocks, and whether one of them embeds them.
struct Transclusions {
    shown_by: BTreeMap<String, BTreeMap<String, bool>>,
}

impl Transclusions {
    /// `owner` gives the page that owns a block id, and `resolve` the page a name names.
    fn find<'d>(
        pages: impl Iterator<Item = (&'d str, &'d crate::garden::GardenDocument)>,
        owner: &dyn Fn(&str) -> Option<String>,
        resolve: &dyn Fn(&str) -> Option<String>,
    ) -> Self {
        let mut shown_by: BTreeMap<String, BTreeMap<String, bool>> = BTreeMap::new();
        for (route, document) in pages {
            let source = &document.source;
            // Each page this one shows blocks of, and whether it embeds them.
            let mut shown: BTreeMap<String, bool> = BTreeMap::new();
            for (start, _) in source.match_indices("((") {
                if let Some(end) = source[start + 2..].find("))")
                    && let Some(page) = owner(source[start + 2..start + 2 + end].trim())
                {
                    shown.entry(page).or_insert(false);
                }
            }
            for (start, _) in source.match_indices("{{embed") {
                let rest = &source[start..];
                let inside = &rest[..rest.find("}}").unwrap_or(rest.len())];
                let page = if let Some(open) = inside.find("[[")
                    && let Some(end) = inside[open + 2..].find("]]")
                {
                    resolve(&inside[open + 2..open + 2 + end])
                } else if let Some(open) = inside.find("((")
                    && let Some(end) = inside[open + 2..].find("))")
                {
                    owner(inside[open + 2..open + 2 + end].trim())
                } else {
                    None
                };
                if let Some(page) = page {
                    shown.insert(page, true);
                }
            }
            for (page, embeds) in shown {
                if page != route {
                    *shown_by
                        .entry(page)
                        .or_default()
                        .entry(route.to_owned())
                        .or_default() |= embeds;
                }
            }
        }
        Self { shown_by }
    }

    /// Whether one of `listed`, the pages whose blocks a page's references list, shows blocks
    /// of `route`, directly or through pages that show them: `None` when none does, else
    /// whether an embed is among the pages that show them.
    fn shows(&self, route: &str, listed: &BTreeSet<String>) -> Option<bool> {
        let mut seen = BTreeSet::from([route.to_owned()]);
        let mut next = vec![route.to_owned()];
        let (mut shown, mut embedded) = (false, false);
        while let Some(page) = next.pop() {
            for (other, embeds) in self.shown_by.get(&page).into_iter().flatten() {
                embedded |= embeds;
                shown |= listed.contains(other);
                if seen.insert(other.clone()) {
                    next.push(other.clone());
                }
            }
        }
        shown.then_some(embedded)
    }
}

/// The body of one selected page and the files it needs.
struct PageBody {
    /// The page properties and the outline: what the journals feed shows of the page.
    top: String,
    /// Everything inside `<main>` after the title.
    body: String,
    /// Reference fragments, query results and hierarchy files the page loads.
    files: Vec<(String, String)>,
    /// The outline blocks that carry their source position.
    source_anchors: BTreeSet<usize>,
    diagnostics: Vec<String>,
    /// Whether a block the Linked or Unlinked References copy shows a query.
    sections_show_queries: bool,
}

/// Copy a local asset that rendered content requests, and answer with its route.
fn copy_asset(
    root: &Path,
    copied: &mut BTreeMap<String, (PathBuf, Vec<u8>)>,
    source: &Path,
    url: &str,
) -> Result<String, String> {
    let resolved = assets::resolve_asset(root, source, url)?;
    let route = assets::asset_route(&resolved.relative_path, &resolved.extension)?;
    if let Some((previous, _)) = copied.get(&route) {
        if previous != &resolved.relative_path {
            return Err("asset route collision".to_owned());
        }
    } else {
        copied.insert(route.clone(), (resolved.relative_path, resolved.contents));
    }
    Ok(route)
}

/// The scripts and stylesheets a previewed page may load, which publishing writes when a
/// page needs them.
fn preview_files(readable: bool, properties: bool) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = shared_files()
        .into_iter()
        .map(|(route, contents)| (route.to_owned(), contents))
        .collect();
    files.extend([
        (shell::SCRIPT_ROUTE.to_owned(), shell::script()),
        (
            outline::SCRIPT_ROUTE.to_owned(),
            if readable {
                readable::outline(outline::SCRIPT)
            } else {
                outline::SCRIPT.to_owned()
            },
        ),
        (shell::SIDEBAR_ROUTE.to_owned(), shell::sidebar_script()),
        (shell::SLIDES_ROUTE.to_owned(), shell::slides_script()),
        (
            shell::SIDEBAR_STYLES_ROUTE.to_owned(),
            shell::SIDEBAR_STYLES.to_owned(),
        ),
        (references::SCRIPT_ROUTE.to_owned(), references::script()),
        (queries::SCRIPT_ROUTE.to_owned(), queries::script()),
        (queries::STYLES_ROUTE.to_owned(), queries::STYLES.to_owned()),
        (media::SCRIPT_ROUTE.to_owned(), media::SCRIPT.to_owned()),
        (media::STYLES_ROUTE.to_owned(), media::STYLES.to_owned()),
        (
            dialogue::SCRIPT_ROUTE.to_owned(),
            dialogue::SCRIPT.to_owned(),
        ),
        (derived::STYLES_ROUTE.to_owned(), derived::STYLES.to_owned()),
    ]);
    if properties {
        files.push((
            format!("lsg-properties-{}.mjs", digest(properties::SCRIPT)),
            properties::SCRIPT.to_owned(),
        ));
    }
    files
}

/// Prepare the garden, then publish it or hand it to a preview.
fn build_site(
    root: &Path,
    format: FilenameFormat,
    selection: &NamespaceSelection,
    options: &SiteOptions,
    mode: Mode<'_>,
) -> Result<SiteReport, SiteError> {
    let mut stopwatch = Stopwatch::start();
    let stylesheet = match options.stylesheet.as_deref() {
        Some(path) => Some(stylesheet_contents(path)?),
        None if options.garden_stylesheet => garden_stylesheet_contents(root)?,
        None => None,
    };
    // The garden's file is linked by its contents, so a browser fetches a changed file again
    // and a local view sees that each page changed.
    let garden_route = stylesheet
        .as_ref()
        .filter(|_| options.stylesheet.is_none())
        .map(|contents| {
            format!(
                "custom.css?v={}",
                digest(&String::from_utf8_lossy(contents))
            )
        });
    let stylesheet_route = match &garden_route {
        Some(route) => Some(route.as_str()),
        None => stylesheet.as_ref().map(|_| "custom.css"),
    };
    let first_party =
        crate::garden_settings::read_first_party(root).map_err(SiteError::PluginKey)?;
    let install = crate::garden_settings::read_install(root).map_err(SiteError::Install)?;
    let favicons = crate::garden_settings::read_favicon(root).map_err(SiteError::Favicon)?;
    let offline = crate::garden_settings::read_offline(root).map_err(SiteError::Offline)?;
    let listed_redirects =
        crate::garden_settings::read_redirects(root).map_err(SiteError::Redirects)?;
    let plugin_manifests = crate::plugins::read_plugins(&options.plugins, &first_party)
        .map_err(SiteError::InvalidPlugin)?;
    if options.refuse_build_commands {
        refuse_build_commands(&plugin_manifests)?;
    }
    let mut build_plugins = build_plugins(&plugin_manifests, &options.build_plugins)?;
    // Build plugins that run a command read every page, so no page can be rendered alone.
    let external_build_plugins = !build_plugins.is_empty();
    let source_root = root;
    let root = fs::canonicalize(source_root).map_err(|error| io_error(source_root, error))?;
    let output = match &mode {
        Mode::Publish(output) => Some(fresh_destination(&root, output)?),
        Mode::Preview(_) => None,
    };
    let mut garden = load_garden_timed(source_root, &mut stopwatch).map_err(SiteError::Garden)?;
    // Reading the git history takes seconds on a large garden; it runs while pages render.
    let git_root = root.clone();
    let git_dates = queries::LazyDates::new(std::thread::spawn(move || GitDates::read(git_root)));
    let mut report = SiteReport {
        pages: 0,
        journals: 0,
        reference_only_pages: 0,
        assets: 0,
        skipped_journals: 0,
        withheld_pages: 0,
        diagnostics: Vec::new(),
        timings: Timings::default(),
    };
    let (settings, settings_diagnostics) = GardenSettings::read(&root);
    let shadowed = crate::publication::remove_shadowed(&mut garden, format, &settings);
    let readable = options.page_urls == PageUrls::Readable;
    let publication = crate::publication::select_pages(
        &garden,
        format,
        selection,
        &settings,
        options.journals,
        options.page_urls,
        !options.every_page,
    )
    .map_err(|error| match error {
        SelectError::Title(error) => SiteError::Title(error),
        SelectError::Collision { title, files } => SiteError::Collision { title, files },
        SelectError::PageUrl(error) => SiteError::PageUrl(error),
    })?;
    report.skipped_journals = publication.skipped_journals;
    report.withheld_pages = publication.withheld_pages;
    report.diagnostics.extend(
        shadowed
            .into_iter()
            .chain(publication.notices.iter().cloned())
            .map(|notice| SiteDiagnostic {
                source: notice.source,
                message: notice.message,
            }),
    );
    let Publication {
        pages: mut selected,
        routes,
        keys: pages,
        namespaces: generated,
        reference_only,
        withheld: withheld_titles,
        garden_titles,
        garden_names,
        journal_dates,
        journal_formats,
        names,
        aliases: alias_keys,
        spellings,
        alias_spellings,
        folders,
        ..
    } = publication;
    if settings.url_safe_page_names {
        report.diagnostics.extend(url_safe_titles::diagnostics(
            &selected,
            &generated,
            &reference_only,
        ));
    }
    let hierarchy = hierarchy::Hierarchy::new(
        &routes,
        &withheld_titles,
        &generated,
        &alias_spellings,
        &reference_only,
        settings.hierarchy_rows,
    );
    let homepage_route = options
        .homepage
        .as_deref()
        .map(|name| match names.candidates(name) {
            [route] => Ok(route.clone()),
            _ => Err(SiteError::InvalidHomepage),
        })
        .transpose()?;
    let has_homepage = homepage_route.is_some();
    let build_date = options.build_date.unwrap_or_else(journals::build_date);
    // The feed lists reference-only journals too, as Logseq's journals view lists every
    // journal page up to today.
    let mut feed_dates = journal_dates.clone();
    if options.journals {
        feed_dates.extend(
            reference_only
                .values()
                .filter_map(|page| Some((page.route.clone(), page.journal?))),
        );
    }
    let feed = journals::Feed::plan(
        &feed_dates,
        build_date,
        settings.features.journals,
        has_homepage,
    );
    let (favorites, favorite_diagnostics) =
        resolve_favorites(&settings.favorites, &names, &spellings);
    let (sidebar, sidebar_diagnostics) = resolve_sidebar(&settings.sidebar, &names);
    let sidebar = sidebar
        .into_iter()
        .map(|card| match card {
            SidebarCard::Contents => "contents".to_owned(),
            SidebarCard::Page(route) => route,
        })
        .collect();
    let contents = match names.candidates("contents") {
        [route] => Some(route.clone()),
        _ => None,
    };
    for message in settings_diagnostics
        .into_iter()
        .chain(favorite_diagnostics)
        .chain(sidebar_diagnostics)
    {
        report.diagnostics.push(SiteDiagnostic {
            source: "logseq/config.edn".into(),
            message,
        });
    }
    let index_route = if has_homepage || feed.home() {
        "pages.html"
    } else {
        "index.html"
    };
    let (reference_config, config_diagnostics) = config::read(&root);
    let colours = install
        .as_ref()
        .map(|_| crate::install::Colours::from_theme(include_str!("theme.css")));
    let touch_icon = !favicons
        .as_ref()
        .is_some_and(crate::favicon::Favicons::has_touch_icon);
    let install_head = colours
        .as_ref()
        .map(|colours| crate::install::head(colours, touch_icon));
    let mut shell = shell::Shell {
        flashcards: None,
        graph_shortcut: settings.graph_shortcut,
        favorites,
        all_pages: index_route,
        journals: feed.first_route(),
        contents,
        sidebar,
        properties: reference_config.properties,
        readable,
        install: install_head.clone(),
        favicon: favicons.as_ref().map(crate::favicon::Favicons::head),
        offline: offline.on(),
    };
    let mut homepage_document = None;
    for message in config_diagnostics {
        report.diagnostics.push(SiteDiagnostic {
            source: "logseq/config.edn".into(),
            message,
        });
    }
    let mut alias_groups = crate::page_names::AliasGroups::default();
    for (title, route, document) in &selected {
        alias_groups.insert(route.clone(), title, document);
    }
    let property_views: BTreeMap<_, _> = selected
        .iter()
        .map(|(_, route, document)| {
            (
                route.clone(),
                properties::view(
                    document,
                    route,
                    &names,
                    &alias_groups,
                    &garden_names,
                    &routes,
                    &reference_config,
                ),
            )
        })
        .collect();
    // First-party build steps choose their pages from the authored properties and outlines.
    let mut first_party_anchors: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    let selected_by_route: BTreeMap<&str, &crate::garden::GardenDocument> = selected
        .iter()
        .map(|(_, route, document)| (route.as_str(), *document))
        .collect();
    for manifest in &plugin_manifests {
        let Some(crate::plugins::BuildStep::InProcess(plugin)) = manifest.build else {
            continue;
        };
        let selected_document = |route: &str| selected_by_route.get(route).copied();
        let resolve = |name: &str| match names.candidates(name) {
            [route] => format!("route:{route}"),
            _ => format!("name:{}", lookup_key(name)),
        };
        let asset_url = |source: &Path, url: &str| assets::published_route(&root, source, url);
        let step = plugin.build_step(&crate::first_party::FirstPartyInputs {
            pages: &selected,
            document: &selected_document,
            names: &names,
            routes: &routes,
            hidden_properties: &reference_config.hidden_properties,
            resolve: &resolve,
            asset_url: &asset_url,
        });
        report.diagnostics.extend(
            step.diagnostics
                .into_iter()
                .map(|(source, message)| SiteDiagnostic { source, message }),
        );
        for (route, starts) in step.anchors {
            first_party_anchors.entry(route).or_default().extend(starts);
        }
        build_plugins.push(BuildEntry {
            plugin: step.plugin,
            has_module: manifest.module.is_some(),
        });
    }
    build_plugins.sort_by(|left, right| left.plugin.id().cmp(right.plugin.id()));
    // Build plugins run on their own threads while the indexes below are built, and are
    // joined before the first page renders. Without build plugins nothing here runs.
    let pending_plugins = (!build_plugins.is_empty()).then(|| {
        let view = Arc::new(crate::publication::PublicationView::from_parts(
            &selected,
            &journal_dates,
            &generated,
            &reference_only,
            |route| {
                property_views
                    .get(route)
                    .map_or(&[][..], |view| view.visible.as_slice())
            },
            build_plugins
                .iter()
                .any(|entry| entry.plugin.wants_blocks()),
        ));
        let threads: Vec<_> = build_plugins
            .iter()
            .map(|entry| {
                let plugin = Arc::clone(&entry.plugin);
                let view = Arc::clone(&view);
                std::thread::spawn(move || {
                    let plugin_view = crate::publication::PluginView::new(
                        &view,
                        plugin.page_properties(),
                        plugin.wants_blocks(),
                    );
                    plugin.contribute(&plugin_view)
                })
            })
            .collect();
        (view, threads)
    });
    let reference_index = references::References::new(
        &selected,
        &names,
        &alias_groups,
        reference_config.properties.then_some(&property_views),
        hierarchy
            .entries()
            .map(|node| (node.route.clone(), node.title.clone()))
            .chain(
                reference_only
                    .values()
                    .map(|page| (page.route.clone(), page.title.clone())),
            )
            .collect(),
        journal_dates.clone(),
        &settings,
    )
    .with_one_unlinked_file(reference_only.keys().cloned().collect());
    // Publishing computes the graph's layouts and neighbourhood files while pages render.
    // The preview starts them the first time a client asks for a graph file.
    let start_graph = || {
        let mut published: BTreeSet<String> = pages.keys().cloned().collect();
        published.extend(hierarchy.entries().map(|node| lookup_key(&node.title)));
        let hidden = graph::hidden_names(&garden_titles, &published);
        let journal_routes: BTreeSet<String> = journal_dates
            .keys()
            .cloned()
            .chain(
                reference_only
                    .values()
                    .filter(|page| page.journal.is_some())
                    .map(|page| page.route.clone()),
            )
            .collect();
        let reference_routes: BTreeSet<String> = reference_only.keys().cloned().collect();
        let journal_title = |name: &str| {
            parse_journal_reference(name, &journal_formats)
                .map(|date| journal_formats.title.format(date))
        };
        graph::Pending::start(
            &crate::graph::GraphSource {
                index: reference_index.index(),
                journals: &journal_routes,
                reference_only: &reference_routes,
                hidden: &hidden,
                journal_title: &journal_title,
            },
            !journal_routes.is_empty(),
            settings.forces,
            options.layout_cache.clone(),
        )
    };
    let graph_files = matches!(mode, Mode::Publish(_)).then(&start_graph);
    // Embeds show page titles while `selected` is still sorted and consumed below.
    let embed_pages: Vec<(String, String, &crate::garden::GardenDocument)> = selected.clone();
    let selected_documents = embed_pages
        .iter()
        .map(|(title, route, document)| {
            (
                route.clone(),
                crate::transclusion::EmbedPage { title, document },
            )
        })
        .collect();
    let mut targets = crate::transclusion::ReferenceTargets::default();
    for (_, route, document) in &selected {
        targets.add_page(route.clone(), &document.parsed.blocks);
    }
    let resolve = |name: &str| reference_index.resolve(&names, name);
    let queries = queries::Queries::new(
        &reference_index,
        &resolve,
        &journal_formats,
        build_date,
        references::Context {
            config: &reference_config,
            names: &names,
            targets: &targets,
            documents: &selected_documents,
            boxes: None,
            results: None,
        },
        &git_dates,
    );
    // Decks are chosen with the query evaluator, then fixed at the build time.
    let flashcards = settings.features.flashcards.then(|| {
        let now = match options.build_date {
            Some(date) => date.unix_days() * 86_400,
            None => journals::build_seconds(),
        };
        flashcards::Flashcards::new(
            &reference_index,
            queries.graph(),
            &resolve,
            build_date,
            &journal_formats,
            now,
            references::Context {
                config: &reference_config,
                names: &names,
                targets: &targets,
                documents: &selected_documents,
                boxes: None,
                results: None,
            },
        )
    });
    shell.flashcards = flashcards.as_ref().map(flashcards::Flashcards::due);
    let boxes = PageBoxes {
        queries: &queries,
        flashcards: flashcards.as_ref(),
    };
    queries.render_decks_in_results(&boxes);
    // Default journal queries render under the build date's journal; Datalog ones cannot.
    let default_queries: Vec<String> = config::read_text(&root)
        .ok()
        .flatten()
        .map(|text| crate::query::default_journal_queries(&text))
        .unwrap_or_default()
        .into_iter()
        .filter(|text| {
            let datalog = matches!(
                crate::query::parse_advanced(text, build_date, &journal_formats),
                Ok(crate::query::AdvancedQuery {
                    query: crate::query::AdvancedBody::Datalog(_),
                    ..
                })
            );
            if datalog {
                report.diagnostics.push(SiteDiagnostic {
                    source: "logseq/config.edn".into(),
                    message: "Default journal query skipped: this published site runs Datalog over pages, not over blocks".to_owned(),
                });
            }
            !datalog
        })
        .collect();
    let mut search = options
        .search
        .as_ref()
        .map(|options| search::Search::new(&selected, &reference_only, &names, &targets, options));
    // Only selected source reaches the renderer and may request asset contents.
    let mut copied: BTreeMap<String, (PathBuf, Vec<u8>)> = BTreeMap::new();
    let mut documents = BTreeMap::new();
    let mut feed_bodies = BTreeMap::new();
    let mut site_pages = Vec::new();
    stopwatch.lap("index");
    let mut contributions = match pending_plugins {
        None => crate::contributions::Resolved::default(),
        Some((view, threads)) => collect_contributions(&build_plugins, &view, threads)?,
    };
    for (route, starts) in first_party_anchors {
        contributions
            .anchors
            .entry(route)
            .or_default()
            .extend(starts);
    }
    stopwatch.lap("plugins");
    selected.sort_by(|left, right| left.0.cmp(&right.0));
    code::prepare(selected.iter().map(|(_, _, document)| *document));
    let mut asset = |source: &Path, url: &str| copy_asset(&root, &mut copied, source, url);
    // Releases before lsg spelled a page's title as Logseq does named its digest file after
    // the title its file name or `title::` gives.
    let earlier_titles: Vec<(String, String)> = if options.old_url_redirects && readable {
        selected
            .iter()
            .filter(|(_, _, document)| document.kind == crate::garden::DocumentKind::Page)
            .filter_map(|(title, route, document)| {
                crate::page_titles::written_title(document, format)
                    .ok()
                    .filter(|written| written != title)
                    .map(|written| (written, route.clone()))
            })
            .collect()
    } else {
        Vec::new()
    };
    // The body of one selected page, which publishing and the preview render alike. An
    // edited page brings the parts its own text decides; `PreviewSite::render_text` refuses
    // an edit that changes anything else this closure reads.
    let page_body =
        |title: &str,
         route: &str,
         document: &crate::garden::GardenDocument,
         search_anchors: Option<&BTreeSet<usize>>,
         edited: Option<&EditedParts<'_, '_>>,
         asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>| {
            let names = edited.map_or(&names, |parts| parts.names);
            let properties =
                edited.map_or_else(|| &property_views[route], |parts| parts.properties);
            // An edited page's own queries run against the garden with its new text.
            let own_boxes: &dyn PageQueries =
                edited.and_then(|parts| parts.boxes).unwrap_or(&boxes);
            let page_targets = edited.map_or(&targets, |parts| parts.targets);
            let documents = edited.map_or(&selected_documents, |parts| parts.documents);
            let mut omitted = properties.sequence_keys.clone();
            omitted.extend(reference_config.hidden_properties.iter().cloned());
            let sequence = if reference_config.sequence {
                sequence::navigation(document, route, names, &routes, &omitted)
            } else {
                String::new()
            };
            let mut source_anchors = edited.map_or_else(
                || reference_index.source_anchors(route),
                |parts| parts.source_anchors.clone(),
            );
            source_anchors.extend(search_anchors.into_iter().flatten().copied());
            if options.source_anchors {
                source_anchors.extend(document.parsed.blocks.iter().filter_map(
                    |block| match block {
                        crate::ast::Block::Bullet {
                            span: Some(span), ..
                        } => Some(span.0),
                        _ => None,
                    },
                ));
            }
            let page_rows = contributions
                .rows
                .get(route)
                .map(|placed| derived::page_rows(placed))
                .unwrap_or_default();
            match edited {
                Some(parts) => source_anchors.extend(parts.plugin_anchors.iter().copied()),
                None => source_anchors.extend(
                    contributions
                        .anchors
                        .get(route)
                        .into_iter()
                        .flatten()
                        .copied(),
                ),
            }
            let mut rendered = render::render_document_with_source_anchors(
                document,
                names,
                page_targets,
                route,
                documents,
                render::PageRender {
                    source_anchors,
                    show_brackets: settings.show_brackets,
                    queries: Some(own_boxes as &dyn render::QueryBoxes),
                    derived: page_rows.blocks,
                },
                asset,
            );
            if journal_dates.get(route) == Some(&build_date) && !default_queries.is_empty() {
                let mut boxes = String::new();
                for text in &default_queries {
                    let query = own_boxes.default_query(route, text, asset);
                    boxes.push_str(&query.html);
                    rendered.diagnostics.extend(query.diagnostics);
                }
                if !boxes.is_empty() {
                    rendered
                        .html
                        .push_str(&format!("<div class=\"lsg-default-queries\">{boxes}</div>"));
                }
            }
            rendered.html.push_str(&page_rows.end);
            let mut files = own_boxes.take_files();
            let sections = reference_index.render(
                route,
                &references::Context {
                    config: &reference_config,
                    names,
                    targets: page_targets,
                    documents,
                    boxes: Some(&boxes),
                    results: None,
                },
                asset,
            );
            let hierarchy_section = if journal_dates.contains_key(route) {
                hierarchy::Section::default()
            } else {
                hierarchy.bottom_view(title, route, settings.show_brackets)
            };
            let top = properties.html.clone() + &rendered.html;
            let body = top.clone()
                + &sequence
                + &sections.tagged
                + &sections.linked
                + &hierarchy_section.html
                + &sections.unlinked;
            // A query in a block the sections copy writes its fragment files as it renders.
            let section_files = queries.take_files();
            let sections_show_queries = [&sections.tagged, &sections.linked, &sections.unlinked]
                .iter()
                .any(|html| html.contains(queries::MARKER))
                || sections
                    .files
                    .iter()
                    .any(|(_, file)| file.contains(queries::MARKER));
            files.extend(sections.files);
            files.extend(section_files);
            files.extend(hierarchy_section.files);
            PageBody {
                sections_show_queries,
                top,
                body,
                files,
                source_anchors: rendered.source_anchors,
                diagnostics: rendered
                    .diagnostics
                    .into_iter()
                    .chain(sections.diagnostics)
                    .collect(),
            }
        };
    // The content of a namespace page with no file, and the files it loads.
    let namespace_body =
        |node: &hierarchy::Node, asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>| {
            let sections = reference_index.render(
                &node.route,
                &references::Context {
                    config: &reference_config,
                    names: &names,
                    targets: &targets,
                    documents: &selected_documents,
                    boxes: Some(&boxes),
                    results: None,
                },
                asset,
            );
            let hierarchy_section =
                hierarchy.bottom_view(&node.title, &node.route, settings.show_brackets);
            let body = page_status::notice().to_owned()
                + &contributions
                    .rows
                    .get(&node.route)
                    .map(|placed| derived::page_rows(placed).end)
                    .unwrap_or_default()
                + &sections.tagged
                + &sections.linked
                + &hierarchy_section.html
                + &sections.unlinked;
            let mut files = sections.files;
            files.extend(queries.take_files());
            files.extend(hierarchy_section.files);
            (body, files)
        };
    // The content of a page with no file that published blocks name, and the files it loads:
    // the sections around the blocks, as Logseq shows a page with no blocks, without the
    // Namespace notice.
    // `refs` and `names` are the prepared ones, or, for a page new text names, copies that
    // hold the new text and the new page (issue #2452).
    let reference_body_with =
        |page: &crate::reference_only::ReferenceOnlyPage,
         refs: &references::References<'_>,
         names: &crate::page_names::PageNameIndex<String>,
         targets: &crate::transclusion::ReferenceTargets<String>,
         documents: &BTreeMap<String, crate::transclusion::EmbedPage<'_>>,
         hierarchy: &hierarchy::Hierarchy,
         asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>| {
            let sections = refs.render(
                &page.route,
                &references::Context {
                    config: &reference_config,
                    names,
                    targets,
                    documents,
                    boxes: Some(&boxes),
                    results: None,
                },
                asset,
            );
            // `MacOS ` keeps its space, so the namespace `MacOS`, which the hierarchy finds by
            // the trimmed name, is not its hierarchy.
            let hierarchy_section =
                if page.journal.is_some() || crate::page_names::has_outer_space(&page.title) {
                    hierarchy::Section::default()
                } else {
                    hierarchy.bottom_view(&page.title, &page.route, settings.show_brackets)
                };
            let body = contributions
                .rows
                .get(&page.route)
                .map(|placed| derived::page_rows(placed).end)
                .unwrap_or_default()
                + &sections.tagged
                + &sections.linked
                + &hierarchy_section.html
                + &sections.unlinked;
            let mut files = sections.files;
            files.extend(queries.take_files());
            files.extend(hierarchy_section.files);
            (body, files)
        };
    let reference_body =
        |page: &crate::reference_only::ReferenceOnlyPage,
         asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>| {
            reference_body_with(
                page,
                &reference_index,
                &names,
                &targets,
                &selected_documents,
                &hierarchy,
                asset,
            )
        };
    // The hierarchy's pages by title, and the All pages list made from them and the pages
    // with no file.
    let mut entries = hierarchy.entries().collect::<Vec<_>>();
    entries.sort_by(|left, right| left.title.cmp(&right.title));
    let all_pages_list = |dates: Option<&GitDates>| {
        page_list(
            entries
                .iter()
                .map(|node| PageSource {
                    id: node.route.clone(),
                    title: node.title.clone(),
                    kind: if node.generated {
                        PageKind::Namespace
                    } else if journal_dates.contains_key(&node.route) {
                        PageKind::Journal
                    } else {
                        PageKind::Page
                    },
                    document: selected_documents
                        .get(&node.route)
                        .map(|page: &crate::transclusion::EmbedPage| page.document),
                })
                .chain(reference_only.values().map(|page| PageSource {
                    id: page.route.clone(),
                    title: page.title.clone(),
                    kind: if page.journal.is_some() {
                        PageKind::Journal
                    } else {
                        PageKind::Reference
                    },
                    document: None,
                })),
            reference_index.index(),
            dates,
        )
    };
    if let Mode::Preview(serve) = mode {
        // A service worker would keep serving pages from before a change.
        shell.offline = false;
        let readable_script = readable.then(readable::script);
        let mut files: BTreeMap<String, Vec<u8>> =
            preview_files(readable, reference_config.properties)
                .into_iter()
                .map(|(route, text)| (route, text.into_bytes()))
                .collect();
        if let Some(contents) = &stylesheet {
            files.insert("custom.css".to_owned(), contents.clone());
        }
        // The live view loads the plugin host as a published site does. Its pages keep one
        // revision, since the view never adopts a page from another preparation.
        let live_host = options.live_host.as_deref().filter(|_| {
            plugin_manifests
                .iter()
                .any(|plugin| plugin.module.is_some())
        });
        let host_route = live_host.map(|_| {
            let (route, script) = plugins::host(&plugin_manifests, readable);
            files.insert(route.clone(), script.into_bytes());
            files.extend(
                plugins::files(&plugin_manifests)
                    .into_iter()
                    .map(|(route, contents)| (route, contents.to_vec())),
            );
            route
        });
        // The blocks each page anchors for search, and the search files, built on their own
        // thread at the first request for one of them.
        let search_anchors = search
            .as_ref()
            .map(|search| search.anchors.clone())
            .unwrap_or_default();
        let searched = search.is_some();
        if searched {
            files.extend(
                search_loader()
                    .into_iter()
                    .map(|(route, text)| (route, text.into_bytes())),
            );
        }
        let mut search_files: Option<graph::Slot<BTreeMap<String, String>>> = None;
        files.extend(
            [
                (all_pages::SCRIPT_ROUTE, all_pages::script()),
                (all_pages::STYLES_ROUTE, all_pages::STYLES.to_owned()),
                (journals::SCRIPT_ROUTE, journals::SCRIPT.to_owned()),
                (journals::STYLES_ROUTE, journals::STYLES.to_owned()),
                (
                    graph::SCRIPT_ROUTE,
                    graph::script(readable.then_some(&folders)),
                ),
                (graph::WORKER_ROUTE, graph::worker()),
                (graph::STYLES_ROUTE, graph::styles()),
            ]
            .map(|(route, text)| (route.to_owned(), text.into_bytes())),
        );
        let pages: BTreeMap<&str, (&str, &crate::garden::GardenDocument)> = selected
            .iter()
            .map(|(title, route, document)| (route.as_str(), (title.as_str(), *document)))
            .collect();
        let namespace_pages: BTreeMap<&str, &hierarchy::Node> = entries
            .iter()
            .filter(|node| !pages.contains_key(node.route.as_str()))
            .map(|node| (node.route.as_str(), *node))
            .collect();
        let sources = selected
            .iter()
            .map(|(_, route, document)| (document.relative_path.clone(), route.clone()))
            .collect();
        let fileless: BTreeMap<String, String> = namespace_pages
            .iter()
            .map(|(route, node)| ((*route).to_owned(), node.title.clone()))
            .chain(
                reference_only
                    .iter()
                    .map(|(route, page)| (route.clone(), page.title.clone())),
            )
            .collect();
        let mut notices = BTreeMap::new();
        for diagnostic in &report.diagnostics {
            notices
                .entry(diagnostic.source.clone())
                .or_insert_with(|| diagnostic.message.clone());
        }
        // What publishing adds to a page's head once every page is rendered, in its order.
        // An edited page brings its visible properties and the metadata plugins give it.
        // `new_page` marks a page with no file that new text names, which the prepared site
        // lacks (issue #2452).
        let finish_as = |route: &str,
                         mut html: String,
                         edited: Option<EditedMetadata<'_>>,
                         new_page: bool|
         -> String {
            if let (Some(live), Some(host_route), Some((title, _))) =
                (live_host, &host_route, pages.get(route))
            {
                let none = Vec::new();
                let entries = match edited {
                    Some((visible, metadata)) => {
                        plugins::page_plugins(&plugin_manifests, visible, Some(metadata))
                    }
                    None => plugins::page_plugins(
                        &plugin_manifests,
                        property_views
                            .get(route)
                            .map_or(&none, |view| &view.visible),
                        contributions.metadata.get(route),
                    ),
                };
                let page = plugins::SitePage {
                    id: Some(lookup_key(title)),
                    title: (*title).to_owned(),
                    url: route.to_owned(),
                    kind: "page",
                    properties: Some(route.to_owned()),
                };
                let head = plugins::page_head(&page, "live", entries, host_route, Some(live));
                html = html.replacen("</head>", &(head + "</head>"), 1);
            }
            if searched && loads_search(route) {
                html = html.replacen("</head>", &(SEARCH_LINK.to_owned() + "</head>"), 1);
            }
            if html.contains(queries::MARKER) {
                html = html.replacen("</head>", &(queries::head() + "</head>"), 1);
            }
            if !contributions.rows.is_empty() && html.contains(derived::MARKER) {
                html = html.replacen("</head>", &(derived::head() + "</head>"), 1);
            }
            if let Some(script) = &readable_script
                && (is_readable(route) || route.ends_with(".html") && !route.contains('/'))
            {
                let canonical = if homepage_route.as_deref() == Some(route)
                    || route == "index.html" && has_homepage
                {
                    Some("./")
                } else {
                    (new_page
                        || pages.contains_key(route)
                        || namespace_pages.contains_key(route)
                        || reference_only.contains_key(route))
                    .then_some(route)
                };
                html = html.replacen(
                    "<meta charset=\"utf-8\">",
                    &format!(
                        "<meta charset=\"utf-8\">{}",
                        readable::head(route, canonical, script)
                    ),
                    1,
                );
            }
            html
        };
        let finish = |route: &str, html: String, edited: Option<EditedMetadata<'_>>| {
            finish_as(route, html, edited, false)
        };
        // Publishing writes a `.gz` route compressed, and the page's scripts decompress it.
        let stored = |(route, text): (String, String)| {
            let bytes = if route.ends_with(".gz") {
                gzip(text.as_bytes())
            } else {
                text.into_bytes()
            };
            (route, bytes)
        };
        let mut listed = false;
        // The graph's threads, from the first request for a graph file.
        let mut graph_pending: Option<graph::Pending> = None;
        // Whether the graph shows journals, known once the threads have started.
        let mut graph_journals: Option<bool> = None;
        // Whether each page's graph data has been copied into `files` from its thread.
        let mut neighbourhoods = false;
        // The routes of the prepared pages by source file, for a page rendered from new text.
        let page_sources: BTreeMap<&Path, &str> = pages
            .iter()
            .map(|(route, (_, document))| (document.relative_path.as_path(), *route))
            .collect();
        // Which pages show blocks of which others, found the first time a page is rendered
        // from new text.
        let transclusions: std::cell::OnceCell<Transclusions> = std::cell::OnceCell::new();
        // The files of the garden that write each block id, found the first time a page's
        // new text changes its ids.
        let mentions: std::cell::OnceCell<BTreeMap<String, Vec<&Path>>> =
            std::cell::OnceCell::new();
        // A copy of the reference index in which the page last rendered with its queries
        // from new text holds that text.
        let live_index: std::cell::Cell<
            Option<(String, crate::references::ReferenceIndex<String>)>,
        > = std::cell::Cell::new(None);
        // The routes of every prepared page, found the first time an edit names a new page.
        let taken_routes: std::cell::OnceCell<crate::publication::TakenRoutes> =
            std::cell::OnceCell::new();
        // The files of the garden that write each name, or are the journal it names, by the key
        // of the page it makes, found the first time an edit names a new page.
        let written_names: std::cell::OnceCell<BTreeMap<String, Vec<&Path>>> =
            std::cell::OnceCell::new();
        // A copy of the page names that holds the new pages the page last rendered from new
        // text names, with their titles, kept for the next render of the same page.
        let live_names: std::cell::Cell<Option<LiveNames>> = std::cell::Cell::new(None);
        // The key of the page a name makes: a journal's by its title, as Logseq names it.
        let page_key = |name: &str| match parse_journal_reference(name, &journal_formats) {
            Some(date) => lookup_key(&journal_formats.title.format(date)),
            None => crate::page_names::reference_key(name),
        };
        // The page names with a page with no file for each name in `fresh`, the names an
        // edited page adds that no page answers to, as a fresh preparation of the new text
        // makes them (issue #2443); or `PageNames` when the new page could change another page
        // or takes its title from another file.
        let new_pages = |edited: &crate::garden::GardenDocument,
                         route: &str,
                         own_keys: &[String],
                         fresh: &[&str]|
         -> Result<
            (crate::page_names::PageNameIndex<String>, Vec<String>),
            PrepareAgain,
        > {
            let written = written_names.get_or_init(|| {
                let mut written: BTreeMap<String, Vec<&Path>> = BTreeMap::new();
                for document in &garden.documents {
                    let mut add = |key: String| {
                        let paths = written.entry(key).or_default();
                        if paths.last() != Some(&document.relative_path.as_path()) {
                            paths.push(&document.relative_path);
                        }
                    };
                    crate::title_spellings::for_each_written_name(document, false, &mut |name| {
                        add(page_key(name));
                    });
                    crate::title_spellings::for_each_property_key(document, &mut |key| {
                        if let Some(name) = settings.property_key_page(key) {
                            add(page_key(&name));
                        }
                    });
                    if document.kind == crate::garden::DocumentKind::Journal
                        && let Ok(identity) =
                            crate::journals::journal_identity(document, &journal_formats)
                    {
                        add(lookup_key(&journal_formats.title.format(identity.date)));
                    }
                }
                written
            });
            let mut keys = BTreeSet::new();
            for name in fresh {
                let key = page_key(name);
                // The garden makes no page for a name a withheld page answers to. Another file
                // that writes the name, or is its journal, may spell the new page's title.
                if garden_names.contains(&crate::page_names::reference_key(name))
                    || written
                        .get(&key)
                        .is_some_and(|paths| paths.iter().any(|path| *path != edited.relative_path))
                {
                    return Err(PrepareAgain::PageNames);
                }
                // A page under the page's own title or an alias joins the page's hierarchy,
                // which shows the pages under an alias when none is under the title.
                let key = lookup_key(name);
                if own_keys.iter().any(|own| {
                    key.strip_prefix(own.as_str())
                        .is_some_and(|rest| rest.starts_with('/'))
                }) {
                    return Err(PrepareAgain::PageNames);
                }
                keys.insert(key);
            }
            // The page's own text spells each new page's title, as preparation does.
            let found = crate::reference_only::find(
                &[edited],
                &[edited],
                &crate::first_load::FirstLoad::default(),
                &|name| !keys.contains(&page_key(name)),
                &journal_formats,
                &settings.hidden_properties,
                &|key| settings.property_key_page(key),
            );
            // A name written only in hidden property values makes no page.
            if found.len() != keys.len() {
                return Err(PrepareAgain::PageNames);
            }
            let taken = taken_routes.get_or_init(|| {
                crate::publication::TakenRoutes::new(
                    pages
                        .keys()
                        .copied()
                        .chain(namespace_pages.keys().copied())
                        .chain(reference_only.keys().map(String::as_str)),
                )
            });
            let mut placed = crate::publication::TakenRoutes::default();
            let (mut index, earlier) = match live_names.take() {
                Some((page, index, titles)) if page == route => (index, titles),
                _ => (names.clone(), Vec::new()),
            };
            for title in &earlier {
                index.remove_generated(title);
            }
            let mut titles = Vec::with_capacity(found.len());
            for name in found {
                let new_route = taken
                    .place(&name.title, options.page_urls, &mut placed)
                    .ok_or(PrepareAgain::PageNames)?;
                index.insert_generated(
                    new_route,
                    &name.title,
                    crate::page_names::Generated::Reference,
                    name.journal,
                );
                titles.push(name.title);
            }
            Ok((index, titles))
        };
        // Render a prepared page from new text, or say why the garden must be prepared again.
        // Each check guards a part of the page that preparation computed from the old text;
        // a new input to `page_body` that depends on the page's text needs a check here.
        // With `new_route`, also draw the page with no file the new text gives that route.
        // With `unsaved_page`, the title and route of a page whose file isn't saved yet, draw
        // that page from the text as though its file had held nothing before.
        let render_edited = |source: &Path,
                             text: &str,
                             unsaved: &[(&Path, &str)],
                             new_route: Option<&str>,
                             unsaved_page: Option<(&str, &str)>|
         -> Result<EditedPage, PrepareAgain> {
            let blank;
            let (route, title, old) = match (page_sources.get(source), unsaved_page) {
                (Some(route), None) => {
                    let (title, old) = pages[*route];
                    (*route, title, old)
                }
                (None, Some((title, route)))
                    if !pages.contains_key(route)
                        && !namespace_pages.contains_key(route)
                        && !reference_only.contains_key(route) =>
                {
                    let kind = if parse_journal_reference(title, &journal_formats).is_some() {
                        crate::garden::DocumentKind::Journal
                    } else {
                        crate::garden::DocumentKind::Page
                    };
                    blank = crate::garden::GardenDocument {
                        relative_path: source.to_owned(),
                        kind,
                        source: String::new(),
                        parsed: crate::garden::parse_document(""),
                        title_spellings: BTreeMap::new(),
                    };
                    (route, title, &blank)
                }
                _ => return Err(PrepareAgain::NotPrepared),
            };
            // Logseq reads no page from a file that holds only whitespace.
            if text.trim().is_empty() {
                return Err(PrepareAgain::NotPrepared);
            }
            // A build plugin that is not first-party reads every page.
            if external_build_plugins {
                return Err(PrepareAgain::Plugins);
            }
            let edited = crate::garden::GardenDocument {
                relative_path: old.relative_path.clone(),
                kind: old.kind,
                source: text.to_owned(),
                parsed: crate::garden::parse_document(text),
                title_spellings: old.title_spellings.clone(),
            };
            if crate::query::leading_properties(old) != crate::query::leading_properties(&edited)
                || crate::publication::has_private_properties(&old.parsed.blocks)
                    != crate::publication::has_private_properties(&edited.parsed.blocks)
            {
                return Err(PrepareAgain::PageProperties);
            }
            let block_ids = |blocks: &[crate::ast::Block]| {
                let mut ids: Vec<String> = crate::transclusion::page_targets(blocks)
                    .into_iter()
                    .map(|(id, _, _)| id.to_lowercase())
                    .collect();
                ids.sort();
                ids
            };
            let old_ids = block_ids(&old.parsed.blocks);
            let new_ids = block_ids(&edited.parsed.blocks);
            if old.source.contains("id::")
                && block_ids(&crate::garden::parse_document(&old.source).blocks) != old_ids
            {
                return Err(PrepareAgain::BlockIds);
            }
            // Logseq keeps an id that two blocks give on the first it reads.
            if new_ids.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(PrepareAgain::BlockIds);
            }
            // A new id that another file already holds stays on the file Logseq reads first,
            // and one that another file refers to changes that file's page. An id is random,
            // so any mention of it in another file counts.
            if new_ids != old_ids {
                let mentions = mentions.get_or_init(|| {
                    let mut mentions: BTreeMap<String, Vec<&Path>> = BTreeMap::new();
                    for document in &garden.documents {
                        for id in crate::transclusion::uuids_in(&document.source) {
                            let paths = mentions.entry(id).or_default();
                            if paths.last() != Some(&document.relative_path.as_path()) {
                                paths.push(&document.relative_path);
                            }
                        }
                    }
                    mentions
                });
                for id in new_ids
                    .iter()
                    .filter(|id| old_ids.binary_search(id).is_err())
                {
                    if mentions
                        .get(id)
                        .is_some_and(|paths| paths.iter().any(|path| *path != old.relative_path))
                    {
                        return Err(PrepareAgain::BlockIds);
                    }
                }
            }
            let transclusions = transclusions.get_or_init(|| {
                Transclusions::find(
                    pages
                        .iter()
                        .map(|(route, (_, document))| (*route, *document)),
                    &|id| targets.get(id).map(|target| target.page.clone()),
                    &|name| reference_index.resolve(&names, name),
                )
            });
            // A block reference shows the block's first line, so it matters only when the
            // edit changes a referenced block; an embed shows whole blocks.
            let contents = |document: &crate::garden::GardenDocument| {
                crate::transclusion::page_targets(&document.parsed.blocks)
                    .into_iter()
                    .map(|(id, start, _)| (id, own_lines(&document.source, start).to_owned()))
                    .collect::<Vec<_>>()
            };
            match transclusions.shows(route, &reference_index.listed_pages(route)) {
                Some(true) => return Err(PrepareAgain::Transcluded),
                Some(false) if contents(old) != contents(&edited) => {
                    return Err(PrepareAgain::Transcluded);
                }
                _ => {}
            }
            let written = |document: &crate::garden::GardenDocument| {
                let mut written = BTreeSet::new();
                crate::title_spellings::for_each_written_name(document, false, &mut |name| {
                    written.insert(name.to_owned());
                });
                crate::title_spellings::for_each_property_key(document, &mut |key| {
                    written.extend(settings.property_key_page(key));
                });
                written
            };
            let (old_names, new_names) = (written(old), written(&edited));
            let edited_at = garden
                .first_load
                .position(&crate::first_load::slash_path(source));
            let read_after_in_batch = |document: &crate::garden::GardenDocument| {
                let at = garden
                    .first_load
                    .position(&crate::first_load::slash_path(&document.relative_path));
                at.0 == edited_at.0 && at.1 < edited_at.1
            };
            // When the page names itself in another spelling, the order of its blocks can
            // decide how its title is spelled, so the loader's spelling pass runs on both.
            let own_key = lookup_key(title);
            // A page that isn't saved yet has no name in the prepared index, so a link to
            // itself would draw as a link to a new page.
            if unsaved_page.is_some() && new_names.iter().any(|name| page_key(name) == own_key) {
                return Err(PrepareAgain::PageNames);
            }
            if old_names
                .iter()
                .chain(&new_names)
                .any(|name| lookup_key(name) == own_key)
            {
                let spelled = |document: &crate::garden::GardenDocument| {
                    let mut alone = [crate::garden::GardenDocument {
                        relative_path: document.relative_path.clone(),
                        kind: document.kind,
                        source: document.source.clone(),
                        parsed: document.parsed.clone(),
                        title_spellings: BTreeMap::new(),
                    }];
                    crate::title_spellings::spell_titles_as_logseq(
                        &mut alone,
                        &crate::first_load::FirstLoad::default(),
                    );
                    let [alone] = alone;
                    alone.title_spellings
                };
                if spelled(old) != spelled(&edited) {
                    return Err(PrepareAgain::PageNames);
                }
            }
            if flashcards.is_some()
                && (old_names
                    .iter()
                    .chain(&new_names)
                    .any(|name| crate::cards::is_card_name(name))
                    || crate::cards::deck_arguments_in(text).len()
                        + crate::cards::deck_arguments_in(&old.source).len()
                        > 0)
            {
                return Err(PrepareAgain::Flashcards);
            }
            // Names the new text adds that no page answers to, which a fresh preparation
            // makes pages with no file for.
            let mut fresh: Vec<&str> = Vec::new();
            for name in old_names.symmetric_difference(&new_names) {
                if crate::graph::uuid_or_asset(name) {
                    continue;
                }
                match reference_index.resolve(&names, name) {
                    // In Logseq's first load, a file read after a page's own file in its batch
                    // spells the page's title, so a name in another spelling may respell it.
                    // A name for a page whose title is already respelled may undo that.
                    Some(target)
                        if pages.get(target.as_str()).is_some_and(|(title, document)| {
                            lookup_key(name) == lookup_key(title)
                                && (!document.title_spellings.is_empty()
                                    || name != title && read_after_in_batch(document))
                        }) =>
                    {
                        return Err(PrepareAgain::PageNames);
                    }
                    Some(target)
                        if target != route
                            && (pages.contains_key(target.as_str())
                                || namespace_pages.contains_key(target.as_str())) => {}
                    // A page with no file that other pages name keeps its title when the
                    // new text spells it the same way in every place.
                    Some(target)
                        if target != route
                            && !old_names.contains(name)
                            && reference_only.get(target.as_str()).is_some_and(|page| {
                                new_names.iter().all(|other| {
                                    other == &page.title
                                        || crate::page_names::reference_key(other)
                                            != crate::page_names::reference_key(name)
                                })
                            }) => {}
                    None if !old_names.contains(name) => fresh.push(name),
                    _ => return Err(PrepareAgain::PageNames),
                }
            }
            let with_new = if fresh.is_empty() {
                None
            } else {
                {
                    let mut own_keys = crate::page_names::page_aliases(&edited, title);
                    own_keys.push(own_key.clone());
                    Some(new_pages(&edited, route, &own_keys, &fresh)?)
                }
            };
            // A render for a new page stops here when the text gives no new page that route.
            if let Some(wanted) = new_route
                && !with_new.as_ref().is_some_and(|(new_names, new_titles)| {
                    new_names.generated().any(|(at, _, title)| {
                        at.as_str() == wanted && new_titles.iter().any(|new| new == title)
                    })
                })
            {
                return Err(PrepareAgain::NotPrepared);
            }
            let names = with_new.as_ref().map_or(&names, |(names, _)| names);
            let lower = text.to_lowercase();
            let view = properties::view(
                &edited,
                route,
                names,
                &alias_groups,
                &garden_names,
                &routes,
                &reference_config,
            );
            // Each first-party build step runs on the edited page alone, reading other pages
            // through a lookup, and gives the page its metadata and anchors.
            let page_alone = [(title.to_owned(), route.to_owned(), &edited)];
            let document = |wanted: &str| {
                if wanted == route {
                    Some(&edited)
                } else {
                    pages.get(wanted).map(|(_, document)| *document)
                }
            };
            let resolve_plugin = |name: &str| match names.candidates(name) {
                [route] => format!("route:{route}"),
                _ => format!("name:{}", lookup_key(name)),
            };
            let asset_url = |source: &Path, url: &str| assets::published_route(&root, source, url);
            let page_id = lookup_key(title);
            let mut plugin_metadata = BTreeMap::new();
            let mut plugin_anchors = BTreeSet::new();
            for manifest in &plugin_manifests {
                let Some(crate::plugins::BuildStep::InProcess(plugin)) = manifest.build else {
                    continue;
                };
                let step = plugin.build_step(&crate::first_party::FirstPartyInputs {
                    pages: &page_alone,
                    document: &document,
                    names,
                    routes: &routes,
                    hidden_properties: &reference_config.hidden_properties,
                    resolve: &resolve_plugin,
                    asset_url: &asset_url,
                });
                plugin_anchors.extend(step.anchors.get(route).into_iter().flatten().copied());
                let Some((_, values)) = step.metadata.into_iter().find(|(id, _)| *id == page_id)
                else {
                    continue;
                };
                // Preparation checks each entry with the page's plugin properties against the
                // limit, and a save reports an entry over it.
                let mut whole: serde_json::Map<String, serde_json::Value> = manifest
                    .page_values(
                        view.visible
                            .iter()
                            .map(|(name, text)| (name.as_str(), text.as_str())),
                    )
                    .into_iter()
                    .map(|(name, text)| (name, serde_json::Value::String(text)))
                    .collect();
                whole.extend(values.clone());
                let size = serde_json::to_string(&whole).map_or(usize::MAX, |json| json.len());
                if manifest.module.is_none() || size > crate::contributions::METADATA_LIMIT {
                    return Err(PrepareAgain::Plugins);
                }
                plugin_metadata.insert(manifest.id.clone(), values);
            }
            let source_anchors = references::References::document_source_anchors(
                names,
                route,
                &edited,
                reference_config.properties.then_some(&view.targets),
                &settings,
            );
            // References and embeds show the blocks of other pages from their unsaved text.
            // An unsaved page matters to references only when it holds ids, and to page
            // embeds whenever the page embeds.
            let embeds = lower.contains("{{embed");
            let others: Vec<(
                &str,
                &str,
                &crate::garden::GardenDocument,
                crate::garden::GardenDocument,
            )> = if embeds || text.contains("((") {
                unsaved
                    .iter()
                    .filter_map(|(path, other)| {
                        let other_route = *page_sources.get(path)?;
                        let (other_title, prepared) = pages[other_route];
                        if other_route == route
                            || *other == prepared.source
                            || other.trim().is_empty()
                            || !embeds
                                && !other.contains("id::")
                                && !prepared.source.contains("id::")
                        {
                            return None;
                        }
                        Some((
                            other_route,
                            other_title,
                            prepared,
                            crate::garden::GardenDocument {
                                relative_path: prepared.relative_path.clone(),
                                kind: prepared.kind,
                                source: (*other).to_owned(),
                                parsed: crate::garden::parse_document(other),
                                title_spellings: prepared.title_spellings.clone(),
                            },
                        ))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let moved;
            let page_targets = if old_ids.is_empty() && new_ids.is_empty() && others.is_empty() {
                &targets
            } else {
                let mut copy = targets.clone();
                copy.replace_page(&route.to_owned(), &old.parsed.blocks, &edited.parsed.blocks);
                for (other_route, _, prepared, document) in &others {
                    copy.replace_page(
                        &(*other_route).to_owned(),
                        &prepared.parsed.blocks,
                        &document.parsed.blocks,
                    );
                }
                moved = copy;
                &moved
            };
            let replaced;
            let documents = if embeds {
                let mut copy = selected_documents.clone();
                copy.insert(
                    route.to_owned(),
                    crate::transclusion::EmbedPage {
                        title,
                        document: &edited,
                    },
                );
                for (other_route, other_title, _, document) in &others {
                    copy.insert(
                        (*other_route).to_owned(),
                        crate::transclusion::EmbedPage {
                            title: other_title,
                            document,
                        },
                    );
                }
                replaced = copy;
                &replaced
            } else {
                &selected_documents
            };
            let search_anchors = options.search.as_ref().map(|search| {
                search::Search::page_anchors((title, route, &edited), names, page_targets, search)
            });
            // A query's results depend on the whole garden, so the page's own queries run
            // against the references with this page's new text in place of its file's.
            let mut live_refs = None;
            let live_queries;
            let live_boxes;
            let shows_queries = lower.contains("{{query")
                || lower.contains("#+begin_query")
                || journal_dates.get(route) == Some(&build_date) && !default_queries.is_empty();
            // The garden's index has no blocks for a page that isn't saved yet to run a query
            // against.
            if shows_queries && unsaved_page.is_some() {
                return Err(PrepareAgain::Queries);
            }
            // Another page's references copy a listed block of this page with its children,
            // and a query there loads the fragment files this page's own boxes write. A live
            // render would write new results into those files, so it waits for a save.
            if shows_queries {
                let index = reference_index.index();
                let page_blocks = index.blocks_of(&route.to_owned());
                let copied_query =
                    index
                        .listed_elsewhere(&route.to_owned())
                        .into_iter()
                        .any(|id| {
                            let block = index.block(id);
                            let Some(start) = block.anchor else {
                                return false;
                            };
                            let end = page_blocks[id.block + 1..]
                                .iter()
                                .map(|&next| index.block(next))
                                .find(|next| next.level <= block.level)
                                .and_then(|next| next.anchor)
                                .unwrap_or(old.source.len());
                            let lines = old
                                .source
                                .get(start..end)
                                .unwrap_or_default()
                                .to_lowercase();
                            lines.contains("{{query") || lines.contains("#+begin_query")
                        });
                if copied_query {
                    return Err(PrepareAgain::Queries);
                }
            }
            // A query names pages as the new text does, new pages included.
            let live_resolve = |name: &str| reference_index.resolve(names, name);
            let mut queried: Option<&queries::Queries<'_, '_>> = None;
            let boxes = if shows_queries {
                // Copying the garden's index takes longer than a keystroke's render, so the
                // copy stays for the next render of the same page.
                let index = match live_index.take() {
                    Some((page, index)) if page == route => index,
                    _ => reference_index.index().clone(),
                };
                let refs: &references::References<'_> = live_refs
                    .insert(reference_index.with_page(index, route, &edited, names, &settings));
                live_queries = queries::Queries::new(
                    refs,
                    &live_resolve,
                    &journal_formats,
                    build_date,
                    references::Context {
                        config: &reference_config,
                        names,
                        targets: page_targets,
                        documents,
                        boxes: None,
                        results: None,
                    },
                    &git_dates,
                );
                live_boxes = PageBoxes {
                    queries: &live_queries,
                    flashcards: flashcards.as_ref(),
                };
                live_queries.render_decks_in_results(&live_boxes);
                queried = Some(&live_queries);
                Some(&live_boxes as &dyn PageQueries)
            } else {
                None
            };
            let parts = EditedParts {
                names,
                properties: &view,
                targets: page_targets,
                documents,
                source_anchors,
                plugin_anchors,
                boxes,
            };
            let mut copied = BTreeMap::new();
            let mut asset = |source: &Path, url: &str| copy_asset(&root, &mut copied, source, url);
            let page = page_body(
                title,
                route,
                &edited,
                search_anchors.as_ref(),
                Some(&parts),
                &mut asset,
            );
            let html = html_document(title, &page.body, stylesheet_route, &shell, route, false);
            // A query or deck in a reference section sits in one of the page's files.
            let holds = |marker: &str| {
                html.contains(marker) || page.files.iter().any(|(_, file)| file.contains(marker))
            };
            // The prepared results of a query that a reference section copies, or that an
            // embed shows from another page, came from the old text; and a box of another
            // page would number its fragment files apart from that page's own.
            let other_queries = match boxes {
                Some(boxes) => boxes.pages_shown().iter().any(|page| page != route),
                None => holds(queries::MARKER),
            };
            let listed_pages = queried.is_some_and(|queries| queries.listed_pages());
            if let Some(refs) = live_refs.take() {
                live_index.set(Some((route.to_owned(), refs.into_index())));
            }
            if page.sections_show_queries || other_queries {
                return Err(PrepareAgain::Queries);
            }
            // A query that lists pages may list a new page, which the reference index lacks.
            if with_new.is_some() && listed_pages {
                return Err(PrepareAgain::PageNames);
            }
            if holds(flashcards::MARKER) {
                return Err(PrepareAgain::Flashcards);
            }
            // The page with no file at `new_route`, drawn as preparation draws one, with the
            // references as they stand with the new text (issue #2452). Only this page names
            // it, or the render would have waited, so its references come from this text.
            let new_page = match (new_route, &with_new) {
                (Some(wanted), Some((new_names, new_titles))) => {
                    let Some(new_title) = new_names
                        .generated()
                        .find(|(at, _, title)| {
                            at.as_str() == wanted && new_titles.iter().any(|new| new == title)
                        })
                        .map(|(_, _, title)| title.to_owned())
                    else {
                        return Err(PrepareAgain::NotPrepared);
                    };
                    // A block of the new text listed in the references would show a query or
                    // deck with the results of the old text.
                    if lower.contains("{{query")
                        || lower.contains("#+begin_query")
                        || lower.contains("{{cards")
                    {
                        return Err(PrepareAgain::Queries);
                    }
                    let page = crate::reference_only::ReferenceOnlyPage {
                        journal: parse_journal_reference(&new_title, &journal_formats),
                        title: new_title,
                        route: wanted.to_owned(),
                        source: edited.relative_path.clone(),
                    };
                    let added = || {
                        new_names
                            .generated()
                            .filter(|(_, _, title)| new_titles.iter().any(|new| new == title))
                            .map(|(at, _, title)| (at.as_str(), title))
                    };
                    // A new namespace name joins the hierarchy, which is built again with the
                    // new pages; a name with no `/` has none, as no page sits under a new one.
                    let with_new_rows;
                    let page_hierarchy = if new_titles.iter().any(|title| title.contains('/')) {
                        let mut linked = reference_only.clone();
                        for (at, title) in added() {
                            linked.insert(
                                at.to_owned(),
                                crate::reference_only::ReferenceOnlyPage {
                                    title: title.to_owned(),
                                    route: at.to_owned(),
                                    journal: parse_journal_reference(title, &journal_formats),
                                    source: edited.relative_path.clone(),
                                },
                            );
                        }
                        with_new_rows = hierarchy::Hierarchy::new(
                            &routes,
                            &withheld_titles,
                            &generated,
                            &alias_spellings,
                            &linked,
                            settings.hierarchy_rows,
                        );
                        &with_new_rows
                    } else {
                        &hierarchy
                    };
                    let refs = reference_index
                        .with_page(
                            reference_index.index().clone(),
                            route,
                            &edited,
                            new_names,
                            &settings,
                        )
                        .with_new_pages(added(), wanted);
                    let mut asset =
                        |source: &Path, url: &str| copy_asset(&root, &mut copied, source, url);
                    let (body, files) = reference_body_with(
                        &page,
                        &refs,
                        new_names,
                        page_targets,
                        documents,
                        page_hierarchy,
                        &mut asset,
                    );
                    let html =
                        html_document(&page.title, &body, stylesheet_route, &shell, wanted, false);
                    Some((
                        page.title.clone(),
                        finish_as(wanted, html, None, true),
                        files,
                    ))
                }
                (Some(_), None) => return Err(PrepareAgain::NotPrepared),
                (None, _) => None,
            };
            if let Some((index, titles)) = with_new {
                live_names.set(Some((route.to_owned(), index, titles)));
            }
            Ok(EditedPage {
                html: finish_as(
                    route,
                    html,
                    Some((&view.visible, &plugin_metadata)),
                    unsaved_page.is_some(),
                ),
                files: page.files,
                copied,
                new_page,
            })
        };
        let mut render_route = |ask: Ask<'_>| -> Reply {
            let route = match ask {
                Ask::Route(route) => route,
                Ask::NewPage(source, text, unsaved, wanted) => {
                    let page = render_edited(source, text, unsaved, Some(wanted), None).ok();
                    return Reply::NewPage(page.and_then(|page| {
                        let (title, html, new_files) = page.new_page?;
                        files.extend(page.files.into_iter().map(stored));
                        files.extend(new_files.into_iter().map(stored));
                        files.extend(
                            page.copied
                                .into_iter()
                                .map(|(route, (_, contents))| (route, contents)),
                        );
                        Some((title, html.into_bytes()))
                    }));
                }
                Ask::EmptyPage(title) => {
                    if title.trim().is_empty() {
                        return Reply::EmptyPage(None);
                    }
                    let journal = parse_journal_reference(title, &journal_formats);
                    return Reply::EmptyPage((|| {
                        let taken = taken_routes.get_or_init(|| {
                            crate::publication::TakenRoutes::new(
                                pages
                                    .keys()
                                    .copied()
                                    .chain(namespace_pages.keys().copied())
                                    .chain(reference_only.keys().map(String::as_str)),
                            )
                        });
                        let route = taken.place(
                            title,
                            options.page_urls,
                            &mut crate::publication::TakenRoutes::default(),
                        )?;
                        let page = crate::reference_only::ReferenceOnlyPage {
                            title: title.to_owned(),
                            route: route.clone(),
                            journal,
                            source: PathBuf::new(),
                        };
                        let mut copied = BTreeMap::new();
                        let mut asset =
                            |source: &Path, url: &str| copy_asset(&root, &mut copied, source, url);
                        let (body, page_files) = reference_body(&page, &mut asset);
                        // One empty block, drawn as a file holding `-` draws it, to click into.
                        let body = format!(
                            "<ul class=\"outline\"><li><span id=\"source-block-0\"></span>{}</li></ul>{body}",
                            render::BULLET
                        );
                        let html =
                            html_document(title, &body, stylesheet_route, &shell, &route, false);
                        let html = finish_as(&route, html, None, true);
                        files.extend(page_files.into_iter().map(stored));
                        files.insert(route.clone(), html.into_bytes());
                        Some(route)
                    })());
                }
                Ask::Unsaved(page) => {
                    let rendered = render_edited(
                        page.source,
                        page.text,
                        page.unsaved,
                        None,
                        Some((page.title, page.route)),
                    );
                    return Reply::Text(rendered.map(|page| {
                        files.extend(page.files.into_iter().map(stored));
                        files.extend(
                            page.copied
                                .into_iter()
                                .map(|(route, (_, contents))| (route, contents)),
                        );
                        page.html.into_bytes()
                    }));
                }
                Ask::Text(source, text, unsaved) => {
                    return Reply::Text(render_edited(source, text, unsaved, None, None).map(
                        |page| {
                            files.extend(page.files.into_iter().map(stored));
                            files.extend(
                                page.copied
                                    .into_iter()
                                    .map(|(route, (_, contents))| (route, contents)),
                            );
                            page.html.into_bytes()
                        },
                    ));
                }
            };
            Reply::Route((|| -> Option<Answer> {
                if let Some(bytes) = files.get(route) {
                    return Some(Answer::Ready(bytes.clone()));
                }
                if route.starts_with("lsg-search-")
                    && let Some(search) = search.take()
                {
                    search_files = Some(graph::Slot::fill(move || {
                        search.preview_artifacts(readable)
                    }));
                }
                if route.starts_with("lsg-search-")
                    && let Some(slot) = &search_files
                {
                    if let Some(text) = slot.try_with(|built| built.get(route).cloned()) {
                        return text.map(|text| Answer::Ready(text.into_bytes()));
                    }
                    let (slot, route) = (slot.clone(), route.to_owned());
                    return Some(Answer::Later(Box::new(move || {
                        slot.wait_with(|built| {
                            built.get(&route).map(|text| text.clone().into_bytes())
                        })
                    })));
                }
                let mut copied = BTreeMap::new();
                let mut asset =
                    |source: &Path, url: &str| copy_asset(&root, &mut copied, source, url);
                let mut page_files = Vec::new();
                let home = homepage_route
                    .as_deref()
                    .filter(|_| route == "index.html")
                    .and_then(|home| Some((home, *pages.get(home)?)));
                let html = if let Some((home, (title, document))) = home {
                    let page = page_body(
                        title,
                        home,
                        document,
                        search_anchors.get(home),
                        None,
                        &mut asset,
                    );
                    page_files = page.files;
                    html_document(title, &page.body, stylesheet_route, &shell, home, true)
                } else if let Some(&(title, document)) = pages.get(route) {
                    let page = page_body(
                        title,
                        route,
                        document,
                        search_anchors.get(route),
                        None,
                        &mut asset,
                    );
                    page_files = page.files;
                    html_document(title, &page.body, stylesheet_route, &shell, route, false)
                } else if let Some(node) = namespace_pages.get(route) {
                    let (body, files) = namespace_body(node, &mut asset);
                    page_files = files;
                    html_document(&node.title, &body, stylesheet_route, &shell, route, false)
                } else if let Some(page) = reference_only.get(route) {
                    let (body, files) = reference_body(page, &mut asset);
                    page_files = files;
                    html_document(&page.title, &body, stylesheet_route, &shell, route, false)
                } else if let Some(batch) = feed.batch(route) {
                    // Only this feed page's journals are rendered.
                    let mut bodies = BTreeMap::new();
                    for journal in batch {
                        let count = reference_index.page_count(journal);
                        if let Some(&(title, document)) = pages.get(journal.as_str()) {
                            let page = page_body(title, journal, document, None, None, &mut asset);
                            page_files.extend(page.files);
                            bodies.insert(journal.clone(), (title.to_owned(), page.top, count));
                        } else if let Some(page) = reference_only.get(journal) {
                            bodies.insert(
                                journal.clone(),
                                (page.title.clone(), String::new(), count),
                            );
                        }
                    }
                    let (_, body) = feed
                        .render(&bodies)
                        .into_iter()
                        .find(|(batch, _)| batch == route)?;
                    html_page(
                        "Journals",
                        &body,
                        stylesheet_route,
                        &shell,
                        route,
                        route == "index.html",
                        journals::HEAD,
                    )
                } else if route == graph::PAGE_ROUTE
                    || route == graph::DEFAULT_DATA
                    || route == graph::JOURNALS_DATA
                    || route
                        .strip_prefix(graph::NEIGHBOURHOODS)
                        .is_some_and(|rest| rest.starts_with('/'))
                {
                    let journals = *graph_journals.get_or_insert_with(|| {
                        let pending = start_graph();
                        let journals = pending.journals;
                        graph_pending = Some(pending);
                        journals
                    });
                    if route == graph::PAGE_ROUTE {
                        html_page(
                            "Graph",
                            &graph::main(index_route, settings.graph, settings.forces, journals),
                            stylesheet_route,
                            &shell,
                            route,
                            false,
                            &graph::head(),
                        )
                    } else {
                        // A graph file still being computed is answered later, so that every
                        // other page answers meanwhile; each file is computed once.
                        let pending = graph_pending.as_ref()?;
                        if route.starts_with(graph::NEIGHBOURHOODS) {
                            if neighbourhoods {
                                return None;
                            }
                            let slot = pending.neighbourhoods.clone();
                            if let Some(done) = slot.try_with(Clone::clone) {
                                files.extend(done.into_iter().map(stored));
                                neighbourhoods = true;
                                return files.get(route).cloned().map(Answer::Ready);
                            }
                            let route = route.to_owned();
                            return Some(Answer::Later(Box::new(move || {
                                slot.wait_with(|done| {
                                    let (route, text) = done.iter().find(|(r, _)| *r == route)?;
                                    Some(stored((route.clone(), text.clone())).1)
                                })
                            })));
                        }
                        let slot = pending
                            .layouts
                            .iter()
                            .find(|(layout, _)| *layout == route)
                            .map(|(_, slot)| slot.clone())?;
                        if let Some(bytes) = slot.try_with(Clone::clone) {
                            files.insert(route.to_owned(), bytes.clone());
                            return Some(Answer::Ready(bytes));
                        }
                        return Some(Answer::Later(Box::new(move || {
                            Some(slot.wait_with(Clone::clone))
                        })));
                    }
                } else if !listed
                    && (route == all_pages::LIST_ROUTE
                        || route == index_route
                        || all_pages::is_later_screen(route))
                {
                    // All pages needs every page's dates, so it waits for the git history once.
                    listed = true;
                    let (dates, _) = git_dates.get();
                    let list = all_pages_list(dates.as_ref());
                    for (screen, main) in all_pages::screens(&list, index_route) {
                        let html = html_page(
                            "All pages",
                            &main,
                            stylesheet_route,
                            &shell,
                            &screen,
                            screen == index_route && !has_homepage,
                            &all_pages::head(),
                        );
                        let html = finish(&screen, html, None);
                        files.insert(screen, html.into_bytes());
                    }
                    files.insert(
                        all_pages::LIST_ROUTE.to_owned(),
                        all_pages::list_json(&list).into_bytes(),
                    );
                    return files.get(route).cloned().map(Answer::Ready);
                } else {
                    return None;
                };
                let html = finish(route, html, None);
                files.extend(page_files.into_iter().map(stored));
                files.extend(
                    copied
                        .into_iter()
                        .map(|(route, (_, contents))| (route, contents)),
                );
                Some(Answer::Ready(html.into_bytes()))
            })())
        };
        stopwatch.lap("render");
        report.pages = pages.len();
        report.timings = stopwatch.finish();
        serve(&mut PreviewSite {
            sources,
            fileless,
            home: homepage_route.clone(),
            notices,
            report: &report,
            render: &mut render_route,
        });
        return Ok(report);
    }
    let mut page_diagnostics = page_diagnostics::PageDiagnostics::new(
        selected
            .iter()
            .map(|(_, _, document)| document.relative_path.as_path()),
    );
    for (title, route, document) in selected {
        let page = page_body(
            &title,
            &route,
            document,
            search
                .as_ref()
                .and_then(|search| search.anchors.get(&route)),
            None,
            &mut asset,
        );
        documents.extend(page.files);
        if let Some(search) = &mut search {
            search.admit(&route, &page.source_anchors);
        }
        for message in page.diagnostics {
            page_diagnostics.push(&document.relative_path, message);
        }
        let is_journal = journal_dates.contains_key(&route);
        if feed.lists(&route) {
            feed_bodies.insert(
                route.clone(),
                (title.clone(), page.top, reference_index.page_count(&route)),
            );
        }
        let body = page.body;
        let id = Some(lookup_key(&title));
        if homepage_route.as_ref() == Some(&route) {
            site_pages.push(plugins::SitePage {
                id: id.clone(),
                title: title.clone(),
                url: "index.html".to_owned(),
                kind: "home",
                properties: Some(route.clone()),
            });
            homepage_document = Some(html_document(
                &title,
                &body,
                stylesheet_route,
                &shell,
                &route,
                true,
            ));
        }
        site_pages.push(plugins::SitePage {
            id,
            title: title.clone(),
            url: route.clone(),
            kind: if is_journal { "journal" } else { "page" },
            properties: Some(route.clone()),
        });
        documents.insert(
            route.clone(),
            html_document(&title, &body, stylesheet_route, &shell, &route, false),
        );
        if is_journal {
            report.journals += 1;
        } else {
            report.pages += 1;
        }
    }
    report.diagnostics.extend(page_diagnostics.finish());
    for node in &entries {
        if !documents.contains_key(&node.route) {
            let (body, files) = namespace_body(node, &mut asset);
            documents.extend(files);
            site_pages.push(plugins::SitePage {
                id: Some(lookup_key(&node.title)),
                title: node.title.clone(),
                url: node.route.clone(),
                kind: "namespace",
                properties: None,
            });
            documents.insert(
                node.route.clone(),
                html_document(
                    &node.title,
                    &body,
                    stylesheet_route,
                    &shell,
                    &node.route,
                    false,
                ),
            );
        }
    }
    for page in reference_only.values() {
        let (body, files) = reference_body(page, &mut asset);
        documents.extend(files);
        if feed.lists(&page.route) {
            feed_bodies.insert(
                page.route.clone(),
                (
                    page.title.clone(),
                    String::new(),
                    reference_index.page_count(&page.route),
                ),
            );
        }
        site_pages.push(plugins::SitePage {
            id: Some(crate::page_names::reference_key(&page.title)),
            title: page.title.clone(),
            url: page.route.clone(),
            kind: if page.journal.is_some() {
                "journal"
            } else {
                "reference"
            },
            properties: None,
        });
        documents.insert(
            page.route.clone(),
            html_document(
                &page.title,
                &body,
                stylesheet_route,
                &shell,
                &page.route,
                false,
            ),
        );
        report.reference_only_pages += 1;
    }
    stopwatch.lap("render");
    let (dates, dates_diagnostic) = git_dates.get();
    stopwatch.lap("history");
    if let Some(message) = dates_diagnostic {
        report.diagnostics.push(SiteDiagnostic {
            source: ".".into(),
            message: message.clone(),
        });
    }
    let list = all_pages_list(dates.as_ref());
    for (route, main) in all_pages::screens(&list, index_route) {
        let home = route == index_route && !has_homepage;
        site_pages.push(plugins::SitePage {
            id: None,
            title: "All pages".to_owned(),
            url: route.clone(),
            kind: if route == "index.html" {
                "home"
            } else {
                "list"
            },
            properties: None,
        });
        let html = html_page(
            "All pages",
            &main,
            stylesheet_route,
            &shell,
            &route,
            home,
            &all_pages::head(),
        );
        documents.insert(route, html);
    }
    documents.insert(
        all_pages::LIST_ROUTE.to_owned(),
        all_pages::list_json(&list),
    );
    documents.insert(all_pages::SCRIPT_ROUTE.to_owned(), all_pages::script());
    documents.insert(
        all_pages::STYLES_ROUTE.to_owned(),
        all_pages::STYLES.to_owned(),
    );
    if let Some(document) = homepage_document {
        documents.insert("index.html".to_owned(), document);
    }
    let mut graph_files = graph_files.expect("publishing lays out the graph");
    let has_journals_graph = graph_files.journals;
    documents.insert(
        graph::PAGE_ROUTE.to_owned(),
        html_page(
            "Graph",
            &graph::main(
                index_route,
                settings.graph,
                settings.forces,
                has_journals_graph,
            ),
            stylesheet_route,
            &shell,
            graph::PAGE_ROUTE,
            false,
            &graph::head(),
        ),
    );
    documents.insert(
        graph::SCRIPT_ROUTE.to_owned(),
        graph::script(readable.then_some(&folders)),
    );
    documents.insert(graph::WORKER_ROUTE.to_owned(), graph::worker());
    documents.insert(graph::STYLES_ROUTE.to_owned(), graph::styles());
    let mut has_feed_page = false;
    for (route, body) in feed.render(&feed_bodies) {
        has_feed_page = true;
        let home = route == "index.html";
        site_pages.push(plugins::SitePage {
            id: None,
            title: "Journals".to_owned(),
            url: route.clone(),
            kind: if home { "home" } else { "list" },
            properties: None,
        });
        documents.insert(
            route.clone(),
            html_page(
                "Journals",
                &body,
                stylesheet_route,
                &shell,
                &route,
                home,
                journals::HEAD,
            ),
        );
    }
    if !feed.is_empty() {
        documents.insert(
            journals::SCRIPT_ROUTE.to_owned(),
            journals::SCRIPT.to_owned(),
        );
    }
    if has_feed_page {
        documents.insert(
            journals::STYLES_ROUTE.to_owned(),
            journals::STYLES.to_owned(),
        );
    }
    if documents
        .values()
        .any(|html| html.contains(dialogue::CONTROL_ATTRIBUTE))
    {
        documents.insert(
            dialogue::SCRIPT_ROUTE.to_owned(),
            dialogue::SCRIPT.to_owned(),
        );
    }
    if reference_config.properties {
        documents.insert(
            format!("lsg-properties-{}.mjs", digest(properties::SCRIPT)),
            properties::SCRIPT.to_owned(),
        );
    }
    if documents.values().any(|html| html.contains(media::MARKER)) {
        documents.insert(media::SCRIPT_ROUTE.to_owned(), media::SCRIPT.to_owned());
        documents.insert(media::STYLES_ROUTE.to_owned(), media::STYLES.to_owned());
    }
    if let Some(flashcards) = &flashcards {
        documents.extend(flashcards.files(&mut asset));
        for message in flashcards.take_diagnostics() {
            report.diagnostics.push(SiteDiagnostic {
                source: "flashcards".into(),
                message,
            });
        }
        let widget_head = format!(
            "<link rel=\"stylesheet\" href=\"{}\">",
            flashcards::WIDGET_STYLES_ROUTE
        );
        let mut has_widget = false;
        for (route, html) in &mut documents {
            if !html.contains(flashcards::MARKER) || route.starts_with("flashcards/") {
                continue;
            }
            if is_reference_section(route) {
                // The section's file carries the link, and `references.js` adds it to the
                // page when the section loads, so the page's own head stays the same
                // whichever blocks its sections list.
                html.insert_str(0, &widget_head);
                has_widget = true;
            } else if html.contains(QUERY_FRAGMENT) {
                // `lsg-queries.js` moves only the fragment's content into the page, so
                // the link goes there, for a deck in results that load later.
                *html = html.replacen(
                    QUERY_FRAGMENT,
                    &(QUERY_FRAGMENT.to_owned() + &widget_head),
                    1,
                );
                has_widget = true;
            } else if is_html(route) && !route.starts_with("_refs/") {
                *html = html.replacen("</head>", &(widget_head.clone() + "</head>"), 1);
                has_widget = true;
            }
        }
        if has_widget {
            documents.insert(
                flashcards::WIDGET_STYLES_ROUTE.to_owned(),
                flashcards::WIDGET_STYLES.to_owned(),
            );
        }
        documents.insert(flashcards::SCRIPT_ROUTE.to_owned(), flashcards::script());
        documents.insert(
            flashcards::STYLES_ROUTE.to_owned(),
            flashcards::STYLES.to_owned(),
        );
    }
    let query_head = queries::head();
    let mut has_queries = false;
    for (route, html) in &mut documents {
        if !html.contains(queries::MARKER) {
            continue;
        }
        if is_reference_section(route) {
            // As for a deck above: the section's file carries the query script and styles.
            html.insert_str(0, &query_head);
            has_queries = true;
        } else if is_html(route) && !route.starts_with("_refs/") {
            *html = html.replacen("</head>", &(query_head.clone() + "</head>"), 1);
            has_queries = true;
        }
    }
    if has_queries {
        documents.insert(queries::SCRIPT_ROUTE.to_owned(), queries::script());
        documents.insert(queries::STYLES_ROUTE.to_owned(), queries::STYLES.to_owned());
    }
    documents.insert(shell::SCRIPT_ROUTE.to_owned(), shell::script());
    for (route, contents) in shared_files() {
        documents.insert(route.to_owned(), contents);
    }
    if let (Some(install), Some(colours)) = (&install, &colours) {
        documents.insert(
            crate::install::MANIFEST_ROUTE.to_owned(),
            install.manifest(colours),
        );
        documents.insert(
            crate::install::SCRIPT_ROUTE.to_owned(),
            references::minify(include_str!("install.js")),
        );
    }
    documents.insert(
        outline::SCRIPT_ROUTE.to_owned(),
        if readable {
            readable::outline(outline::SCRIPT)
        } else {
            outline::SCRIPT.to_owned()
        },
    );
    documents.insert(shell::SIDEBAR_ROUTE.to_owned(), shell::sidebar_script());
    documents.insert(shell::SLIDES_ROUTE.to_owned(), shell::slides_script());
    documents.insert(
        shell::SIDEBAR_STYLES_ROUTE.to_owned(),
        shell::SIDEBAR_STYLES.to_owned(),
    );
    documents.insert(references::SCRIPT_ROUTE.to_owned(), references::script());
    stopwatch.lap("render");
    if let Some(search) = search {
        let artifacts = search.artifacts(readable);
        for (route, html) in &mut documents {
            if loads_search(route) {
                *html = html.replacen("</head>", &(SEARCH_LINK.to_owned() + "</head>"), 1);
            }
        }
        documents.extend(search_loader());
        documents.extend(artifacts);
    }
    stopwatch.lap("search");
    let neighbourhoods = graph_files.neighbourhoods();
    stopwatch.lap("graph");
    documents.extend(neighbourhoods);
    // The graph's layout data files are left out: they are still being computed, and they
    // follow from the pages and settings that the other files already reflect.
    if !contributions.rows.is_empty() {
        for (route, html) in &mut documents {
            if is_html(route) && !route.starts_with("_refs/") && html.contains(derived::MARKER) {
                *html = html.replacen("</head>", &(derived::head() + "</head>"), 1);
            }
        }
        documents.insert(derived::STYLES_ROUTE.to_owned(), derived::STYLES.to_owned());
    }
    if options.old_url_redirects {
        let listed = if readable {
            old_urls::check_listed(
                &listed_redirects,
                routes
                    .iter()
                    .map(|(route, title)| (title.as_str(), route.as_str()))
                    .chain(
                        generated
                            .values()
                            .map(|(title, route)| (title.as_str(), route.as_str())),
                    )
                    .chain(
                        reference_only
                            .values()
                            .map(|page| (page.title.as_str(), page.route.as_str())),
                    ),
            )
            .map_err(SiteError::Redirects)?
        } else {
            Vec::new()
        };
        let alias_files = if readable {
            old_urls::alias_redirects(
                alias_spellings
                    .values()
                    .flatten()
                    .map(|alias| (alias.as_str(), names.candidates(alias))),
                routes
                    .keys()
                    .chain(generated.values().map(|(_, route)| route))
                    .chain(reference_only.keys())
                    .map(String::as_str),
            )
        } else {
            Vec::new()
        };
        let redirects = old_urls::plan(
            routes
                .iter()
                .map(|(route, title)| (title.as_str(), route.as_str()))
                .chain(
                    generated
                        .values()
                        .map(|(title, route)| (title.as_str(), route.as_str())),
                ),
            earlier_titles
                .iter()
                .map(|(title, route)| (title.as_str(), route.as_str())),
            alias_keys
                .iter()
                .map(|alias| (alias.clone(), names.candidates(alias))),
            &listed,
            &alias_files,
            readable,
            index_route,
            graph::PAGE_ROUTE,
            |route| documents.contains_key(route),
        )?;
        if let Some(html) = documents.get_mut("index.html") {
            *html = html.replacen("</head>", &(redirects.script + "</head>"), 1);
        }
        documents.extend(redirects.files);
    }
    if readable {
        let script = readable::script();
        // Each page names its route as canonical; the home page, shown at `index.html` and
        // in its folder, names the site root.
        let page_routes: BTreeSet<&str> = routes
            .keys()
            .map(String::as_str)
            .chain(generated.values().map(|(_, route)| route.as_str()))
            .chain(reference_only.keys().map(String::as_str))
            .collect();
        for (route, html) in &mut documents {
            let canonical = if homepage_route.as_ref() == Some(route)
                || route == "index.html" && has_homepage
            {
                Some("./")
            } else {
                page_routes
                    .contains(route.as_str())
                    .then_some(route.as_str())
            };
            if is_readable(route) || route.ends_with(".html") && !route.contains('/') {
                *html = html.replacen(
                    "<meta charset=\"utf-8\">",
                    &format!(
                        "<meta charset=\"utf-8\">{}",
                        readable::head(route, canonical, &script)
                    ),
                    1,
                );
            }
        }
    }
    if offline.on() {
        documents.insert(
            crate::offline::SCRIPT_ROUTE.to_owned(),
            crate::offline::script(),
        );
    }
    // The worker names the published pages' addresses, so it is written once every page is.
    if offline != crate::offline::OfflineSetting::Absent {
        let build = crate::offline::build_id(
            documents
                .keys()
                .filter(|route| is_html(route) && !route.starts_with("_refs/"))
                .map(String::as_str),
        );
        if let Some(worker) = crate::offline::worker(offline, &build) {
            documents.insert(crate::offline::WORKER_ROUTE.to_owned(), worker);
        }
    }
    let plugin_files = plugins::files(&plugin_manifests);
    // The page metadata and the host hold the revision or are named after it, so the revision
    // reads their other contents: each page's plugin values and the host script.
    let plugin_pages = if plugin_manifests
        .iter()
        .any(|plugin| plugin.module.is_some())
    {
        let none = Vec::new();
        let pages: Vec<_> = site_pages
            .iter()
            .map(|page| {
                let visible = page
                    .properties
                    .as_ref()
                    .map_or(&none, |route| &property_views[route].visible);
                let contributed = contributions
                    .metadata
                    .get(page.properties.as_ref().unwrap_or(&page.url));
                let entries = plugins::page_plugins(&plugin_manifests, visible, contributed);
                let text = serde_json::to_string(&entries).expect("JSON values serialize");
                (page, entries, text)
            })
            .collect();
        Some((plugins::host(&plugin_manifests, readable), pages))
    } else {
        None
    };
    let revision = plugins::revision(
        documents
            .iter()
            .map(|(route, text)| (route.as_str(), text.as_bytes()))
            .chain(
                copied
                    .iter()
                    .map(|(route, (_, contents))| (route.as_str(), contents.as_slice())),
            )
            .chain(
                stylesheet
                    .iter()
                    .map(|contents| ("custom.css", contents.as_slice())),
            )
            .chain(
                plugin_files
                    .iter()
                    .map(|(route, contents)| (route.as_str(), *contents)),
            )
            .chain(plugin_pages.iter().flat_map(|((host_route, host), pages)| {
                std::iter::once((host_route.as_str(), host.as_bytes())).chain(
                    pages
                        .iter()
                        .map(|(page, _, text)| (page.url.as_str(), text.as_bytes())),
                )
            })),
    );
    if let Some(((host_route, host), pages)) = plugin_pages {
        for (page, entries, _) in pages {
            let head = plugins::page_head(page, &revision, entries, &host_route, None);
            if let Some(html) = documents.get_mut(&page.url) {
                *html = html.replacen("</head>", &(head + "</head>"), 1);
            }
        }
        documents.insert(host_route, host);
    }
    documents.insert(
        plugins::SITE_MANIFEST.to_owned(),
        plugins::site_manifest(
            &site_pages,
            copied.keys().cloned(),
            &plugin_manifests,
            &revision,
        ),
    );
    stopwatch.lap("render");
    let graph_data = graph_files.finish();
    stopwatch.lap("graph");
    if readable {
        let titles: Vec<String> = documents
            .keys()
            .filter(|route| is_readable(route))
            .map(|route| readable_title(route))
            .collect();
        let generated: BTreeSet<&str> = documents
            .keys()
            .filter(|route| !is_readable(route))
            .chain(copied.keys())
            .chain(plugin_files.keys())
            .map(String::as_str)
            .chain(graph_data.iter().map(|(route, _)| *route))
            .chain(install.as_ref().map(|_| crate::install::ICON_ROUTE))
            .chain(
                favicons
                    .iter()
                    .flat_map(|favicons| favicons.files().iter().map(|file| file.kind().route())),
            )
            .chain(stylesheet.as_ref().map(|_| "custom.css"))
            .map(|route| route.split('/').next().unwrap_or(route))
            .collect();
        check_reserved(titles.iter().map(String::as_str), generated).map_err(SiteError::PageUrl)?;
    }
    let output = output.expect("publishing has an output directory");
    fs::create_dir(&output).map_err(|error| io_error(&output, error))?;
    if documents
        .keys()
        .any(|route| route.starts_with(&format!("{}/", references::REFS)))
    {
        let directory = output.join(references::REFS);
        fs::create_dir(&directory).map_err(|error| io_error(&directory, error))?;
    }
    let directory = output.join(all_pages::LIST_DIRECTORY);
    fs::create_dir(&directory).map_err(|error| io_error(&directory, error))?;
    if documents.contains_key(flashcards::DECK_LIST) {
        for directory in flashcards::DIRECTORIES {
            let directory = output.join(directory);
            fs::create_dir(&directory).map_err(|error| io_error(&directory, error))?;
        }
    }
    for directory in [graph::DIRECTORY, graph::NEIGHBOURHOODS] {
        let directory = output.join(directory);
        fs::create_dir(&directory).map_err(|error| io_error(&directory, error))?;
    }
    for route in documents.keys().filter(|route| is_readable(route)) {
        let path = output.join(output_path(route));
        let directory = path.parent().unwrap_or(&output);
        fs::create_dir_all(directory).map_err(|error| io_error(directory, error))?;
    }
    write_files(&output, documents)?;
    for (route, contents) in plugin_files {
        let path = output.join(&route);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| io_error(parent, error))?;
        }
        fs::write(&path, contents).map_err(|error| io_error(&path, error))?;
    }
    for (route, bytes) in graph_data {
        let path = output.join(route);
        fs::write(&path, bytes).map_err(|error| io_error(&path, error))?;
    }
    if let Some(install) = &install {
        let path = output.join(crate::install::ICON_ROUTE);
        fs::write(&path, install.icon().bytes()).map_err(|error| io_error(&path, error))?;
    }
    for file in favicons.iter().flat_map(crate::favicon::Favicons::files) {
        let path = output.join(file.kind().route());
        fs::write(&path, file.bytes()).map_err(|error| io_error(&path, error))?;
    }
    if let Some(contents) = stylesheet {
        let path = output.join("custom.css");
        fs::write(&path, contents).map_err(|error| io_error(&path, error))?;
    }
    if !copied.is_empty() {
        let directory = output.join("assets");
        fs::create_dir(&directory).map_err(|error| io_error(&directory, error))?;
    }
    report.assets = copied.len();
    for (route, (_, contents)) in copied {
        let path = output.join(route);
        fs::write(&path, contents).map_err(|error| io_error(&path, error))?;
    }
    stopwatch.lap("write");
    report.timings = stopwatch.finish();
    Ok(report)
}

/// Refuse the first manifest file with a `build` section, for a caller that runs no build
/// commands.
fn refuse_build_commands(manifests: &[crate::plugins::PluginManifest]) -> Result<(), SiteError> {
    for manifest in manifests {
        if let (
            crate::plugins::PluginSource::File(source),
            Some(crate::plugins::BuildStep::Command(_)),
        ) = (&manifest.source, &manifest.build)
        {
            return Err(SiteError::InvalidPlugin(crate::plugins::PluginError {
                source: source.clone(),
                problem: "the live view runs no build step; remove `build` from the manifest, \
                          or publish the plugin with `lsg publish --plugin`"
                    .to_owned(),
            }));
        }
    }
    Ok(())
}

/// A build plugin with whether its manifest names a browser module.
struct BuildEntry {
    plugin: Arc<dyn crate::contributions::BuildPlugin>,
    has_module: bool,
}

/// Every build plugin, from manifests with a `build` section and from the caller, in id order.
/// First-party build steps are added once the publication's pages are chosen.
fn build_plugins(
    manifests: &[crate::plugins::PluginManifest],
    in_process: &crate::contributions::BuildPlugins,
) -> Result<Vec<BuildEntry>, SiteError> {
    let mut entries: Vec<BuildEntry> = manifests
        .iter()
        .filter_map(|manifest| {
            crate::plugins::ProcessPlugin::new(manifest).map(|plugin| BuildEntry {
                plugin: Arc::new(plugin),
                has_module: manifest.module.is_some(),
            })
        })
        .collect();
    for plugin in &in_process.0 {
        let id = plugin.id();
        let fail = |problem: String| {
            SiteError::BuildPlugin(crate::contributions::ContributionError {
                plugin: id.to_owned(),
                position: None,
                problem,
            })
        };
        if !crate::plugins::valid_id(id) {
            return Err(fail(
                "id must be 1 to 64 lower-case letters, digits and single hyphens".to_owned(),
            ));
        }
        if let Some(manifest) = manifests.iter().find(|manifest| manifest.id == id) {
            return Err(fail(format!(
                "id {id:?} is also declared by plugin manifest {}",
                manifest.source
            )));
        }
        if entries.iter().any(|entry| entry.plugin.id() == id) {
            return Err(fail(format!("id {id:?} is declared by two build plugins")));
        }
        entries.push(BuildEntry {
            plugin: Arc::clone(plugin),
            has_module: false,
        });
    }
    entries.sort_by(|left, right| left.plugin.id().cmp(right.plugin.id()));
    Ok(entries)
}

type PluginThread =
    std::thread::JoinHandle<Result<Vec<crate::contributions::Contribution>, String>>;

/// Wait for every build plugin, then check and resolve their contributions together.
fn collect_contributions(
    entries: &[BuildEntry],
    view: &crate::publication::PublicationView,
    threads: Vec<PluginThread>,
) -> Result<crate::contributions::Resolved, SiteError> {
    // Join every thread before reporting a failure, so no plugin outlives the build.
    let results: Vec<_> = threads
        .into_iter()
        .map(|thread| {
            thread
                .join()
                .unwrap_or_else(|_| Err("the plugin panicked".to_owned()))
        })
        .collect();
    let mut outputs = Vec::with_capacity(entries.len());
    for (entry, result) in entries.iter().zip(results) {
        let contributions = result.map_err(|problem| {
            SiteError::BuildPlugin(crate::contributions::ContributionError {
                plugin: entry.plugin.id().to_owned(),
                position: None,
                problem,
            })
        })?;
        outputs.push(crate::contributions::PluginOutput {
            id: entry.plugin.id(),
            has_module: entry.has_module,
            page_properties: entry.plugin.page_properties(),
            blocks: entry.plugin.wants_blocks() && view.has_blocks(),
            contributions,
        });
    }
    crate::contributions::resolve(view, &mut outputs).map_err(SiteError::BuildPlugin)
}

/// Whether `route` is a file of a page's reference section, `_refs/<stem>-<kind>-<n>.html.gz`.
fn is_reference_section(route: &str) -> bool {
    let Some(name) = route
        .strip_prefix(&format!("{}/", references::REFS))
        .and_then(|name| name.strip_suffix(".html.gz"))
    else {
        return false;
    };
    name.rsplit_once('-')
        .is_some_and(|(rest, number)| number.parse::<usize>().is_ok() && rest.contains('-'))
}

/// Whether the document at `route` is an HTML page: a file ending in `.html` or a readable
/// page folder.
fn is_html(route: &str) -> bool {
    route.ends_with(".html") || is_readable(route)
}

/// The tags that load search in the head of a page, when search is published.
const SEARCH_LINK: &str = concat!(
    "<link rel=\"lsg-search\" href=\"lsg-search-manifest.json\">",
    "<link rel=\"stylesheet\" href=\"lsg-search.css\">",
    "<script defer src=\"lsg-search-boot.js\"></script>"
);

/// Whether the document at `route` is a page that loads search: every HTML page but the
/// reference and graph fragments.
fn loads_search(route: &str) -> bool {
    is_html(route) && !route.starts_with("_refs/") && !route.starts_with("_graph/")
}

/// The search files that don't depend on the garden: the styles, the start-up scripts and
/// the search dialog, by route.
fn search_loader() -> [(String, String); 4] {
    let controller = include_str!("search-ui.mjs");
    let controller_route = format!("lsg-search-ui-{}.mjs", digest(controller));
    let startup = include_str!("search-start.mjs")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .replace("__LSG_SEARCH_UI__", &controller_route);
    let startup_route = format!("lsg-search-start-{}.mjs", digest(&startup));
    let boot = include_str!("search-boot.js")
        .lines()
        .filter(|line| !line.starts_with("//"))
        .collect::<String>()
        .replace("__STARTUP__", &startup_route);
    [
        (
            SEARCH_STYLES_ROUTE.to_owned(),
            include_str!("search-ui.css").to_owned(),
        ),
        (SEARCH_BOOT_ROUTE.to_owned(), boot),
        (controller_route, controller.to_owned()),
        (startup_route, startup),
    ]
}

/// Write the generated files on several threads: creating files, not rendering them,
/// dominates the time to write a large garden. A route ending in `.gz` is stored
/// gzip-compressed. Each thread takes every `threads`-th file, so the compressed files, which
/// sort together under `_refs/`, spread evenly across the threads.
fn write_files(output: &Path, documents: BTreeMap<String, String>) -> Result<(), SiteError> {
    let documents: Vec<_> = documents.into_iter().collect();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    std::thread::scope(|scope| {
        let documents = &documents;
        let workers: Vec<_> = (0..threads)
            .map(|first| {
                scope.spawn(move || {
                    for (route, html) in documents.iter().skip(first).step_by(threads) {
                        let path = output.join(output_path(route));
                        let written = if route.ends_with(".gz") {
                            fs::write(&path, gzip(html.as_bytes()))
                        } else {
                            fs::write(&path, html)
                        };
                        written.map_err(|error| io_error(&path, error))?;
                    }
                    Ok(())
                })
            })
            .collect();
        workers
            .into_iter()
            .try_for_each(|worker| worker.join().expect("file writer panicked"))
    })
}

/// `bytes` gzip-compressed at level 6, with no file name and a zero time in the header, so the
/// same bytes always produce the same file.
fn gzip(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut encoder = flate2::GzBuilder::new()
        .mtime(0)
        .write(Vec::new(), flate2::Compression::new(6));
    encoder
        .write_all(bytes)
        .expect("writing to memory cannot fail");
    encoder.finish().expect("writing to memory cannot fail")
}

/// The element of a query results fragment file whose content `lsg-queries.js` loads.
const QUERY_FRAGMENT: &str = "<div class=\"query-fragment\">";

/// What renders a page's query boxes and deck widgets.
struct PageBoxes<'x, 'r, 'a> {
    queries: &'x queries::Queries<'r, 'a>,
    flashcards: Option<&'x flashcards::Flashcards<'r, 'a>>,
}

/// A page's query boxes, with the default journal queries and the fragment files they write.
trait PageQueries: render::QueryBoxes {
    fn default_query(
        &self,
        page: &str,
        text: &str,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> render::QueryBox;
    fn take_files(&self) -> Vec<(String, String)>;
    fn pages_shown(&self) -> Vec<String>;
}

impl PageQueries for PageBoxes<'_, '_, '_> {
    fn default_query(
        &self,
        page: &str,
        text: &str,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> render::QueryBox {
        self.queries.default_query(page, text, asset)
    }
    fn take_files(&self) -> Vec<(String, String)> {
        self.queries.take_files()
    }
    fn pages_shown(&self) -> Vec<String> {
        self.queries.pages_shown()
    }
}

impl render::QueryBoxes for PageBoxes<'_, '_, '_> {
    fn simple(
        &self,
        page: &str,
        block: Option<usize>,
        text: &str,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> render::QueryBox {
        self.queries.simple(page, block, text, asset)
    }
    fn advanced(
        &self,
        page: &str,
        block: Option<usize>,
        text: &str,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> render::QueryBox {
        self.queries.advanced(page, block, text, asset)
    }
    fn cards(
        &self,
        text: &str,
        asset: &mut dyn FnMut(&Path, &str) -> Result<String, String>,
    ) -> Option<render::QueryBox> {
        self.flashcards
            .map(|flashcards| flashcards.widget(text, asset))
    }
}
