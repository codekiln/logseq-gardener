//! Garden-wide settings from `logseq/config.edn` that shape navigation and publication.
//!
//! ```
//! use logseq_gardener_sdk::garden_settings::GardenSettings;
//!
//! let (settings, diagnostics) = GardenSettings::parse(
//!     r#"{:favorites ["tmux" "Lazygit"] :feature/enable-flashcards? false}"#,
//! );
//! assert_eq!(settings.favorites, ["tmux", "Lazygit"]);
//! assert!(!settings.features.flashcards && settings.features.journals);
//! assert!(diagnostics.is_empty());
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use crate::favicon::{Favicon, FaviconError, Favicons, Kind};
use crate::first_party::FirstParty;
use crate::garden_config::{self, Form};
use crate::graph::{ForceSettings, GraphSettings};
use crate::install::{Icon, InstallError, InstallSettings};
use crate::journals::{DEFAULT_FILE_NAME_FORMAT, DEFAULT_TITLE_FORMAT, DateFormat};
use crate::offline::{OfflineError, OfflineSetting};
use crate::page_names::{PageNameIndex, lookup_key};
use crate::page_titles::FilenameFormat;

/// Logseq features a garden can turn off with `:feature/enable-*?` keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeatureFlags {
    /// `:feature/enable-journals?`
    pub journals: bool,
    /// `:feature/enable-flashcards?`
    pub flashcards: bool,
    /// `:feature/enable-whiteboards?`
    pub whiteboards: bool,
}

impl Default for FeatureFlags {
    fn default() -> Self {
        Self {
            journals: true,
            flashcards: true,
            whiteboards: true,
        }
    }
}

/// Favorites, feature flags and journal formats, with the defaults Logseq uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GardenSettings {
    /// Raw `:favorites` entries in config order.
    pub favorites: Vec<String>,
    /// Features the garden enables.
    pub features: FeatureFlags,
    /// `:journal/page-title-format`, a supported [`DateFormat`] pattern.
    pub journal_title_format: String,
    /// `:journal/file-name-format`, a supported [`DateFormat`] pattern.
    pub journal_file_name_format: String,
    /// `:ui/show-brackets?`: page references show `[[` and `]]` unless this is `false`.
    pub show_brackets: bool,
    /// `:default-home {:page …}`: the page Logseq's `g h` opens in place of the Journals
    /// view. `None` when unset or blank.
    pub home_page: Option<String>,
    /// `:default-home {:sidebar …}`: the right sidebar's cards on a reader's first visit.
    pub sidebar: Vec<String>,
    /// `:graph/settings`: which pages the graph view draws at first.
    pub graph: GraphSettings,
    /// `:graph/forcesettings`: the graph layout's forces.
    pub forces: ForceSettings,
    /// `g g` opens the graph view unless `:shortcuts {:go/graph-view false}`.
    pub graph_shortcut: bool,
    /// `:publishing/all-pages-public?`, or the older `:all-pages-public?`: every page may be
    /// published. When `false`, as Logseq defaults, only pages marked `public:: true` may be.
    /// Either key set to `true` turns it on, as in Logseq's publishing export.
    pub all_pages_public: bool,
    /// `:block-hidden-properties`, lower-cased: properties no published block shows. A name
    /// written only in their values makes no reference-only page.
    pub hidden_properties: Vec<String>,
    /// `:property/separated-by-commas`, lower-cased: keys whose values Logseq reads as page
    /// names separated by commas, as it reads `alias::`, `aliases::` and `tags::`.
    pub comma_separated_properties: Vec<String>,
    /// `:file/name-format`: how a page's file name spells its title. Logseq reads
    /// `:triple-lowbar` as the triple-lowbar format and anything else, or no key, as legacy.
    pub filename_format: FilenameFormat,
    /// `:preferred-workflow`: the marker a block without one gets from "Toggle TODO".
    pub task_workflow: TaskWorkflow,
    /// `:preferred-format`, in lower case without its `:`, such as `markdown` or `org`: the
    /// format Logseq writes a new page in. `markdown` when unset.
    pub preferred_format: String,
    /// `:start-of-week`: the day a week starts on, from 0 for Monday to 6 for Sunday, as
    /// Logseq's date picker reads it. 6 when unset or not a day number.
    pub start_of_week: i64,
    /// `:feature/enable-timetracking?`: Logseq writes `CLOCK:` lines as a task starts and
    /// ends. On unless the key is `false`.
    pub timetracking: bool,
    /// `:editor/logical-outdenting?`: outdenting a block moves it after its parent's other
    /// children instead of keeping its place. Off unless the key is `true`.
    pub logical_outdenting: bool,
    /// `:logbook/settings {:with-second-support? …}`: a `CLOCK:` line writes the seconds of
    /// each time. On unless the key is `false` or `nil`.
    pub clock_seconds: bool,
    /// `:scheduled/future-days`: how many days after today the list of blocks scheduled or
    /// due looks ahead. Logseq reads an integer and takes 7 for anything else.
    pub scheduled_future_days: i64,
    /// `:property-pages/enabled?`: each property key links to the page named after it. On
    /// when the key is missing, `true` or `nil`, as Logseq reads it.
    pub property_pages: bool,
    /// `:property-pages/excludelist`, lower-cased: property keys Logseq makes no page for
    /// even when property pages are on.
    pub property_pages_excluded: Vec<String>,
    /// `:default-templates {:journals "name"}`, trimmed: the template Logseq writes into
    /// today's journal when it creates the journal. `None` when the name is missing or blank.
    pub journal_template: Option<String>,
    /// `:lsg/hierarchy-rows`: which rows a page's Hierarchy lists.
    pub hierarchy_rows: HierarchyRows,
    /// `:lsg/url-safe-page-names`: the language server warns about a page name that is not
    /// URL-safe. Off unless the key is `true`.
    pub url_safe_page_names: bool,
    /// `:srs/learning-fraction` and `:srs/initial-interval`, which Logseq's flashcard
    /// scheduler reads, checked as Logseq checks them.
    pub srs: crate::card_schedule::SrsSettings,
    /// `:pages-directory` and `:journals-directory`: the folders that hold the garden's
    /// pages and journals.
    pub note_folders: crate::note_folders::NoteFolders,
    /// `:ref/default-open-blocks-level`: in a linked reference, a block at this depth of its
    /// page or deeper that has children starts collapsed. Logseq's default is 2.
    pub reference_open_depth: i64,
    /// The text of each map under `:default-queries {:journals [...]}`, the queries Logseq
    /// shows below today's journal. `None` for a garden without `logseq/config.edn`, which
    /// gets the queries of the config Logseq writes into a new graph.
    pub journal_queries: Option<Vec<String>>,
}

/// The rows a page's Hierarchy lists, read from `:lsg/hierarchy-rows`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HierarchyRows {
    /// `:logseq`, the default: every page under the namespace, as Logseq 0.10.15 lists them,
    /// including pages that only links name and the levels of a name that no file holds.
    #[default]
    Logseq,
    /// `:with-files`: only the pages that have a file. A level with no file still shows in
    /// each row's path, with the dotted underline of a page without a file.
    WithFiles,
}

/// The `:lsg/url-safe-page-names` key, which makes the language server warn about a page
/// name that is not URL-safe.
pub const URL_SAFE_PAGE_NAMES_KEY: &str = ":lsg/url-safe-page-names";

/// The markers a garden's tasks start with. Logseq reads a `:preferred-workflow` whose
/// name holds `now` or `NOW` as [`TaskWorkflow::Now`], any other name as
/// [`TaskWorkflow::Todo`], and no key as [`TaskWorkflow::Now`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TaskWorkflow {
    /// `LATER`, `NOW`, `DONE`.
    #[default]
    Now,
    /// `TODO`, `DOING`, `DONE`.
    Todo,
}

impl Default for GardenSettings {
    fn default() -> Self {
        Self {
            favorites: Vec::new(),
            features: FeatureFlags::default(),
            journal_title_format: DEFAULT_TITLE_FORMAT.to_owned(),
            journal_file_name_format: DEFAULT_FILE_NAME_FORMAT.to_owned(),
            show_brackets: true,
            home_page: None,
            sidebar: Vec::new(),
            graph: GraphSettings::default(),
            forces: ForceSettings::default(),
            graph_shortcut: true,
            all_pages_public: false,
            hidden_properties: Vec::new(),
            comma_separated_properties: Vec::new(),
            filename_format: FilenameFormat::Legacy,
            task_workflow: TaskWorkflow::Now,
            preferred_format: "markdown".to_owned(),
            start_of_week: 6,
            timetracking: true,
            logical_outdenting: false,
            clock_seconds: true,
            scheduled_future_days: 7,
            property_pages: true,
            property_pages_excluded: Vec::new(),
            journal_template: None,
            hierarchy_rows: HierarchyRows::Logseq,
            url_safe_page_names: false,
            srs: crate::card_schedule::SrsSettings::default(),
            note_folders: crate::note_folders::NoteFolders::default(),
            reference_open_depth: 2,
            journal_queries: None,
        }
    }
}

/// A right sidebar card named by `:default-home {:sidebar …}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidebarCard<T> {
    /// `"Contents"`: the Contents card.
    Contents,
    /// A page card, by the page's identifier in the lookup.
    Page(T),
}

/// A favorite that names a published page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Favorite<T> {
    /// The page's identifier in the lookup, such as its output route.
    pub page: T,
    /// The favorite's label: the page title or alias as the author spelled it.
    pub title: String,
}

impl GardenSettings {
    /// The page Logseq makes for the property key `key`, in the form Logseq stores it
    /// ([`crate::property_names::logseq_property_key`]: `Due_Date` makes `due-date`), and gives each block
    /// that writes the key a reference to: `None` for a built-in key, a key in
    /// `:property-pages/excludelist`, and every key when `:property-pages/enabled?` is off
    /// ([`get-page-refs-from-property-names` in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L134-L149)).
    pub fn property_key_page(&self, key: &str) -> Option<String> {
        let key = crate::property_names::logseq_property_key(key);
        (self.property_pages
            && crate::graph::property_page(&key)
            && !crate::property_names::is_built_in_property(&key)
            && !self.property_pages_excluded.contains(&key))
        .then_some(key)
    }

    /// Read settings from a garden root.
    ///
    /// A garden without `logseq/config.edn` gets the defaults, except that every page may
    /// be published: Logseq has not opened the folder, so no publishing choice exists.
    /// Unreadable or malformed settings fall back to defaults with diagnostics.
    pub fn read(root: impl AsRef<Path>) -> (Self, Vec<String>) {
        match garden_config::read_text(root.as_ref()) {
            Ok(None) => (
                Self {
                    all_pages_public: true,
                    ..Self::default()
                },
                Vec::new(),
            ),
            Ok(Some(text)) => Self::parse(&text),
            Err(reason) => (
                Self::default(),
                vec![format!("Navigation settings use defaults: {reason}")],
            ),
        }
    }

    /// Parse settings from `config.edn` text without evaluating it.
    pub fn parse(text: &str) -> (Self, Vec<String>) {
        let config = garden_config::parse(text).0;
        let mut settings = Self {
            hidden_properties: config.hidden_properties,
            reference_open_depth: config.open_depth,
            journal_queries: Some(crate::query::default_journal_queries(text)),
            ..Self::default()
        };
        let pairs = match garden_config::top_level(text) {
            Ok(pairs) => pairs,
            Err(reason) => {
                return (
                    settings,
                    vec![format!("Navigation settings use defaults: {reason}")],
                );
            }
        };
        let (note_folders, mut diagnostics) = crate::note_folders::NoteFolders::parse(text);
        settings.note_folders = note_folders;
        let (mut learning_fraction, mut initial_interval) = (None, None);
        // Logseq names journals with `:journal/page-title-format`, then the older
        // `:date-formatter`, then its default; either key may come first in the file.
        let (mut title_format_read, mut date_formatter) = (false, None);
        for (key, value) in pairs {
            let Form::Atom(key) = key else {
                continue;
            };
            let flag = match key.as_str() {
                ":publishing/all-pages-public?" | ":all-pages-public?" => {
                    match value {
                        Form::Atom(ref v) if v == "true" => settings.all_pages_public = true,
                        Form::Atom(ref v) if v == "false" || v == "nil" => {}
                        _ => diagnostics.push(format!(
                            "Publishing setting {key} is not a boolean; using false"
                        )),
                    }
                    continue;
                }
                ":file/name-format" => {
                    settings.filename_format = match value {
                        Form::Atom(ref v) if v == ":triple-lowbar" => FilenameFormat::TripleLowbar,
                        _ => FilenameFormat::Legacy,
                    };
                    continue;
                }
                ":preferred-workflow" => {
                    if let Form::Atom(name) | Form::Str(name) = value
                        && name != "nil"
                        && name != "false"
                    {
                        settings.task_workflow = if name.contains("now") || name.contains("NOW") {
                            TaskWorkflow::Now
                        } else {
                            TaskWorkflow::Todo
                        };
                    }
                    continue;
                }
                ":preferred-format" => {
                    if let Form::Atom(name) | Form::Str(name) = value
                        && name != "nil"
                        && !name.trim_start_matches(':').is_empty()
                    {
                        settings.preferred_format = name.trim_start_matches(':').to_lowercase();
                    }
                    continue;
                }
                ":start-of-week" => {
                    settings.start_of_week = match value {
                        Form::Atom(ref v) => v.parse().ok().filter(|day| (0..=6).contains(day)),
                        _ => None,
                    }
                    .unwrap_or(6);
                    continue;
                }
                ":property/separated-by-commas" => {
                    match garden_config::property_keys(value) {
                        Some(keys) => settings.comma_separated_properties = keys,
                        None => diagnostics.push(format!(
                            "Property setting {key} is not a collection of keywords; using none"
                        )),
                    }
                    continue;
                }
                ":lsg/hierarchy-rows" => {
                    match value {
                        Form::Atom(ref v) if v == ":logseq" => {
                            settings.hierarchy_rows = HierarchyRows::Logseq
                        }
                        Form::Atom(ref v) if v == ":with-files" => {
                            settings.hierarchy_rows = HierarchyRows::WithFiles
                        }
                        _ => diagnostics.push(format!(
                            "{key} is neither :logseq nor :with-files; using :logseq"
                        )),
                    }
                    continue;
                }
                ":property-pages/excludelist" => {
                    match garden_config::property_keys(value) {
                        Some(keys) => settings.property_pages_excluded = keys,
                        None => diagnostics.push(format!(
                            "Property setting {key} is not a collection of keywords; using none"
                        )),
                    }
                    continue;
                }
                ":property-pages/enabled?" => {
                    settings.property_pages =
                        matches!(value, Form::Atom(ref v) if v == "true" || v == "nil");
                    continue;
                }
                URL_SAFE_PAGE_NAMES_KEY => {
                    match value {
                        Form::Atom(ref v) if v == "true" => settings.url_safe_page_names = true,
                        Form::Atom(ref v) if v == "false" || v == "nil" => {}
                        _ => diagnostics.push(format!(
                            "Language server setting {key} is not a boolean; using false"
                        )),
                    }
                    continue;
                }
                ":srs/learning-fraction" | ":srs/initial-interval" => {
                    let number = match value {
                        Form::Atom(ref v) => v.parse::<f64>().ok().filter(|n| n.is_finite()),
                        _ => None,
                    };
                    if key == ":srs/learning-fraction" {
                        learning_fraction = number;
                    } else {
                        initial_interval = number;
                    }
                    continue;
                }
                ":scheduled/future-days" => {
                    settings.scheduled_future_days = match value {
                        Form::Atom(ref v) => v.parse().unwrap_or(7),
                        _ => 7,
                    };
                    continue;
                }
                ":feature/enable-timetracking?" => {
                    settings.timetracking = !matches!(value, Form::Atom(ref v) if v == "false");
                    continue;
                }
                ":editor/logical-outdenting?" => {
                    settings.logical_outdenting = matches!(value, Form::Atom(ref v) if v == "true");
                    continue;
                }
                ":default-templates" => {
                    if let Form::Map(entries) = value {
                        for (key, value) in entries {
                            if matches!(key, Form::Atom(ref k) if k == ":journals") {
                                settings.journal_template = match value {
                                    Form::Str(name) if !name.trim().is_empty() => {
                                        Some(name.trim().to_owned())
                                    }
                                    _ => None,
                                };
                            }
                        }
                    }
                    continue;
                }
                ":logbook/settings" => {
                    if let Form::Map(entries) = value {
                        for (key, value) in entries {
                            if matches!(key, Form::Atom(ref k) if k == ":with-second-support?") {
                                settings.clock_seconds = !matches!(
                                    value,
                                    Form::Atom(ref v) if v == "false" || v == "nil"
                                );
                            }
                        }
                    }
                    continue;
                }
                ":feature/enable-journals?" => &mut settings.features.journals,
                ":feature/enable-flashcards?" => &mut settings.features.flashcards,
                ":feature/enable-whiteboards?" => &mut settings.features.whiteboards,
                ":ui/show-brackets?" => {
                    match value {
                        Form::Atom(ref v) if v == "true" => settings.show_brackets = true,
                        Form::Atom(ref v) if v == "false" => settings.show_brackets = false,
                        _ => {
                            settings.show_brackets = true;
                            diagnostics.push(format!(
                                "UI setting {key} is not a boolean; showing brackets"
                            ));
                        }
                    }
                    continue;
                }
                ":date-formatter" => {
                    date_formatter = Some(value);
                    continue;
                }
                ":journal/page-title-format" | ":journal/file-name-format" => {
                    if key == ":journal/page-title-format" {
                        if matches!(value, Form::Atom(ref v) if v == "nil") {
                            continue;
                        }
                        title_format_read = true;
                    }
                    let (target, default) = if key == ":journal/page-title-format" {
                        (&mut settings.journal_title_format, DEFAULT_TITLE_FORMAT)
                    } else {
                        (
                            &mut settings.journal_file_name_format,
                            DEFAULT_FILE_NAME_FORMAT,
                        )
                    };
                    match value {
                        Form::Str(pattern) => match DateFormat::parse(&pattern) {
                            Ok(_) => *target = pattern,
                            Err(error) => diagnostics.push(format!(
                                "Journal setting {key} has an {error}; using {default:?}"
                            )),
                        },
                        _ => diagnostics.push(format!(
                            "Journal setting {key} is not a string; using {default:?}"
                        )),
                    }
                    continue;
                }
                ":default-home" => {
                    let Form::Map(entries) = value else {
                        continue;
                    };
                    for (key, value) in entries {
                        if matches!(key, Form::Atom(ref k) if k == ":page") {
                            // Logseq ignores a page that is not a string or is blank.
                            if let Form::Str(name) = value {
                                settings.home_page =
                                    (!name.trim().is_empty()).then(|| name.trim().to_owned());
                            }
                            continue;
                        }
                        if !matches!(key, Form::Atom(ref k) if k == ":sidebar") {
                            continue;
                        }
                        let names = match value {
                            Form::Str(name) => Some(vec![name]),
                            Form::Collection { items, .. } => items
                                .into_iter()
                                .map(|item| match item {
                                    Form::Str(name) => Some(name),
                                    _ => None,
                                })
                                .collect(),
                            _ => None,
                        };
                        match names {
                            Some(names) => settings.sidebar = names,
                            None => diagnostics.push(
                                "Default sidebar must be a page name or a vector of page names; showing none"
                                    .into(),
                            ),
                        }
                    }
                    continue;
                }
                ":graph/settings" => {
                    read_graph_settings(value, &mut settings.graph, &mut diagnostics);
                    continue;
                }
                ":graph/forcesettings" => {
                    read_force_settings(value, &mut settings.forces, &mut diagnostics);
                    continue;
                }
                ":shortcuts" => {
                    if let Form::Map(entries) = value {
                        for (key, value) in entries {
                            if matches!(key, Form::Atom(ref k) if k == ":go/graph-view") {
                                // Logseq turns a shortcut off with `false`; a key string keeps it.
                                settings.graph_shortcut = !matches!(value, Form::Atom(ref v) if v == "false" || v == "nil");
                            }
                        }
                    }
                    continue;
                }
                ":favorites" => {
                    let entries = match value {
                        Form::Collection { items, .. } => items
                            .into_iter()
                            .map(|item| match item {
                                Form::Str(name) => Some(name),
                                _ => None,
                            })
                            .collect::<Option<Vec<_>>>(),
                        _ => None,
                    };
                    match entries {
                        Some(entries) => settings.favorites = entries,
                        None => diagnostics
                            .push("Favorites must be a vector of page names; showing none".into()),
                    }
                    continue;
                }
                _ => continue,
            };
            match value {
                Form::Atom(ref v) if v == "true" => *flag = true,
                Form::Atom(ref v) if v == "false" => *flag = false,
                _ => {
                    *flag = true;
                    diagnostics.push(format!(
                        "Feature setting {key} is not a boolean; using true"
                    ));
                }
            }
        }
        if let Some(value) = date_formatter.filter(|_| !title_format_read) {
            let default = DEFAULT_TITLE_FORMAT;
            match value {
                Form::Atom(ref v) if v == "nil" => {}
                Form::Str(pattern) => match DateFormat::parse(&pattern) {
                    Ok(_) => settings.journal_title_format = pattern,
                    Err(error) => diagnostics.push(format!(
                        "Journal setting :date-formatter has an {error}; using {default:?}"
                    )),
                },
                _ => diagnostics.push(format!(
                    "Journal setting :date-formatter is not a string; using {default:?}"
                )),
            }
        }
        settings.srs =
            crate::card_schedule::SrsSettings::from_values(learning_fraction, initial_interval);
        (settings, diagnostics)
    }
}

/// Read `:graph/settings`; an entry that is not a boolean keeps its default.
fn read_graph_settings(value: Form, graph: &mut GraphSettings, diagnostics: &mut Vec<String>) {
    let Form::Map(entries) = value else {
        diagnostics.push("Graph setting :graph/settings is not a map; using defaults".into());
        return;
    };
    for (key, value) in entries {
        let Form::Atom(key) = key else { continue };
        let flag = match key.as_str() {
            ":journal?" => &mut graph.journals,
            ":orphan-pages?" => &mut graph.orphan_pages,
            ":builtin-pages?" => &mut graph.builtin_pages,
            ":excluded-pages?" => &mut graph.excluded_pages,
            _ => continue,
        };
        match value {
            Form::Atom(ref v) if v == "true" => *flag = true,
            Form::Atom(ref v) if v == "false" || v == "nil" => *flag = false,
            _ => diagnostics.push(format!(
                "Graph setting {key} is not a boolean; using {}",
                *flag
            )),
        }
    }
}

/// Read `:graph/forcesettings`; an entry that is not a whole number keeps its default.
fn read_force_settings(value: Form, forces: &mut ForceSettings, diagnostics: &mut Vec<String>) {
    let Form::Map(entries) = value else {
        diagnostics.push("Graph setting :graph/forcesettings is not a map; using defaults".into());
        return;
    };
    for (key, value) in entries {
        let Form::Atom(key) = key else { continue };
        let number = match key.as_str() {
            ":link-dist" => &mut forces.link_distance,
            ":charge-strength" => &mut forces.charge_strength,
            ":charge-range" => &mut forces.charge_range,
            _ => continue,
        };
        match value {
            Form::Atom(ref v) if v.parse::<i32>().is_ok_and(|n| n.abs() <= 100_000) => {
                *number = v.parse().expect("checked above");
            }
            _ => diagnostics.push(format!(
                "Graph setting {key} is not a whole number; using {}",
                *number
            )),
        }
    }
}

/// The `:lsg/plugins` key, which turns on plugins that ship inside `lsg`.
pub const PLUGINS_KEY: &str = ":lsg/plugins";

/// A `:lsg/plugins` value that cannot be used. The build stops before it writes output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginKeyError {
    /// What is wrong with the value, naming the entry, the `lsg` version and the plugins it
    /// ships.
    pub problem: String,
}

impl fmt::Display for PluginKeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "logseq/config.edn: {PLUGINS_KEY} {}", self.problem)
    }
}

impl std::error::Error for PluginKeyError {}

/// The first-party plugins a garden's `logseq/config.edn` turns on with its top-level
/// `:lsg/plugins` key, in id order.
///
/// A garden without `config.edn`, a config without the key and `:lsg/plugins []` turn on none.
/// A config that cannot be read or parsed also turns on none; [`GardenSettings::read`]
/// reports it.
///
/// # Errors
///
/// Returns an error when the value is not a vector, an entry is not a keyword, an entry names
/// a plugin this `lsg` does not ship, or a plugin is named twice.
pub fn read_first_party(root: impl AsRef<Path>) -> Result<Vec<FirstParty>, PluginKeyError> {
    match garden_config::read_text(root.as_ref()) {
        Ok(Some(text)) => parse_first_party(&text),
        Ok(None) | Err(_) => Ok(Vec::new()),
    }
}

/// [`read_first_party`] from `config.edn` text.
///
/// ```
/// use logseq_gardener_sdk::first_party::FirstParty;
/// use logseq_gardener_sdk::garden_settings::parse_first_party;
///
/// let plugins = parse_first_party("{:lsg/plugins [:podcast-episode]}").unwrap();
/// assert_eq!(plugins, [FirstParty::PodcastEpisode]);
/// let error = parse_first_party("{:lsg/plugins [:podcast-epsiode]}").unwrap_err();
/// assert!(error.to_string().contains(":podcast-epsiode"));
/// ```
///
/// # Errors
///
/// As [`read_first_party`].
pub fn parse_first_party(text: &str) -> Result<Vec<FirstParty>, PluginKeyError> {
    let check = check_first_party(text);
    match check.problems.into_iter().next() {
        Some(problem) => Err(problem),
        None => Ok(check.plugins),
    }
}

/// What [`check_first_party`] found in `:lsg/plugins`: the plugins it can turn on and every
/// problem, each in the words the publisher stops with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FirstPartyCheck {
    /// The usable entries, in id order. Empty when the value is not a vector.
    pub plugins: Vec<FirstParty>,
    /// Every problem, in the order of the entries.
    pub problems: Vec<PluginKeyError>,
}

/// Check every entry of `:lsg/plugins` in `config.edn` text, keeping the entries it can use.
/// The language server turns these on and warns about the rest; the publisher stops on the
/// first problem through [`parse_first_party`].
///
/// ```
/// use logseq_gardener_sdk::first_party::FirstParty;
/// use logseq_gardener_sdk::garden_settings::check_first_party;
///
/// let check = check_first_party(r#"{:lsg/plugins [:page-maturity :podcast-epsiode "x"]}"#);
/// assert_eq!(check.plugins, [FirstParty::PageMaturity]);
/// assert_eq!(check.problems.len(), 2);
/// ```
#[must_use]
pub fn check_first_party(text: &str) -> FirstPartyCheck {
    let mut check = FirstPartyCheck::default();
    let Ok(pairs) = garden_config::top_level(text) else {
        return check;
    };
    let Some(value) = pairs
        .into_iter()
        .filter_map(|(key, value)| {
            matches!(key, Form::Atom(ref k) if k == PLUGINS_KEY).then_some(value)
        })
        .next_back()
    else {
        return check;
    };
    let fail = |problem: String| PluginKeyError {
        problem: format!(
            "{problem}. lsg {} ships {}.",
            crate::VERSION,
            shipped_names()
        ),
    };
    let Form::Collection {
        items,
        vector: true,
    } = value
    else {
        check.problems.push(fail(format!(
            "must be a vector of keywords, such as [:{}], not {}",
            FirstParty::ALL[0].id(),
            describe(&value)
        )));
        return check;
    };
    for item in items {
        let name = match &item {
            Form::Atom(atom) if atom.len() > 1 && atom.starts_with(':') => &atom[1..],
            other => {
                check.problems.push(fail(format!(
                    "entry {} must be a keyword, such as :{}",
                    describe(other),
                    FirstParty::ALL[0].id()
                )));
                continue;
            }
        };
        let Some(plugin) = FirstParty::from_id(name) else {
            check.problems.push(PluginKeyError {
                problem: format!(
                    "names :{name}, which lsg {} does not ship. It ships {}.",
                    crate::VERSION,
                    shipped_names()
                ),
            });
            continue;
        };
        if check.plugins.contains(&plugin) {
            check.problems.push(fail(format!("names :{name} twice")));
            continue;
        }
        check.plugins.push(plugin);
    }
    check.plugins.sort();
    check
}

/// The `:lsg/live-plugins` key, which lists a garden's own site plugins for the live web view.
pub const LIVE_PLUGINS_KEY: &str = ":lsg/live-plugins";

/// A `:lsg/live-plugins` value that cannot be used. The live view shows it in place of the
/// garden until a file of the garden changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivePluginsError {
    /// What is wrong with the value, naming the entry.
    pub problem: String,
}

impl fmt::Display for LivePluginsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "logseq/config.edn: {LIVE_PLUGINS_KEY} {}", self.problem)
    }
}

impl std::error::Error for LivePluginsError {}

/// The plugin manifests a garden's `logseq/config.edn` lists for the live web view under its
/// top-level `:lsg/live-plugins` key, in config order, each joined to `root`.
///
/// A garden without `config.edn`, a config without the key and `:lsg/live-plugins []` list
/// none. A config that cannot be read or parsed also lists none; [`GardenSettings::read`]
/// reports it.
///
/// # Errors
///
/// Returns an error when the value is not a vector, an entry is not a string, an entry is
/// empty, absolute, holds a backslash or an empty, `.` or `..` segment, doesn't end in `.json`,
/// passes through a symlink or names no regular file, or a path is listed twice.
pub fn read_live_plugins(root: impl AsRef<Path>) -> Result<Vec<PathBuf>, LivePluginsError> {
    match garden_config::read_text(root.as_ref()) {
        Ok(Some(text)) => parse_live_plugins(&text, root.as_ref()),
        Ok(None) | Err(_) => Ok(Vec::new()),
    }
}

/// [`read_live_plugins`] from `config.edn` text; the paths are relative to `root`.
///
/// # Errors
///
/// As [`read_live_plugins`].
pub fn parse_live_plugins(text: &str, root: &Path) -> Result<Vec<PathBuf>, LivePluginsError> {
    let fail = |problem: String| LivePluginsError { problem };
    let Ok(pairs) = garden_config::top_level(text) else {
        return Ok(Vec::new());
    };
    let Some(value) = pairs
        .into_iter()
        .filter_map(|(key, value)| {
            matches!(key, Form::Atom(ref k) if k == LIVE_PLUGINS_KEY).then_some(value)
        })
        .next_back()
    else {
        return Ok(Vec::new());
    };
    let Form::Collection {
        items,
        vector: true,
    } = value
    else {
        return Err(fail(format!(
            "must be a vector of manifest paths, such as [\"plugins/my-plugin/lsg-plugin.json\"], not {}",
            describe(&value)
        )));
    };
    let mut paths = Vec::new();
    for item in items {
        let Form::Str(relative) = item else {
            return Err(fail(format!(
                "entry {} must be a string, a manifest path relative to the garden's folder",
                describe(&item)
            )));
        };
        let path = garden_file(root, &relative)
            .map_err(|problem| fail(format!("entry {relative:?} {problem}")))?;
        if paths.contains(&path) {
            return Err(fail(format!("names {relative:?} twice")));
        }
        paths.push(path);
    }
    Ok(paths)
}

/// Join `relative` to `root` when it names a regular `.json` file inside the garden's folder
/// reached through no symlink.
fn garden_file(root: &Path, relative: &str) -> Result<PathBuf, String> {
    if relative.is_empty() || relative.contains('\\') || relative.chars().any(char::is_control) {
        return Err("must be a nonempty /-separated path without backslashes".to_owned());
    }
    if relative.starts_with('/') || Path::new(relative).is_absolute() {
        return Err("must be relative to the garden's folder".to_owned());
    }
    if relative
        .split('/')
        .any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return Err("must stay inside the garden's folder: no empty, . or .. segments".to_owned());
    }
    if !relative.to_lowercase().ends_with(".json") {
        return Err("must name a manifest ending in .json".to_owned());
    }
    let mut current = root.to_path_buf();
    for segment in relative.split('/') {
        current.push(segment);
        let metadata = std::fs::symlink_metadata(&current).map_err(|error| error.to_string())?;
        if metadata.file_type().is_symlink() {
            return Err("passes through a symlink".to_owned());
        }
    }
    if !std::fs::symlink_metadata(&current)
        .map_err(|error| error.to_string())?
        .is_file()
    {
        return Err("is not a regular file".to_owned());
    }
    Ok(current)
}

/// The `:lsg/install` key, which makes the published site installable as an app.
pub const INSTALL_KEY: &str = ":lsg/install";

/// The keys inside an `:lsg/install` map.
const INSTALL_FIELDS: [&str; 3] = [":name", ":short-name", ":icon"];

/// The installation settings that a garden's `logseq/config.edn` holds under its top-level
/// `:lsg/install` key, or `None` when it has none.
///
/// A garden without `config.edn` and a config without the key are not installable. A config
/// that cannot be read or parsed is also not installable; [`GardenSettings::read`] reports it.
///
/// # Errors
///
/// Returns an error when the key is not a map, repeats, appears inside another entry, lacks
/// `:name` or `:icon`, holds another key or a value that is not a string, has a name out of
/// range, or names an icon that fails [`crate::install::Icon::read`].
pub fn read_install(root: impl AsRef<Path>) -> Result<Option<InstallSettings>, InstallError> {
    match garden_config::read_text(root.as_ref()) {
        Ok(Some(text)) => parse_install(&text, root.as_ref()),
        Ok(None) | Err(_) => Ok(None),
    }
}

/// [`read_install`] from `config.edn` text; the icon path is relative to `root`.
///
/// # Errors
///
/// As [`read_install`].
pub fn parse_install(text: &str, root: &Path) -> Result<Option<InstallSettings>, InstallError> {
    let Ok(pairs) = garden_config::top_level(text) else {
        return Ok(None);
    };
    let fail = |problem: String| InstallError { problem };
    let is_key = |form: &Form| matches!(form, Form::Atom(k) if k == INSTALL_KEY);
    let mut values = Vec::new();
    for (key, value) in pairs {
        if is_key(&key) {
            values.push(value);
        } else if let Form::Map(inner) = &value
            && inner.iter().any(|(key, _)| is_key(key))
        {
            let owner = match &key {
                Form::Atom(owner) => owner.clone(),
                other => describe(other),
            };
            return Err(fail(format!(
                "is a top-level key; it cannot sit inside {owner}"
            )));
        }
    }
    let value = match values.len() {
        0 => return Ok(None),
        1 => values.remove(0),
        _ => return Err(fail("appears more than once".into())),
    };
    let example = r#"{:name "Ghost in the Patch" :short-name "GitP" :icon "assets/app-icon.png"}"#;
    let Form::Map(entries) = value else {
        return Err(fail(format!(
            "must be a map, such as {example}, not {}",
            describe(&value)
        )));
    };
    let (mut name, mut short_name, mut icon) = (None, None, None);
    for (key, value) in entries {
        let Form::Atom(key) = key else {
            return Err(fail(format!(
                "has the key {}; the accepted keys are {}",
                describe(&key),
                INSTALL_FIELDS.join(", ")
            )));
        };
        let slot = match key.as_str() {
            ":name" => &mut name,
            ":short-name" => &mut short_name,
            ":icon" => &mut icon,
            _ => {
                return Err(fail(format!(
                    "has the key {key}; the accepted keys are {}",
                    INSTALL_FIELDS.join(", ")
                )));
            }
        };
        let Form::Str(text) = value else {
            return Err(fail(format!(
                "{key} must be a string, not {}",
                describe(&value)
            )));
        };
        if slot.replace(text).is_some() {
            return Err(fail(format!("{key} appears twice")));
        }
    }
    let name = name.ok_or_else(|| fail(format!("needs a :name, such as {example}")))?;
    let icon = icon.ok_or_else(|| fail(format!("needs an :icon, such as {example}")))?;
    let icon = Icon::read(root, &icon)?;
    InstallSettings::new(&name, short_name.as_deref(), icon).map(Some)
}

/// The `:lsg/favicon` key, which names the published site's browser-tab icons.
pub const FAVICON_KEY: &str = ":lsg/favicon";

/// The favicon files that a garden's `logseq/config.edn` names under its top-level
/// `:lsg/favicon` key, or `None` when it has none.
///
/// A garden without `config.edn`, and a config that cannot be read or parsed, have no
/// favicons; [`GardenSettings::read`] reports an unreadable config.
///
/// # Errors
///
/// Returns an error when the key is not a map, is empty, repeats, appears inside another entry,
/// holds an entry other than `:svg`, `:png`, `:ico` and `:apple-touch-icon`, repeats an entry,
/// holds a value that is not a string, or names a file that fails
/// [`crate::favicon::Favicon::read`].
pub fn read_favicon(root: impl AsRef<Path>) -> Result<Option<Favicons>, FaviconError> {
    match garden_config::read_text(root.as_ref()) {
        Ok(Some(text)) => parse_favicon(&text, root.as_ref()),
        Ok(None) | Err(_) => Ok(None),
    }
}

/// [`read_favicon`] from `config.edn` text; the paths are relative to `root`.
///
/// # Errors
///
/// As [`read_favicon`].
pub fn parse_favicon(text: &str, root: &Path) -> Result<Option<Favicons>, FaviconError> {
    let Ok(pairs) = garden_config::top_level(text) else {
        return Ok(None);
    };
    let fail = |problem: String| FaviconError { problem };
    let is_key = |form: &Form| matches!(form, Form::Atom(k) if k == FAVICON_KEY);
    let mut values = Vec::new();
    for (key, value) in pairs {
        if is_key(&key) {
            values.push(value);
        } else if let Form::Map(inner) = &value
            && inner.iter().any(|(key, _)| is_key(key))
        {
            let owner = match &key {
                Form::Atom(owner) => owner.clone(),
                other => describe(other),
            };
            return Err(fail(format!(
                "is a top-level key; it cannot sit inside {owner}"
            )));
        }
    }
    let value = match values.len() {
        0 => return Ok(None),
        1 => values.remove(0),
        _ => return Err(fail("appears more than once".into())),
    };
    let example = r#"{:svg "assets/favicon.svg" :png "assets/favicon-32.png" :ico "assets/favicon.ico" :apple-touch-icon "assets/apple-touch-icon.png"}"#;
    let accepted = Kind::ALL.map(Kind::key).join(", ");
    let Form::Map(entries) = value else {
        return Err(fail(format!(
            "must be a map, such as {example}, not {}",
            describe(&value)
        )));
    };
    let mut named: Vec<(Kind, String)> = Vec::new();
    for (key, value) in entries {
        let kind = match &key {
            Form::Atom(key) => Kind::from_key(key),
            _ => None,
        };
        let Some(kind) = kind else {
            return Err(fail(format!(
                "has the key {}; the accepted keys are {accepted}",
                describe(&key)
            )));
        };
        let Form::Str(path) = value else {
            return Err(fail(format!(
                "{} must be a string, not {}",
                kind.key(),
                describe(&value)
            )));
        };
        if named.iter().any(|(seen, _)| *seen == kind) {
            return Err(fail(format!("{} appears twice", kind.key())));
        }
        named.push((kind, path));
    }
    if named.is_empty() {
        return Err(fail(format!(
            "needs at least one of {accepted}, such as {example}"
        )));
    }
    let files = named
        .into_iter()
        .map(|(kind, path)| Favicon::read(root, kind, &path))
        .collect::<Result<Vec<_>, _>>()?;
    Favicons::new(files).map(Some)
}

/// The `:lsg/offline` key, which offers readers offline copies of the pages they open.
pub const OFFLINE_KEY: &str = ":lsg/offline";

/// The offline setting that a garden's `logseq/config.edn` holds under its top-level
/// `:lsg/offline` key: [`OfflineSetting::Absent`] when it has none.
///
/// A garden without `config.edn`, and a config that cannot be read or parsed, have no key;
/// [`GardenSettings::read`] reports an unreadable config.
///
/// # Errors
///
/// Returns an error when the value is not `true` or `false`, when the key repeats, or when it
/// sits inside another entry.
pub fn read_offline(root: impl AsRef<Path>) -> Result<OfflineSetting, OfflineError> {
    match garden_config::read_text(root.as_ref()) {
        Ok(Some(text)) => parse_offline(&text),
        Ok(None) | Err(_) => Ok(OfflineSetting::Absent),
    }
}

/// [`read_offline`] from `config.edn` text.
///
/// ```
/// use logseq_gardener_sdk::garden_settings::parse_offline;
/// use logseq_gardener_sdk::offline::OfflineSetting;
///
/// assert_eq!(parse_offline("{:lsg/offline true}"), Ok(OfflineSetting::On));
/// assert_eq!(parse_offline("{}"), Ok(OfflineSetting::Absent));
/// assert!(parse_offline(r#"{:lsg/offline "yes"}"#).is_err());
/// ```
///
/// # Errors
///
/// As [`read_offline`].
pub fn parse_offline(text: &str) -> Result<OfflineSetting, OfflineError> {
    let Ok(pairs) = garden_config::top_level(text) else {
        return Ok(OfflineSetting::Absent);
    };
    let fail = |problem: String| OfflineError { problem };
    let is_key = |form: &Form| matches!(form, Form::Atom(k) if k == OFFLINE_KEY);
    let mut values = Vec::new();
    for (key, value) in pairs {
        if is_key(&key) {
            values.push(value);
        } else if let Form::Map(inner) = &value
            && inner.iter().any(|(key, _)| is_key(key))
        {
            let owner = match &key {
                Form::Atom(owner) => owner.clone(),
                other => describe(other),
            };
            return Err(fail(format!(
                "is a top-level key; it cannot sit inside {owner}"
            )));
        }
    }
    let value = match values.len() {
        0 => return Ok(OfflineSetting::Absent),
        1 => values.remove(0),
        _ => return Err(fail("appears more than once".into())),
    };
    match &value {
        Form::Atom(atom) if atom == "true" => Ok(OfflineSetting::On),
        Form::Atom(atom) if atom == "false" => Ok(OfflineSetting::Off),
        other => Err(fail(format!(
            "must be true or false, not {}",
            describe(other)
        ))),
    }
}

/// The `:lsg/redirects` key, which maps old page names to current page titles so that
/// `lsg publish --redirect-old-urls` keeps the old names' readable URLs working.
pub const REDIRECTS_KEY: &str = ":lsg/redirects";

/// A `:lsg/redirects` value that cannot be used, or an entry the build cannot publish. The
/// build stops before it writes output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedirectsError {
    /// What is wrong, naming the entry when one is at fault.
    pub problem: String,
}

impl fmt::Display for RedirectsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "logseq/config.edn: {REDIRECTS_KEY} {}", self.problem)
    }
}

impl std::error::Error for RedirectsError {}

/// The `(old name, current title)` entries of a garden's top-level `:lsg/redirects` map, in
/// config order. Logseq ignores the key.
///
/// A garden without `config.edn`, a config without the key and `:lsg/redirects {}` list none.
/// A config that cannot be read or parsed also lists none; [`GardenSettings::read`] reports it.
///
/// # Errors
///
/// Returns an error when the value is not a map, an old name or a title is not a string, an
/// old name repeats, the key repeats, or the key sits inside another entry.
pub fn read_redirects(root: impl AsRef<Path>) -> Result<Vec<(String, String)>, RedirectsError> {
    match garden_config::read_text(root.as_ref()) {
        Ok(Some(text)) => parse_redirects(&text),
        Ok(None) | Err(_) => Ok(Vec::new()),
    }
}

/// [`read_redirects`] from `config.edn` text.
///
/// ```
/// use logseq_gardener_sdk::garden_settings::parse_redirects;
///
/// let entries = parse_redirects(r#"{:lsg/redirects {"Pear tart" "Pear-Tart"}}"#).unwrap();
/// assert_eq!(entries, [("Pear tart".to_owned(), "Pear-Tart".to_owned())]);
/// assert!(parse_redirects(r#"{:lsg/redirects {"Pear tart" :Pear-Tart}}"#).is_err());
/// ```
///
/// # Errors
///
/// As [`read_redirects`].
pub fn parse_redirects(text: &str) -> Result<Vec<(String, String)>, RedirectsError> {
    let Ok(pairs) = garden_config::top_level(text) else {
        return Ok(Vec::new());
    };
    let fail = |problem: String| RedirectsError { problem };
    let is_key = |form: &Form| matches!(form, Form::Atom(k) if k == REDIRECTS_KEY);
    let mut values = Vec::new();
    for (key, value) in pairs {
        if is_key(&key) {
            values.push(value);
        } else if let Form::Map(inner) = &value
            && inner.iter().any(|(key, _)| is_key(key))
        {
            let owner = match &key {
                Form::Atom(owner) => owner.clone(),
                other => describe(other),
            };
            return Err(fail(format!(
                "is a top-level key; it cannot sit inside {owner}"
            )));
        }
    }
    let value = match values.len() {
        0 => return Ok(Vec::new()),
        1 => values.remove(0),
        _ => return Err(fail("appears more than once".into())),
    };
    let example = r#"{"Old name" "Current-Title"}"#;
    let Form::Map(entries) = value else {
        return Err(fail(format!(
            "must be a map of old page names to current titles, such as {example}, not {}",
            describe(&value)
        )));
    };
    let mut redirects: Vec<(String, String)> = Vec::with_capacity(entries.len());
    for (old, current) in entries {
        let (Form::Str(old), Form::Str(current)) = (&old, &current) else {
            return Err(fail(format!(
                "entry {} {} must map a string to a string, such as {example}",
                describe(&old),
                describe(&current)
            )));
        };
        if redirects.iter().any(|(earlier, _)| earlier == old) {
            return Err(fail(format!("lists {old:?} more than once")));
        }
        redirects.push((old.clone(), current.clone()));
    }
    Ok(redirects)
}

/// `:a`, `:a and :b` or `:a, :b and :c`.
fn shipped_names() -> String {
    let names: Vec<String> = FirstParty::ALL
        .iter()
        .map(|plugin| format!(":{}", plugin.id()))
        .collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => "no plugins".to_owned(),
    }
}

/// How an error message shows a config value.
fn describe(form: &Form) -> String {
    match form {
        Form::Atom(atom) => atom.clone(),
        Form::Str(text) => format!("{text:?}"),
        Form::Map(_) => "a map".to_owned(),
        Form::Collection { vector: true, .. } => "a vector".to_owned(),
        Form::Collection { .. } => "a list or set".to_owned(),
        Form::Other => "a tagged or symbolic value".to_owned(),
    }
}

/// Resolve favorites through page titles and aliases, keeping config order.
///
/// `spellings` maps each title's and alias's [`lookup_key`] to the author's spelling,
/// which labels the favorite as Logseq does. A name listed twice keeps its first
/// position. Entries that name no page in the lookup return a diagnostic.
pub fn resolve_favorites<T: Clone + Ord>(
    favorites: &[String],
    lookup: &PageNameIndex<T>,
    spellings: &BTreeMap<String, String>,
) -> (Vec<Favorite<T>>, Vec<String>) {
    let mut seen = BTreeSet::new();
    let mut resolved = Vec::new();
    let mut diagnostics = Vec::new();
    for name in favorites {
        let key = lookup_key(name);
        if !seen.insert(key.clone()) {
            continue;
        }
        match lookup.candidates(name) {
            [page] => resolved.push(Favorite {
                page: page.clone(),
                title: spellings.get(&key).cloned().unwrap_or_else(|| name.clone()),
            }),
            [] => diagnostics.push(format!(
                "Favorite {name:?} names no published page; it is left out of the sidebar"
            )),
            _ => diagnostics.push(format!(
                "Favorite {name:?} names more than one published page; it is left out of the sidebar"
            )),
        }
    }
    (resolved, diagnostics)
}

/// Resolve `:default-home {:sidebar …}` names, keeping config order.
///
/// `"Contents"`, in any case, is the Contents card; other names resolve through page
/// titles and aliases like favorites. A name listed twice keeps its first position.
/// Entries that name no page in the lookup return a diagnostic.
pub fn resolve_sidebar<T: Clone + Ord>(
    names: &[String],
    lookup: &PageNameIndex<T>,
) -> (Vec<SidebarCard<T>>, Vec<String>) {
    let mut seen = BTreeSet::new();
    let mut resolved = Vec::new();
    let mut diagnostics = Vec::new();
    for name in names {
        let key = lookup_key(name);
        if !seen.insert(key.clone()) {
            continue;
        }
        if key == "contents" {
            resolved.push(SidebarCard::Contents);
            continue;
        }
        match lookup.candidates(name) {
            [page] => resolved.push(SidebarCard::Page(page.clone())),
            [] => diagnostics.push(format!(
                "Default sidebar page {name:?} names no published page; it is left out of the right sidebar"
            )),
            _ => diagnostics.push(format!(
                "Default sidebar page {name:?} names more than one published page; it is left out of the right sidebar"
            )),
        }
    }
    (resolved, diagnostics)
}

#[cfg(test)]
mod tests {
    #[test]
    fn live_plugins_name_manifests_inside_the_garden() {
        use super::parse_live_plugins;
        use std::fs;
        let root = std::env::temp_dir().join(format!("lsg-live-plugins-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("plugins/clear")).unwrap();
        fs::write(root.join("plugins/clear/lsg-plugin.json"), "{}").unwrap();
        let parse = |text: &str| parse_live_plugins(text, &root);
        let problem = |text: &str| parse(text).unwrap_err().to_string();

        assert_eq!(parse("{}").unwrap(), Vec::<std::path::PathBuf>::new());
        assert_eq!(
            parse("{:lsg/live-plugins []}").unwrap(),
            Vec::<std::path::PathBuf>::new()
        );
        assert_eq!(
            parse(r#"{:lsg/live-plugins ["plugins/clear/lsg-plugin.json"]}"#).unwrap(),
            [root.join("plugins/clear/lsg-plugin.json")]
        );
        assert!(
            problem(r#"{:lsg/live-plugins "plugins/clear/lsg-plugin.json"}"#)
                .contains(":lsg/live-plugins must be a vector")
        );
        assert!(problem("{:lsg/live-plugins [:clear]}").contains("entry :clear must be a string"));
        assert!(
            problem(r#"{:lsg/live-plugins ["/etc/lsg-plugin.json"]}"#)
                .contains("must be relative to the garden's folder")
        );
        assert!(
            problem(r#"{:lsg/live-plugins ["../x/lsg-plugin.json"]}"#)
                .contains(r#"entry "../x/lsg-plugin.json" must stay inside the garden's folder"#)
        );
        assert!(problem(r#"{:lsg/live-plugins ["plugins/clear/clear.mjs"]}"#).contains(".json"));
        assert!(
            problem(r#"{:lsg/live-plugins ["plugins/none/lsg-plugin.json"]}"#)
                .contains(r#"entry "plugins/none/lsg-plugin.json""#)
        );
        assert!(problem(r#"{:lsg/live-plugins ["plugins"]}"#).contains(".json"));
        assert!(problem(
            r#"{:lsg/live-plugins ["plugins/clear/lsg-plugin.json" "plugins/clear/lsg-plugin.json"]}"#
        )
        .contains("twice"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("plugins/clear"), root.join("plugins/linked"))
                .unwrap();
            assert!(
                problem(r#"{:lsg/live-plugins ["plugins/linked/lsg-plugin.json"]}"#)
                    .contains("passes through a symlink")
            );
            fs::create_dir_all(root.join("plugins/dir.json")).unwrap();
            assert!(
                problem(r#"{:lsg/live-plugins ["plugins/dir.json"]}"#)
                    .contains("is not a regular file")
            );
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn hierarchy_rows_default_to_logseq() {
        use super::{GardenSettings, HierarchyRows};
        let rows = |text: &str| GardenSettings::parse(text);
        assert_eq!(rows("{}").0.hierarchy_rows, HierarchyRows::Logseq);
        assert_eq!(
            rows("{:lsg/hierarchy-rows :with-files}").0.hierarchy_rows,
            HierarchyRows::WithFiles
        );
        assert_eq!(
            rows("{:lsg/hierarchy-rows :logseq}").0.hierarchy_rows,
            HierarchyRows::Logseq
        );
        let (settings, diagnostics) = rows("{:lsg/hierarchy-rows true}");
        assert_eq!(settings.hierarchy_rows, HierarchyRows::Logseq);
        assert_eq!(
            diagnostics,
            [":lsg/hierarchy-rows is neither :logseq nor :with-files; using :logseq"]
        );
    }

    #[test]
    fn the_journal_template_is_the_trimmed_name_logseq_reads() {
        let template = |text: &str| GardenSettings::parse(text).0.journal_template;
        assert_eq!(template("{}"), None);
        assert_eq!(
            template(r#"{:default-templates {:journals " Daily "}}"#),
            Some("Daily".to_owned())
        );
        assert_eq!(template(r#"{:default-templates {:journals ""}}"#), None);
        assert_eq!(template(r#"{:default-templates {:journals nil}}"#), None);
    }

    #[test]
    fn the_format_and_week_settings_follow_logseq() {
        let read = |text: &str| {
            let settings = GardenSettings::parse(text).0;
            (settings.preferred_format, settings.start_of_week)
        };
        assert_eq!(read("{}"), ("markdown".to_owned(), 6));
        assert_eq!(
            read("{:preferred-format :Org :start-of-week 0}"),
            ("org".to_owned(), 0)
        );
        assert_eq!(
            read(r#"{:preferred-format "Markdown" :start-of-week 3}"#),
            ("markdown".to_owned(), 3)
        );
        assert_eq!(
            read("{:preferred-format nil :start-of-week 7}"),
            ("markdown".to_owned(), 6)
        );
        assert_eq!(read(r#"{:start-of-week "1"}"#).1, 6);
    }

    #[test]
    fn the_task_settings_follow_logseq() {
        let tasks = |text: &str| {
            let settings = GardenSettings::parse(text).0;
            (settings.task_workflow, settings.timetracking)
        };
        assert_eq!(tasks("{}"), (TaskWorkflow::Now, true));
        assert_eq!(
            tasks("{:preferred-workflow :todo :feature/enable-timetracking? false}"),
            (TaskWorkflow::Todo, false)
        );
        assert_eq!(
            tasks("{:preferred-workflow :now :feature/enable-timetracking? true}"),
            (TaskWorkflow::Now, true)
        );
        assert_eq!(tasks(r#"{:preferred-workflow "NOW"}"#).0, TaskWorkflow::Now);
        assert_eq!(tasks("{:preferred-workflow nil}").0, TaskWorkflow::Now);
        assert_eq!(tasks("{:preferred-workflow :kanban}").0, TaskWorkflow::Todo);
        assert!(tasks("{:feature/enable-timetracking? nil}").1);
        let outdenting = |text| GardenSettings::parse(text).0.logical_outdenting;
        assert!(outdenting("{:editor/logical-outdenting? true}"));
        assert!(!outdenting("{:editor/logical-outdenting? false}"));
        assert!(!outdenting("{;; :editor/logical-outdenting? true\n}"));
        assert!(!outdenting("{}"));
        let days = |text: &str| GardenSettings::parse(text).0.scheduled_future_days;
        assert_eq!(days("{}"), 7);
        assert_eq!(days("{:scheduled/future-days 14}"), 14);
        assert_eq!(days("{:scheduled/future-days \"14\"}"), 7);
        assert_eq!(days("{:scheduled/future-days 1.5}"), 7);
        let seconds = |text: &str| GardenSettings::parse(text).0.clock_seconds;
        assert!(seconds("{}"));
        assert!(seconds(
            "{:logbook/settings {:enabled-in-timestamped-blocks false}}"
        ));
        assert!(!seconds(
            "{:logbook/settings {:with-second-support? false}}"
        ));
        assert!(seconds("{:logbook/settings {:with-second-support? true}}"));
    }

    use super::*;

    #[test]
    fn property_pages_are_on_unless_set_to_another_value() {
        let on = |text: &str| GardenSettings::parse(text).0.property_pages;
        assert!(on("{}"));
        assert!(on("{:property-pages/enabled? true}"));
        assert!(on("{:property-pages/enabled? nil}"));
        assert!(!on("{:property-pages/enabled? false}"));
        assert!(!on("{:property-pages/enabled? :no}"));
    }

    #[test]
    fn url_safe_page_names_are_off_unless_the_key_is_true() {
        let on = |text: &str| GardenSettings::parse(text).0.url_safe_page_names;
        assert!(!on("{}"));
        assert!(on("{:lsg/url-safe-page-names true}"));
        assert!(!on("{:lsg/url-safe-page-names false}"));
        let (settings, diagnostics) = GardenSettings::parse("{:lsg/url-safe-page-names :yes}");
        assert!(!settings.url_safe_page_names);
        assert_eq!(
            diagnostics,
            ["Language server setting :lsg/url-safe-page-names is not a boolean; using false"]
        );
    }

    #[test]
    fn reads_the_filename_format() {
        let format = |text: &str| GardenSettings::parse(text).0.filename_format;
        assert_eq!(
            format("{:file/name-format :triple-lowbar}"),
            FilenameFormat::TripleLowbar
        );
        assert_eq!(
            format("{:file/name-format :legacy}"),
            FilenameFormat::Legacy
        );
        assert_eq!(format("{}"), FilenameFormat::Legacy);
    }

    #[test]
    fn plugins_key_turns_on_first_party_plugins() {
        assert_eq!(
            parse_first_party("{:lsg/plugins [:podcast-episode]}"),
            Ok(vec![FirstParty::PodcastEpisode])
        );
        for text in [
            "{}",
            "{:lsg/plugins []}",
            "{:favorites [\"a\"]}",
            // The key inside a nested map is not the top-level key.
            "{:default-home {:lsg/plugins [:podcast-episode]}}",
            "{:lsg/plugins [:podcast-episode] :lsg/plugins []}",
            "not edn {",
        ] {
            assert_eq!(parse_first_party(text), Ok(Vec::new()), "{text}");
        }
    }

    #[test]
    fn plugin_check_keeps_usable_entries_and_collects_every_problem() {
        let check = check_first_party(
            r#"{:lsg/plugins [:sequence-header :podcast-epsiode "page-maturity" :page-maturity :sequence-header]}"#,
        );
        assert_eq!(
            check.plugins,
            [FirstParty::PageMaturity, FirstParty::SequenceHeader]
        );
        let problems: Vec<String> = check.problems.iter().map(ToString::to_string).collect();
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems[0].contains("names :podcast-epsiode, which lsg"));
        assert!(problems[1].contains("entry \"page-maturity\" must be a keyword"));
        assert!(problems[2].contains("names :sequence-header twice"));
        let not_vector = check_first_party("{:lsg/plugins :page-maturity}");
        assert!(not_vector.plugins.is_empty());
        assert_eq!(not_vector.problems.len(), 1);
        assert_eq!(
            check_first_party("{:favorites []}"),
            FirstPartyCheck::default()
        );
        // The publisher stops on the first problem, with the same text.
        assert_eq!(
            parse_first_party(r#"{:lsg/plugins [:podcast-epsiode "x"]}"#)
                .unwrap_err()
                .to_string(),
            problems[0]
        );
    }

    #[test]
    fn plugins_key_errors_name_the_file_entry_version_and_shipped_plugins() {
        let error = |text: &str| parse_first_party(text).unwrap_err().to_string();
        let version = format!("lsg {}", crate::VERSION);
        let unknown = error("{:lsg/plugins [:podcast-epsiode]}");
        assert_eq!(
            unknown,
            format!(
                "logseq/config.edn: :lsg/plugins names :podcast-epsiode, which {version} does not ship. It ships :ableton-set, :page-maturity, :podcast-episode and :sequence-header."
            )
        );
        let string = error(r#"{:lsg/plugins ["podcast-episode"]}"#);
        assert!(
            string.starts_with(
                "logseq/config.edn: :lsg/plugins entry \"podcast-episode\" must be a keyword"
            ) && string.contains(&version)
                && string.contains("such as :ableton-set."),
            "{string}"
        );
        let symbol = error("{:lsg/plugins [podcast-episode]}");
        assert!(
            symbol.contains("entry podcast-episode must be a keyword"),
            "{symbol}"
        );
        let repeated = error("{:lsg/plugins [:podcast-episode :podcast-episode]}");
        assert!(
            repeated.contains("names :podcast-episode twice") && repeated.contains(&version),
            "{repeated}"
        );
        for (text, shown) in [
            ("{:lsg/plugins :podcast-episode}", ":podcast-episode"),
            ("{:lsg/plugins #{:podcast-episode}}", "a list or set"),
            ("{:lsg/plugins {:podcast-episode true}}", "a map"),
        ] {
            let message = error(text);
            assert!(
                message.contains("must be a vector of keywords")
                    && message.contains(&format!("not {shown}"))
                    && message.starts_with("logseq/config.edn: "),
                "{message}"
            );
        }
        let nested = error("{:lsg/plugins [[:podcast-episode]]}");
        assert!(
            nested.contains("entry a vector must be a keyword"),
            "{nested}"
        );
    }

    #[test]
    fn reads_favorites_in_order_and_feature_flags() {
        let (settings, diagnostics) = GardenSettings::parse(
            r#"{:favorites ["tmux" "say \"hi\"" "Lazygit"]
               :feature/enable-journals? false
               ;; :feature/enable-flashcards? false
               :feature/enable-whiteboards? false}"#,
        );
        assert!(diagnostics.is_empty());
        assert_eq!(settings.favorites, ["tmux", "say \"hi\"", "Lazygit"]);
        assert_eq!(
            settings.features,
            FeatureFlags {
                journals: false,
                flashcards: true,
                whiteboards: false
            }
        );
    }

    /// The defaults a config gets: a config that names no journal default queries has none.
    fn parsed_default() -> GardenSettings {
        GardenSettings {
            journal_queries: Some(Vec::new()),
            ..GardenSettings::default()
        }
    }

    #[test]
    fn malformed_values_use_defaults_with_diagnostics() {
        let (settings, diagnostics) =
            GardenSettings::parse(r#"{:favorites ["ok" :keyword] :feature/enable-journals? 1}"#);
        assert_eq!(settings, parsed_default());
        assert_eq!(diagnostics.len(), 2);
        let (settings, diagnostics) = GardenSettings::parse("[1 2]");
        assert_eq!(settings, parsed_default());
        assert!(diagnostics[0].contains("EDN map"));
        assert_eq!(GardenSettings::parse("{}").0, parsed_default());
    }

    #[test]
    fn reads_journal_formats_with_fallbacks() {
        let (settings, diagnostics) = GardenSettings::parse(
            r#"{:journal/page-title-format "yyyy-MM-dd EEE" :journal/file-name-format "yyyy_MM_dd"}"#,
        );
        assert!(diagnostics.is_empty());
        assert_eq!(settings.journal_title_format, "yyyy-MM-dd EEE");
        let (settings, diagnostics) =
            GardenSettings::parse(r#"{:journal/page-title-format "E, MM/dd/yyyy"}"#);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert_eq!(settings.journal_title_format, "E, MM/dd/yyyy");
        let (settings, diagnostics) = GardenSettings::parse(
            r#"{:journal/page-title-format "yyyy QQQ" :journal/file-name-format :yyyy}"#,
        );
        assert_eq!(settings, parsed_default());
        assert!(diagnostics[0].contains(":journal/page-title-format"));
        assert!(diagnostics[1].contains(":journal/file-name-format"));
    }

    #[test]
    fn reads_date_formatter_when_title_format_is_missing() {
        let title = |text: &str| {
            let (settings, diagnostics) = GardenSettings::parse(text);
            (settings.journal_title_format, diagnostics)
        };
        assert_eq!(
            title(r#"{:date-formatter "yyyy-MM-dd"}"#),
            ("yyyy-MM-dd".to_owned(), vec![])
        );
        for text in [
            r#"{:date-formatter "yyyy-MM-dd" :journal/page-title-format "E, MM/dd/yyyy"}"#,
            r#"{:journal/page-title-format "E, MM/dd/yyyy" :date-formatter "yyyy-MM-dd"}"#,
        ] {
            assert_eq!(title(text), ("E, MM/dd/yyyy".to_owned(), vec![]), "{text}");
        }
        assert_eq!(
            title(r#"{:journal/page-title-format nil :date-formatter "yyyy-MM-dd"}"#),
            ("yyyy-MM-dd".to_owned(), vec![])
        );
        let (format, diagnostics) = title(r#"{:date-formatter "yyyy QQQ"}"#);
        assert_eq!(format, DEFAULT_TITLE_FORMAT);
        assert!(
            diagnostics[0].contains(":date-formatter"),
            "{diagnostics:?}"
        );
        // The newer key hides the older one even when lsg can't use the newer pattern.
        let (format, diagnostics) =
            title(r#"{:journal/page-title-format "yyyy QQQ" :date-formatter "yyyy-MM-dd"}"#);
        assert_eq!(format, DEFAULT_TITLE_FORMAT);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].contains(":journal/page-title-format"));
    }

    #[test]
    fn reads_bracket_setting() {
        assert!(GardenSettings::parse("{}").0.show_brackets);
        assert!(
            GardenSettings::parse("{;; :ui/show-brackets? false\n}")
                .0
                .show_brackets
        );
        let (settings, diagnostics) = GardenSettings::parse("{:ui/show-brackets? false}");
        assert!(!settings.show_brackets && diagnostics.is_empty());
        assert!(
            GardenSettings::parse("{:ui/show-brackets? true}")
                .0
                .show_brackets
        );
        let (settings, diagnostics) = GardenSettings::parse(r#"{:ui/show-brackets? "no"}"#);
        assert!(settings.show_brackets);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].contains(":ui/show-brackets?"));
    }

    #[test]
    fn reads_the_default_home_page_and_leaves_out_a_blank_one() {
        let (settings, _) = GardenSettings::parse(r#"{:default-home {:page " lsg "}}"#);
        assert_eq!(settings.home_page.as_deref(), Some("lsg"));
        for text in [
            r#"{:default-home {:page ""}}"#,
            r#"{:default-home {:page 1}}"#,
            r#"{:default-home {}}"#,
            "{}",
        ] {
            assert_eq!(GardenSettings::parse(text).0.home_page, None, "{text}");
        }
    }

    #[test]
    fn reads_default_sidebar_as_string_or_vector() {
        let (settings, diagnostics) =
            GardenSettings::parse(r#"{:default-home {:page "x" :sidebar ["Contents" "tmux"]}}"#);
        assert!(diagnostics.is_empty());
        assert_eq!(settings.sidebar, ["Contents", "tmux"]);
        assert_eq!(settings.home_page.as_deref(), Some("x"));
        let (settings, _) = GardenSettings::parse(r#"{:default-home {:sidebar "Contents"}}"#);
        assert_eq!(settings.sidebar, ["Contents"]);
        assert!(
            GardenSettings::parse(
                r#"{;; :default-home {:sidebar "Contents"}
            }"#
            )
            .0
            .sidebar
            .is_empty()
        );
        let (settings, diagnostics) = GardenSettings::parse(r#"{:default-home {:sidebar 1}}"#);
        assert!(settings.sidebar.is_empty());
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn reads_graph_settings_forces_and_the_graph_shortcut() {
        let (srs, _) =
            GardenSettings::parse("{:srs/initial-interval 2 :srs/learning-fraction 1.5}");
        assert_eq!(srs.srs.initial_interval, 2.0);
        assert_eq!(srs.srs.learning_fraction, 0.5);
        let (settings, diagnostics) = GardenSettings::parse("{}");
        assert_eq!(settings.graph, GraphSettings::default());
        assert!(!settings.graph.journals && !settings.graph.orphan_pages);
        assert_eq!(
            (
                settings.forces.link_distance,
                settings.forces.charge_strength,
                settings.forces.charge_range
            ),
            (70, -600, 600)
        );
        assert!(settings.graph_shortcut && diagnostics.is_empty());
        let (settings, diagnostics) = GardenSettings::parse(
            "{:graph/settings {:journal? true :orphan-pages? true :builtin-pages? false :excluded-pages? true}
              :graph/forcesettings {:link-dist 120 :charge-strength -300 :charge-range 900}
              :shortcuts {:go/graph-view false :go/home \"g h\"}}",
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(settings.graph.journals && settings.graph.orphan_pages);
        assert!(!settings.graph.builtin_pages && settings.graph.excluded_pages);
        assert_eq!(
            (
                settings.forces.link_distance,
                settings.forces.charge_strength,
                settings.forces.charge_range
            ),
            (120, -300, 900)
        );
        assert!(!settings.graph_shortcut);
    }

    #[test]
    fn malformed_graph_settings_keep_defaults_with_diagnostics() {
        let (settings, diagnostics) = GardenSettings::parse(
            "{:graph/settings {:journal? \"yes\"} :graph/forcesettings {:link-dist 1.5} :shortcuts {:go/graph-view \"g g\"}}",
        );
        assert!(!settings.graph.journals);
        assert_eq!(settings.forces.link_distance, 70);
        assert!(settings.graph_shortcut);
        assert_eq!(
            diagnostics,
            [
                "Graph setting :journal? is not a boolean; using false",
                "Graph setting :link-dist is not a whole number; using 70",
            ]
        );
        let (_, diagnostics) = GardenSettings::parse("{:graph/settings [true]}");
        assert_eq!(
            diagnostics,
            ["Graph setting :graph/settings is not a map; using defaults"]
        );
    }

    #[test]
    fn reads_both_all_pages_public_keys() {
        let all = |text: &str| GardenSettings::parse(text).0.all_pages_public;
        assert!(!all("{}"));
        assert!(!all("{;; :publishing/all-pages-public? true\n}"));
        assert!(!all("{:publishing/all-pages-public? false}"));
        assert!(!all("{:all-pages-public? nil}"));
        assert!(all("{:publishing/all-pages-public? true}"));
        assert!(all("{:all-pages-public? true}"));
        // Logseq's export falls back to the older key whenever the newer one is not true.
        assert!(all(
            "{:publishing/all-pages-public? false :all-pages-public? true}"
        ));
        assert!(all(
            "{:all-pages-public? false :publishing/all-pages-public? true}"
        ));
        assert!(!all("{:nested {:publishing/all-pages-public? true}}"));
        let (settings, diagnostics) =
            GardenSettings::parse(r#"{:publishing/all-pages-public? "yes"}"#);
        assert!(!settings.all_pages_public);
        assert_eq!(
            diagnostics,
            ["Publishing setting :publishing/all-pages-public? is not a boolean; using false"]
        );
    }

    #[test]
    fn missing_config_gives_defaults_with_every_page_public() {
        let root = std::env::temp_dir().join(format!("lsg-settings-{}", std::process::id()));
        assert_eq!(
            GardenSettings::read(&root),
            (
                GardenSettings {
                    all_pages_public: true,
                    ..GardenSettings::default()
                },
                Vec::new()
            )
        );
    }

    fn install_garden() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "lsg-install-key-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(root.join("assets")).unwrap();
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
        png.extend(b"IHDR");
        png.extend(512u32.to_be_bytes());
        png.extend(512u32.to_be_bytes());
        std::fs::write(root.join("assets/app-icon.png"), png).unwrap();
        root
    }

    fn install(text: &str) -> Result<Option<InstallSettings>, InstallError> {
        parse_install(text, &install_garden())
    }

    #[test]
    fn install_key_reads_names_and_icon() {
        let settings = install(
            r#"{:lsg/install {:name "Ghost in the Patch" :short-name "GitP" :icon "assets/app-icon.png"}}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(settings.name(), "Ghost in the Patch");
        assert_eq!(settings.short_name(), "GitP");
        assert_eq!(settings.icon().side(), 512);
        // A name of exactly 12 characters needs no short name.
        let twelve =
            install(r#"{:lsg/install {:name "Twelve chars" :icon "assets/app-icon.png"}}"#)
                .unwrap()
                .unwrap();
        assert_eq!(twelve.short_name(), "Twelve chars");
    }

    #[test]
    fn an_absent_key_or_unreadable_config_is_not_installable() {
        for text in ["{}", r#"{:favorites ["a"]}"#, "not edn {"] {
            assert_eq!(install(text), Ok(None), "{text}");
        }
        assert_eq!(read_install(install_garden()), Ok(None));
    }

    #[test]
    fn install_key_errors_name_the_file_the_key_and_the_problem() {
        let icon = r#":icon "assets/app-icon.png""#;
        let cases = [
            (
                format!(r#"{{:lsg/install {{:name "Notes" :shortname "N" {icon}}}}}"#),
                ":shortname",
                Some(":name, :short-name, :icon"),
            ),
            (
                format!(r#"{{:lsg/install {{{icon}}}}}"#),
                "needs a :name",
                None,
            ),
            (
                r#"{:lsg/install {:name "Notes"}}"#.to_owned(),
                "needs an :icon",
                None,
            ),
            (r#"{:lsg/install true}"#.to_owned(), "must be a map", None),
            (
                r#"{:lsg/install [:name]}"#.to_owned(),
                "must be a map",
                None,
            ),
            (
                format!(r#"{{:lsg/install {{:name :notes {icon}}}}}"#),
                ":name must be a string",
                None,
            ),
            (
                r#"{:lsg/install {:name "N" :icon {:path "x"}}}"#.to_owned(),
                ":icon must be a string",
                None,
            ),
            (
                format!(r#"{{:lsg/install {{:name "N" :name "M" {icon}}}}}"#),
                ":name appears twice",
                None,
            ),
            (
                format!(r#"{{:lsg/install {{:name "Logseq Gardener Documentation" {icon}}}}}"#),
                "add a :short-name of at most 12 characters",
                None,
            ),
            (
                format!(r#"{{:default-home {{:lsg/install {{:name "N" {icon}}}}}}}"#),
                "cannot sit inside :default-home",
                None,
            ),
            (
                format!(
                    r#"{{:lsg/install {{:name "N" {icon}}} :lsg/install {{:name "N" {icon}}}}}"#
                ),
                "more than once",
                None,
            ),
            (
                r#"{:lsg/install {:name "N" :icon "../icon.png"}}"#.to_owned(),
                "inside the garden folder",
                None,
            ),
        ];
        for (text, problem, keys) in cases {
            let error = install(&text).unwrap_err().to_string();
            assert!(
                error.starts_with("logseq/config.edn: :lsg/install "),
                "{text}: {error}"
            );
            assert!(error.contains(problem), "{text}: {error}");
            if let Some(keys) = keys {
                assert!(error.contains(keys), "{error}");
            }
        }
    }

    #[test]
    fn property_pages_excludelist_reads_keywords_in_lower_case() {
        let (settings, diagnostics) =
            GardenSettings::parse("{:property-pages/excludelist #{:Rating :type}}");
        let mut keys = settings.property_pages_excluded;
        keys.sort();
        assert_eq!(keys, ["rating", "type"]);
        assert!(diagnostics.is_empty());
        assert!(
            GardenSettings::parse("{}")
                .0
                .property_pages_excluded
                .is_empty()
        );
    }

    #[test]
    fn comma_separated_properties_read_keywords_in_lower_case() {
        let (settings, diagnostics) =
            GardenSettings::parse("{:property/separated-by-commas #{:Authors :type}}");
        let mut keys = settings.comma_separated_properties;
        keys.sort();
        assert_eq!(keys, ["authors", "type"]);
        assert!(diagnostics.is_empty());
        let (default, _) = GardenSettings::parse("{}");
        assert!(default.comma_separated_properties.is_empty());
        let (invalid, diagnostics) =
            GardenSettings::parse(r#"{:property/separated-by-commas ["authors"]}"#);
        assert!(invalid.comma_separated_properties.is_empty());
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn offline_key_reads_true_false_and_absent() {
        assert_eq!(parse_offline("{:lsg/offline true}"), Ok(OfflineSetting::On));
        assert_eq!(
            parse_offline("{:lsg/offline false}"),
            Ok(OfflineSetting::Off)
        );
        for text in ["{}", r#"{:favorites ["a"]}"#, "not edn {"] {
            assert_eq!(parse_offline(text), Ok(OfflineSetting::Absent), "{text}");
        }
        assert_eq!(read_offline(install_garden()), Ok(OfflineSetting::Absent));
        // The key is independent of :lsg/install.
        assert_eq!(
            parse_offline(r#"{:lsg/install {:name "N" :icon "i.png"} :lsg/offline true}"#),
            Ok(OfflineSetting::On)
        );
    }

    #[test]
    fn offline_key_errors_name_the_file_the_key_and_the_problem() {
        let cases = [
            (
                r#"{:lsg/offline "yes"}"#,
                r#"must be true or false, not "yes""#,
            ),
            ("{:lsg/offline 1}", "must be true or false, not 1"),
            ("{:lsg/offline nil}", "must be true or false, not nil"),
            (
                "{:lsg/offline {:on true}}",
                "must be true or false, not a map",
            ),
            (
                "{:lsg/offline [true]}",
                "must be true or false, not a vector",
            ),
            (
                "{:default-home {:lsg/offline true}}",
                "is a top-level key; it cannot sit inside :default-home",
            ),
            (
                "{:lsg/offline true :lsg/offline false}",
                "appears more than once",
            ),
        ];
        for (text, problem) in cases {
            let error = parse_offline(text).unwrap_err().to_string();
            assert_eq!(
                error,
                format!("logseq/config.edn: :lsg/offline {problem}"),
                "{text}"
            );
        }
    }

    #[test]
    fn redirects_key_reads_a_map_of_strings_in_config_order() {
        assert_eq!(parse_redirects("{}"), Ok(Vec::new()));
        assert_eq!(parse_redirects("{:lsg/redirects {}}"), Ok(Vec::new()));
        assert_eq!(
            parse_redirects(
                r#"{:lsg/redirects {"Pear tart" "Pear-Tart" "Dec 18th, 2026" "2026-12-18"}}"#
            ),
            Ok(vec![
                ("Pear tart".to_owned(), "Pear-Tart".to_owned()),
                ("Dec 18th, 2026".to_owned(), "2026-12-18".to_owned()),
            ])
        );
    }

    #[test]
    fn redirects_key_errors_name_the_file_the_key_and_the_entry() {
        let cases = [
            (
                r#"{:lsg/redirects ["Old" "New"]}"#,
                r#"must be a map of old page names to current titles, such as {"Old name" "Current-Title"}, not a vector"#,
            ),
            (
                r#"{:lsg/redirects {"Old" :New}}"#,
                r#"entry "Old" :New must map a string to a string, such as {"Old name" "Current-Title"}"#,
            ),
            (
                r#"{:lsg/redirects {:Old "New"}}"#,
                r#"entry :Old "New" must map a string to a string, such as {"Old name" "Current-Title"}"#,
            ),
            (
                r#"{:lsg/redirects {"Old" "New" "Old" "Newer"}}"#,
                r#"lists "Old" more than once"#,
            ),
            (
                r#"{:default-home {:lsg/redirects {"Old" "New"}}}"#,
                "is a top-level key; it cannot sit inside :default-home",
            ),
            (
                "{:lsg/redirects {} :lsg/redirects {}}",
                "appears more than once",
            ),
        ];
        for (text, problem) in cases {
            let error = parse_redirects(text).unwrap_err().to_string();
            assert_eq!(
                error,
                format!("logseq/config.edn: :lsg/redirects {problem}"),
                "{text}"
            );
        }
    }

    #[test]
    fn favicon_key_reads_its_files_and_reports_each_problem() {
        let root = install_garden();
        std::fs::write(
            root.join("assets/favicon.svg"),
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
        )
        .unwrap();
        let favicons = parse_favicon(
            r#"{:lsg/favicon {:svg "assets/favicon.svg" :apple-touch-icon "assets/app-icon.png"}}"#,
            &root,
        )
        .unwrap()
        .unwrap();
        assert_eq!(favicons.files().len(), 2);
        assert!(favicons.has_touch_icon());
        for text in [
            "{}",
            "{:lsg/install {:name \"N\" :icon \"i.png\"}}",
            "not edn {",
        ] {
            assert_eq!(parse_favicon(text, &root), Ok(None), "{text}");
        }
        assert_eq!(read_favicon(&root), Ok(None));
        let svg = r#":svg "assets/favicon.svg""#;
        for (text, part) in [
            (r#"{:lsg/favicon true}"#.to_owned(), "must be a map"),
            (
                r#"{:lsg/favicon {}}"#.to_owned(),
                "needs at least one of :ico, :png, :svg, :apple-touch-icon",
            ),
            (
                r#"{:lsg/favicon {:icon "a.png"}}"#.to_owned(),
                "has the key :icon; the accepted keys are :ico, :png, :svg, :apple-touch-icon",
            ),
            (
                r#"{:lsg/favicon {"svg" "a.svg"}}"#.to_owned(),
                "has the key \"svg\"",
            ),
            (
                r#"{:lsg/favicon {:svg :a}}"#.to_owned(),
                ":svg must be a string",
            ),
            (
                format!("{{:lsg/favicon {{{svg} {svg}}}}}"),
                ":svg appears twice",
            ),
            (
                format!("{{:lsg/favicon {{{svg}}} :lsg/favicon {{{svg}}}}}"),
                "appears more than once",
            ),
            (
                format!("{{:default-home {{:lsg/favicon {{{svg}}}}}}}"),
                "cannot sit inside :default-home",
            ),
            (
                r#"{:lsg/favicon {:ico "assets/favicon.svg"}}"#.to_owned(),
                ":ico \"assets/favicon.svg\": the file is not an ICO image",
            ),
        ] {
            let error = parse_favicon(&text, &root).unwrap_err().to_string();
            assert!(
                error.starts_with("logseq/config.edn: :lsg/favicon "),
                "{error}"
            );
            assert!(error.contains(part), "{text}: {error}");
        }
    }
}
