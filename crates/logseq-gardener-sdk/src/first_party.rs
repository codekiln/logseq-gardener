//! The plugins that ship inside `lsg`, which a garden turns on with `:lsg/plugins` in its
//! `logseq/config.edn`.
//!
//! Each plugin is one [`FirstParty`] variant, so no code past reading the key can hold an
//! unknown plugin name. A variant gives the plugin's manifest, whose module and stylesheets are
//! compiled into the SDK from `plugins/<id>/`, and its build step. The manifest passes the same
//! checks as a `--plugin` manifest ([`crate::plugins`]) and reports the `lsg` version as its
//! own. A build step chooses its pages by their authored properties and `logseq-entity::` types
//! and contributes page metadata for its browser module; nothing names a garden's pages.
//!
//! ```
//! use logseq_gardener_sdk::first_party::FirstParty;
//!
//! let plugin = FirstParty::from_id("podcast-episode").unwrap();
//! let manifest = plugin.manifest();
//! assert_eq!(manifest.version, logseq_gardener_sdk::VERSION);
//! assert!(manifest.module.is_some());
//! ```
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Map, Value};

use crate::contributions::{BuildPlugin, Contribution, METADATA_LIMIT};
use crate::entity_types::has_entity_type;
use crate::garden::GardenDocument;
use crate::page_names::{PageNameIndex, lookup_key};
use crate::page_sequence::{Direction, neighbour};
use crate::plugins::{PluginFile, PluginManifest, PluginSource, check_manifest, check_relative};
use crate::publication::PluginView;

/// A plugin that ships inside `lsg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FirstParty {
    /// `ableton-set`: an Ableton Live Set page as a track view, one column per track, with
    /// group columns holding their tracks.
    AbletonSet,
    /// `page-maturity`: the Seedling, Budding or Evergreen stage that a page's `maturity::`
    /// property names, as a label under the page title.
    PageMaturity,
    /// `podcast-episode`: a player that keeps an episode's recording playing across pages, and
    /// chapter headings, timestamp-led chapter bullets and dialogue lines that seek it.
    PodcastEpisode,
    /// `sequence-header`: the previous and next pages that `prev::` and `next::` name, as links
    /// in the header.
    SequenceHeader,
}

/// A layer of `lsg` that a first-party plugin can have code in. One `:lsg/plugins` entry turns
/// on every part the plugin has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    /// A browser module and build step in the published site.
    Site,
    /// Rust code in `lsg lsp` that adds to the server's answers.
    Server,
    /// A Lua module in the Neovim plugin, `lua/lsg/plugins/<id>.lua` with `-` as `_`.
    Neovim,
}

impl Part {
    /// The part's name in the `lsg/plugins` notification.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Site => "site",
            Self::Server => "server",
            Self::Neovim => "neovim",
        }
    }
}

/// One file of a plugin's folder, compiled in.
struct Embedded {
    path: &'static str,
    contents: &'static [u8],
}

macro_rules! embedded {
    ($id:literal, $($file:literal),+) => {
        &[$(Embedded {
            path: $file,
            contents: include_bytes!(concat!("../plugins/", $id, "/", $file)),
        }),+]
    };
}

const ABLETON_SET: &[Embedded] = embedded!(
    "ableton-set",
    "lsg-plugin.json",
    "ableton-set.mjs",
    "ableton-set.css"
);

const PAGE_MATURITY: &[Embedded] = embedded!(
    "page-maturity",
    "lsg-plugin.json",
    "page-maturity.mjs",
    "page-maturity.css"
);

const PODCAST_EPISODE: &[Embedded] = embedded!(
    "podcast-episode",
    "lsg-plugin.json",
    "podcast-episode.mjs",
    "podcast-episode.css"
);

const SEQUENCE_HEADER: &[Embedded] = embedded!(
    "sequence-header",
    "lsg-plugin.json",
    "sequence-header.mjs",
    "sequence-header.css"
);

impl FirstParty {
    /// Every first-party plugin, in id order.
    pub const ALL: [Self; 4] = [
        Self::AbletonSet,
        Self::PageMaturity,
        Self::PodcastEpisode,
        Self::SequenceHeader,
    ];

    /// The plugin's id, which is also its `:lsg/plugins` keyword without the colon.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::AbletonSet => "ableton-set",
            Self::PageMaturity => "page-maturity",
            Self::PodcastEpisode => "podcast-episode",
            Self::SequenceHeader => "sequence-header",
        }
    }

    /// The plugin with this id.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|plugin| plugin.id() == id)
    }

    /// What the plugin does, in one line for help text.
    #[must_use]
    pub fn summary(self) -> &'static str {
        match self {
            Self::AbletonSet => {
                "shows an Ableton Live Set page as a track view: one column per track with its type, routing, monitor and arm state and devices"
            }
            Self::PageMaturity => {
                "shows the Seedling, Budding or Evergreen stage that a page's maturity:: property names as a label under the page title"
            }
            Self::PodcastEpisode => {
                "keeps a podcast episode's recording playing across pages; chapter timestamps and dialogue timestamps seek it"
            }
            Self::SequenceHeader => {
                "shows the previous and next pages that prev:: and next:: name as links in the header"
            }
        }
    }

    /// The parts the plugin has, in the order of [`Part`]. A layer where the plugin has no
    /// part behaves as if the plugin were off.
    #[must_use]
    pub fn parts(self) -> &'static [Part] {
        match self {
            Self::PageMaturity | Self::PodcastEpisode => &[Part::Site, Part::Server, Part::Neovim],
            Self::AbletonSet | Self::SequenceHeader => &[Part::Site],
        }
    }

    /// Whether the plugin has `part`.
    #[must_use]
    pub fn has(self, part: Part) -> bool {
        self.parts().contains(&part)
    }

    /// The `workspace/executeCommand` name of the plugin's server part: `lsg.` and the id in
    /// camel case, such as `lsg.pageMaturity`.
    #[must_use]
    pub fn command(self) -> String {
        let mut name = String::from("lsg.");
        let mut upper = false;
        for c in self.id().chars() {
            if c == '-' {
                upper = true;
            } else if upper {
                name.push(c.to_ascii_uppercase());
                upper = false;
            } else {
                name.push(c);
            }
        }
        name
    }

    fn files(self) -> &'static [Embedded] {
        match self {
            Self::AbletonSet => ABLETON_SET,
            Self::PageMaturity => PAGE_MATURITY,
            Self::PodcastEpisode => PODCAST_EPISODE,
            Self::SequenceHeader => SEQUENCE_HEADER,
        }
    }

    /// The plugin's checked manifest with its module and stylesheets, and the `lsg` version as
    /// its version.
    ///
    /// # Panics
    ///
    /// Panics when an embedded manifest fails the manifest checks; a unit test runs every
    /// embedded manifest through them.
    #[must_use]
    pub fn manifest(self) -> PluginManifest {
        let files = self.files();
        let text = files
            .iter()
            .find(|file| file.path == "lsg-plugin.json")
            .map(|file| file.contents)
            .expect("every first-party plugin has a manifest");
        let mut value: Value =
            serde_json::from_slice(text).expect("embedded manifests are JSON objects");
        value["version"] = Value::String(crate::VERSION.to_owned());
        let read = |relative: &str, extensions: &[&str]| {
            check_relative(relative, extensions)?;
            files
                .iter()
                .find(|file| file.path == relative)
                .map(|file| PluginFile {
                    path: relative.to_owned(),
                    contents: file.contents.to_vec(),
                })
                .ok_or_else(|| format!("path {relative:?} is not a file of this plugin"))
        };
        let manifest = check_manifest(&value.to_string(), PluginSource::FirstParty(self), &read)
            .unwrap_or_else(|problem| panic!("first-party plugin {}: {problem}", self.id()));
        assert_eq!(
            manifest.id,
            self.id(),
            "a first-party manifest has its own id"
        );
        PluginManifest {
            build: Some(crate::plugins::BuildStep::InProcess(self)),
            ..manifest
        }
    }

    /// The plugin's build step for one publication, with the diagnostics it found while
    /// choosing its pages.
    #[must_use]
    pub fn build_step(self, inputs: &FirstPartyInputs<'_>) -> FirstPartyStep {
        match self {
            Self::AbletonSet => ableton_set(inputs),
            Self::PageMaturity => page_maturity(inputs),
            Self::PodcastEpisode => podcast_episode(inputs),
            Self::SequenceHeader => sequence_header(inputs),
        }
    }
}

/// What a first-party build step reads from a publication besides its view: the published
/// pages' authored properties and outlines, how names resolve, and where assets are published.
pub struct FirstPartyInputs<'a> {
    /// The published pages and journals the step chooses from, as `(title, route, document)`:
    /// every one when a site is prepared, or only the edited page when the live view draws it.
    pub pages: &'a [(String, String, &'a GardenDocument)],
    /// Any published page's or journal's document, by route, for a step that reads pages
    /// besides the ones it chooses from, such as the pages a Set embeds.
    pub document: &'a dyn Fn(&str) -> Option<&'a GardenDocument>,
    /// The published pages by title and alias, each found as its route.
    pub names: &'a PageNameIndex<String>,
    /// Each published route's page title.
    pub routes: &'a BTreeMap<String, String>,
    /// The lower-case property names the garden hides with `:block-hidden-properties`.
    pub hidden_properties: &'a [String],
    /// The identity a written page name or alias selects, compared to match entity types.
    pub resolve: &'a dyn Fn(&str) -> String,
    /// The published URL, relative to the site root, of a local asset that a document links
    /// to, given the document's garden-relative path and the link's destination; `None` when
    /// the link names no publishable asset.
    pub asset_url: &'a dyn Fn(&Path, &str) -> Option<String>,
}

/// A first-party build step and the diagnostics found while preparing it.
pub struct FirstPartyStep {
    /// The step, run with the other build plugins.
    pub plugin: Arc<dyn BuildPlugin>,
    /// `(garden-relative source, message)` for each page the plugin could not serve.
    pub diagnostics: Vec<(PathBuf, String)>,
    /// The `source-block-<offset>` anchors that the step's metadata names, by page route, which
    /// those pages must carry so the browser module can find the blocks.
    pub anchors: BTreeMap<String, BTreeSet<usize>>,
    /// The metadata the step chose for each page, by page id, as the plugin contributes it for
    /// each page in its view.
    pub metadata: Vec<(String, Map<String, Value>)>,
}

impl FirstPartyStep {
    /// A step whose metadata is decided while it is prepared, with its diagnostics and anchors.
    fn prepared(
        plugin: FirstParty,
        entries: Vec<(String, Map<String, Value>)>,
        diagnostics: Vec<(PathBuf, String)>,
        anchors: BTreeMap<String, BTreeSet<usize>>,
    ) -> Self {
        Self {
            plugin: Arc::new(PreparedMetadata {
                id: plugin.id(),
                entries: entries.clone(),
            }),
            diagnostics,
            anchors,
            metadata: entries,
        }
    }
}

/// A build step whose metadata is decided while it is prepared: it returns one metadata
/// contribution for each page it chose that is in the view.
struct PreparedMetadata {
    id: &'static str,
    entries: Vec<(String, Map<String, Value>)>,
}

impl BuildPlugin for PreparedMetadata {
    fn id(&self) -> &str {
        self.id
    }
    fn contribute(&self, view: &PluginView<'_>) -> Result<Vec<Contribution>, String> {
        Ok(self
            .entries
            .iter()
            .filter(|(page_id, _)| view.publication().page(page_id).is_some())
            .map(|(page_id, values)| Contribution::Metadata {
                page_id: page_id.clone(),
                values: values.clone(),
            })
            .collect())
    }
}

/// `ableton-set`: each published page typed [`crate::ableton_set::SET_TYPE`] gets `title`, the
/// [`crate::ableton_set::SET_SETTINGS`] its heading states, and `tracks`: the published group
/// and track pages it embeds, in page order. A typed page that embeds none gets no entry and
/// one diagnostic.
fn ableton_set(inputs: &FirstPartyInputs<'_>) -> FirstPartyStep {
    use crate::ableton_set::{SET_SETTINGS, SET_TYPE, heading};
    let set = AbletonSet { inputs };
    let mut entries = Vec::new();
    let mut diagnostics = Vec::new();
    for (title, route, document) in inputs.pages {
        let properties = crate::query::leading_properties(document);
        if !has_entity_type(&properties, SET_TYPE, inputs.resolve) {
            continue;
        }
        let source = &document.relative_path;
        let tracks = set.tracks(document, &mut vec![route.as_str()]);
        if tracks.is_empty() {
            diagnostics.push((
                source.clone(),
                format!(
                    "ableton-set: the page is a {SET_TYPE} and embeds no published track or group page, so it has no track view"
                ),
            ));
            continue;
        }
        let found = heading(&document.parsed.blocks);
        let mut values = Map::new();
        values.insert(
            "title".to_owned(),
            Value::String(
                found
                    .as_ref()
                    .map(|heading| heading.title.clone())
                    .filter(|title| !title.is_empty())
                    .unwrap_or_else(|| title.clone()),
            ),
        );
        if let Some(found) = &found {
            for key in SET_SETTINGS {
                if let Some(value) = set.setting(found, key) {
                    values.insert(key.to_owned(), Value::String(value.to_owned()));
                }
            }
        }
        values.insert("tracks".to_owned(), Value::Array(tracks));
        let size = serde_json::to_string(&values).map_or(0, |text| text.len());
        if size > METADATA_LIMIT {
            diagnostics.push((
                source.clone(),
                format!(
                    "ableton-set: the Set's tracks take {size} bytes and an entry holds {METADATA_LIMIT}, so the page has no track view"
                ),
            ));
            continue;
        }
        entries.push((lookup_key(title), values));
    }
    FirstPartyStep::prepared(
        FirstParty::AbletonSet,
        entries,
        diagnostics,
        BTreeMap::new(),
    )
}

/// The published pages of one build, as the `ableton-set` step reads tracks from them.
struct AbletonSet<'i, 'a> {
    inputs: &'i FirstPartyInputs<'a>,
}

impl<'a> AbletonSet<'_, 'a> {
    /// A group may hold groups; Live nests them a few levels at most.
    const MAX_DEPTH: usize = 8;

    /// A heading's block property, unless the garden hides the key from readers.
    fn setting<'h>(&self, heading: &'h crate::ableton_set::Heading, key: &str) -> Option<&'h str> {
        if self
            .inputs
            .hidden_properties
            .iter()
            .any(|hidden| hidden == key)
        {
            return None;
        }
        heading.setting(key)
    }

    /// The title a column and a routing link show for the published page at `route`: the text
    /// of its first heading, or the last segment of its page title without one.
    fn title(&self, route: &str, heading: Option<&crate::ableton_set::Heading>) -> String {
        let page_title = self.inputs.routes.get(route).map_or("", String::as_str);
        heading
            .map(|heading| heading.title.as_str())
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| page_title.rsplit('/').next().unwrap_or(page_title))
            .to_owned()
    }

    /// A routing value as the entry holds it. A value that starts with a reference to one
    /// published page becomes `{title, url, detail}`: the page's title, its route and the text
    /// after the reference, which is left out when empty. A reference to any other page becomes
    /// text: the last segment of the name it writes, then the text after it. Any other value
    /// stays as written.
    fn routing(&self, value: &str) -> Value {
        let Some((name, detail)) = crate::ableton_set::leading_reference(value) else {
            return Value::String(value.to_owned());
        };
        let found = match self.inputs.names.candidates(name) {
            [route] => (self.inputs.document)(route).map(|document| (route.as_str(), document)),
            _ => None,
        };
        let Some((route, document)) = found else {
            let name = name.rsplit('/').next().unwrap_or(name).trim();
            return Value::String(format!("{name} {detail}").trim().to_owned());
        };
        let heading = crate::ableton_set::heading(&document.parsed.blocks);
        let mut target = Map::new();
        target.insert(
            "title".to_owned(),
            Value::String(self.title(route, heading.as_ref())),
        );
        target.insert("url".to_owned(), Value::String((*route).to_owned()));
        if !detail.is_empty() {
            target.insert("detail".to_owned(), Value::String(detail.to_owned()));
        }
        Value::Object(target)
    }

    /// The group and track pages that `document` embeds, in page order. `chain` holds the
    /// routes of the pages being read, from the Set down, so a page that embeds one of them
    /// adds no column. An embed of a withheld, missing or ambiguous page, or of a page that is
    /// neither a group nor a track, adds none either.
    fn tracks(&self, document: &GardenDocument, chain: &mut Vec<&'a str>) -> Vec<Value> {
        use crate::ableton_set::{
            DEVICES, GROUP_TYPE, ROUTING_SETTINGS, TRACK_SETTINGS, TRACK_TYPE, embedded_pages,
            heading,
        };
        let mut tracks = Vec::new();
        for name in embedded_pages(&document.parsed.blocks) {
            let [route] = self.inputs.names.candidates(&name) else {
                continue;
            };
            let Some((route, embedded)) =
                (self.inputs.document)(route).map(|document| (route.as_str(), document))
            else {
                continue;
            };
            if chain.contains(&route) {
                continue;
            }
            let properties = crate::query::leading_properties(embedded);
            let group = has_entity_type(&properties, GROUP_TYPE, self.inputs.resolve);
            if !group && !has_entity_type(&properties, TRACK_TYPE, self.inputs.resolve) {
                continue;
            }
            let found = heading(&embedded.parsed.blocks);
            let mut track = Map::new();
            track.insert(
                "title".to_owned(),
                Value::String(self.title(route, found.as_ref())),
            );
            track.insert("url".to_owned(), Value::String((*route).to_owned()));
            if let Some(found) = &found {
                for key in TRACK_SETTINGS {
                    let Some(value) = self.setting(found, key) else {
                        continue;
                    };
                    let value = match key {
                        // Live arms a track or leaves it; any other text states neither.
                        "arm" if value.eq_ignore_ascii_case("true") => Value::Bool(true),
                        "arm" if value.eq_ignore_ascii_case("false") => Value::Bool(false),
                        "arm" => continue,
                        _ if ROUTING_SETTINGS.contains(&key) => self.routing(value),
                        _ => Value::String(value.to_owned()),
                    };
                    track.insert(key.to_owned(), value);
                }
                if self.setting(found, DEVICES).is_some() {
                    track.insert(
                        DEVICES.to_owned(),
                        found.devices().into_iter().map(Value::from).collect(),
                    );
                }
            }
            if group {
                let inner = if chain.len() < Self::MAX_DEPTH {
                    chain.push(route);
                    let inner = self.tracks(embedded, chain);
                    chain.pop();
                    inner
                } else {
                    Vec::new()
                };
                track.insert("tracks".to_owned(), Value::Array(inner));
            }
            tracks.push(Value::Object(track));
        }
        tracks
    }
}

/// The growth stages `page-maturity` recognises, as a `maturity::` value names them.
pub const MATURITY_STAGES: [&str; 3] = ["seedling", "budding", "evergreen"];

/// The stage a `maturity::` value names: one of [`MATURITY_STAGES`], written in any letter case
/// with spaces around it, as plain text or as one page link. Any other value, including several
/// values, names none. The site label and the editor's completion, hover, hint and top line
/// all decide with this function, so they agree on every value.
///
/// ```
/// use logseq_gardener_sdk::first_party::maturity_stage;
///
/// assert_eq!(maturity_stage("[[Evergreen]]"), Some("evergreen"));
/// assert_eq!(maturity_stage("ripe"), None);
/// ```
#[must_use]
pub fn maturity_stage(value: &str) -> Option<&'static str> {
    let value = value.trim();
    let value = value
        .strip_prefix("[[")
        .and_then(|inner| inner.strip_suffix("]]"))
        .filter(|inner| !inner.contains("[[") && !inner.contains("]]"))
        .unwrap_or(value)
        .trim();
    MATURITY_STAGES
        .into_iter()
        .find(|stage| value.eq_ignore_ascii_case(stage))
}

/// A stage's display name and the description its published label shows, as
/// `plugins/page-maturity/page-maturity.mjs` writes them; `None` for a value that is not one
/// of [`MATURITY_STAGES`].
#[must_use]
pub fn maturity_label(stage: &str) -> Option<(&'static str, &'static str)> {
    match stage {
        "seedling" => Some(("Seedling", "An early, rough note.")),
        "budding" => Some(("Budding", "A note that has been revised and clarified.")),
        "evergreen" => Some((
            "Evergreen",
            "A reasonably complete note that may still change.",
        )),
        _ => None,
    }
}

/// `page-maturity`: each published page whose page properties hold a `maturity::` value that
/// [`maturity_stage`] recognises gets `stage`. When a garden hides `maturity` with
/// `:block-hidden-properties`, the plugin writes no entry for any page. The stage comes only
/// from the property.
fn page_maturity(inputs: &FirstPartyInputs<'_>) -> FirstPartyStep {
    let hidden = inputs.hidden_properties.iter().any(|key| key == "maturity");
    let entries = if hidden {
        Vec::new()
    } else {
        inputs
            .pages
            .iter()
            .filter_map(|(title, _, document)| {
                let properties = crate::query::leading_properties(document);
                let (_, value) = properties.iter().find(|(key, _)| key == "maturity")?;
                let stage = maturity_stage(value)?;
                let mut values = Map::new();
                values.insert("stage".to_owned(), Value::String(stage.to_owned()));
                Some((lookup_key(title), values))
            })
            .collect()
    };
    FirstPartyStep::prepared(
        FirstParty::PageMaturity,
        entries,
        Vec::new(),
        BTreeMap::new(),
    )
}

/// `podcast-episode`: each published page typed [`crate::podcast::EPISODE_TYPE`] gets
/// `recording` (a URL relative to the site root, or an `https` URL), `title` and, when it has
/// any, `chapters`. A typed page without a recording gets no entry and one diagnostic.
fn podcast_episode(inputs: &FirstPartyInputs<'_>) -> FirstPartyStep {
    let mut entries = Vec::new();
    let mut diagnostics = Vec::new();
    let mut anchors: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (title, route, document) in inputs.pages {
        let properties = crate::query::leading_properties(document);
        if !has_entity_type(&properties, crate::podcast::EPISODE_TYPE, inputs.resolve) {
            continue;
        }
        let source = &document.relative_path;
        let Some(recording) = crate::podcast::recording(&document.parsed.blocks) else {
            diagnostics.push((
                source.clone(),
                format!(
                    "podcast-episode: the page is a {} and has no audio embed under its first heading, so it has no player",
                    crate::podcast::EPISODE_TYPE
                ),
            ));
            continue;
        };
        let destination = &recording.destination;
        let url = if is_https(destination) {
            Some(destination.clone())
        } else if destination.contains("://") {
            None
        } else {
            (inputs.asset_url)(source, destination)
        };
        let Some(url) = url else {
            diagnostics.push((
                source.clone(),
                format!(
                    "podcast-episode: the recording {destination} is neither an https URL nor a published asset, so the page has no player"
                ),
            ));
            continue;
        };
        let mut values = Map::new();
        values.insert("recording".to_owned(), Value::String(url));
        values.insert("title".to_owned(), Value::String(recording.title));
        let chapters = crate::podcast::chapters(&document.parsed.blocks);
        let (kept, dropped) = chapter_values(&chapters, &values);
        if dropped > 0 {
            diagnostics.push((
                source.clone(),
                format!(
                    "podcast-episode: the page has {} chapters and only the first {} fit in its {METADATA_LIMIT}-byte entry, so the last {dropped} have no seek control",
                    chapters.len(),
                    chapters.len() - dropped
                ),
            ));
        }
        if !kept.is_empty() {
            anchors
                .entry(route.clone())
                .or_default()
                .extend(chapters[..kept.len()].iter().map(|chapter| chapter.start));
            values.insert("chapters".to_owned(), Value::Array(kept));
        }
        entries.push((lookup_key(title), values));
    }
    FirstPartyStep::prepared(FirstParty::PodcastEpisode, entries, diagnostics, anchors)
}

/// `sequence-header`: each published page with a published neighbour under the
/// [`crate::page_sequence`] rules gets `prev` and `next`, each `{url, title}` with a URL relative
/// to the site root, for the neighbours it has. A direction the garden hides with
/// `:block-hidden-properties` gives no link, as it gives none in the Page sequence region.
fn sequence_header(inputs: &FirstPartyInputs<'_>) -> FirstPartyStep {
    let entries = inputs
        .pages
        .iter()
        .filter_map(|(title, route, document)| {
            let values: Map<String, Value> = Direction::ALL
                .into_iter()
                .filter(|direction| {
                    !inputs
                        .hidden_properties
                        .iter()
                        .any(|key| key == direction.key())
                })
                .filter_map(|direction| {
                    let found = neighbour(document, direction, route, inputs.names, inputs.routes)?;
                    Some((
                        direction.key().to_owned(),
                        serde_json::json!({"url": found.route, "title": found.title}),
                    ))
                })
                .collect();
            (!values.is_empty()).then(|| (lookup_key(title), values))
        })
        .collect();
    FirstPartyStep::prepared(
        FirstParty::SequenceHeader,
        entries,
        Vec::new(),
        BTreeMap::new(),
    )
}

/// The `chapters` values that fit beside `values` in one entry, and how many chapters did not
/// fit. Chapters are kept from the first, so every kept chapter's parent is kept too.
fn chapter_values(
    chapters: &[crate::podcast::Chapter],
    values: &Map<String, Value>,
) -> (Vec<Value>, usize) {
    // `,"chapters":[]` around the list, and one comma between chapters.
    let mut size = serde_json::to_string(values).map_or(0, |text| text.len()) + 14;
    let mut kept = Vec::with_capacity(chapters.len());
    for chapter in chapters {
        let value = serde_json::json!({
            "anchor": format!("source-block-{}", chapter.start),
            "seconds": chapter.seconds,
            "title": entry_title(&chapter.title),
            "parent": chapter.parent,
        });
        size += value.to_string().len() + usize::from(!kept.is_empty());
        if size > METADATA_LIMIT {
            break;
        }
        kept.push(value);
    }
    let dropped = chapters.len() - kept.len();
    (kept, dropped)
}

/// The most characters of a chapter title that an entry holds. A chapter bullet can be a long
/// note or a spoken line; the player's trail shows a short title, and the page keeps the text.
const TITLE_CHARS: usize = 48;

/// `title` within [`TITLE_CHARS`] characters: cut at the last space that fits, with an ellipsis.
fn entry_title(title: &str) -> std::borrow::Cow<'_, str> {
    if title.chars().count() <= TITLE_CHARS {
        return title.into();
    }
    let end = title
        .char_indices()
        .nth(TITLE_CHARS - 1)
        .map_or(title.len(), |(index, _)| index);
    let cut = &title[..end];
    let cut = cut.rsplit_once(' ').map_or(cut, |(words, _)| words);
    format!("{}…", cut.trim_end()).into()
}

fn is_https(destination: &str) -> bool {
    destination
        .get(..8)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
        && !destination
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::{Activation, BuildStep};

    #[test]
    fn long_chapter_titles_are_cut_at_a_space_with_an_ellipsis() {
        assert_eq!(entry_title("the bass comes in"), "the bass comes in");
        let exact = "é".repeat(TITLE_CHARS);
        assert_eq!(entry_title(&exact), exact);
        let spoken = "Alright, I'm on preset 174, Auster keys, and I've got the Novation MIDI out, going to the MIDI in";
        let short = entry_title(spoken);
        assert_eq!(short, "Alright, I'm on preset 174, Auster keys, and…");
        assert!(short.chars().count() <= TITLE_CHARS);
        // A title without a space is cut at the limit.
        let word = "ä".repeat(200);
        assert_eq!(entry_title(&word).chars().count(), TITLE_CHARS);
    }

    #[test]
    fn every_embedded_manifest_passes_the_manifest_checks() {
        for plugin in FirstParty::ALL {
            let manifest = plugin.manifest();
            assert_eq!(manifest.id, plugin.id());
            assert_eq!(manifest.version, crate::VERSION);
            assert_eq!(manifest.activation, Some(Activation::OnDemand));
            assert!(manifest.page_properties.is_empty());
            assert_eq!(manifest.build, Some(BuildStep::InProcess(plugin)));
            assert_eq!(manifest.source, PluginSource::FirstParty(plugin));
            let module = manifest.module.as_ref().unwrap();
            assert_eq!(module.path, format!("{}.mjs", plugin.id()));
            assert!(!module.contents.is_empty());
            assert_eq!(
                manifest
                    .styles
                    .iter()
                    .map(|style| style.path.as_str())
                    .collect::<Vec<_>>(),
                [format!("{}.css", plugin.id())]
            );
        }
    }

    #[test]
    fn ids_round_trip_and_are_ordered() {
        let mut sorted = FirstParty::ALL;
        sorted.sort_by_key(|plugin| plugin.id());
        assert_eq!(sorted, FirstParty::ALL);
        for plugin in FirstParty::ALL {
            assert_eq!(FirstParty::from_id(plugin.id()), Some(plugin));
            assert!(crate::plugins::valid_id(plugin.id()));
        }
        assert_eq!(FirstParty::from_id("podcast-epsiode"), None);
    }

    /// `docs/parity/budgets.toml` holds a `[plugins.<id>]` table with the four rows for every
    /// shipped plugin, so each new plugin is measured the same way.
    #[test]
    fn every_shipped_plugin_has_its_budget_rows() {
        const ROWS: [&str; 4] = [
            "script_styles_gzip_kb",
            "page_growth_gzip_kb",
            "phone_heap_growth_mb",
            "build_ms_per_page",
        ];
        let budgets = include_str!("../../../docs/parity/budgets.toml");
        for plugin in FirstParty::ALL {
            let header = format!("[plugins.{}]", plugin.id());
            let table = budgets
                .split_once(&format!("\n{header}\n"))
                .map(|(_, rest)| rest.split("\n[").next().unwrap_or_default())
                .unwrap_or_else(|| {
                    panic!(
                        "docs/parity/budgets.toml has no {header} table for first-party plugin {}",
                        plugin.id()
                    )
                });
            for row in ROWS {
                let present = table.lines().any(|line| {
                    line.split_once('=').is_some_and(|(key, value)| {
                        key.trim() == row
                            && value
                                .split('#')
                                .next()
                                .unwrap_or_default()
                                .trim()
                                .parse::<f64>()
                                .is_ok()
                    })
                });
                assert!(
                    present,
                    "docs/parity/budgets.toml {header} lacks a numeric {row} for first-party plugin {}",
                    plugin.id()
                );
            }
        }
    }

    #[test]
    fn maturity_values_name_a_stage_only_when_they_name_one() {
        for (value, stage) in [
            ("seedling", Some("seedling")),
            ("  Budding ", Some("budding")),
            ("EVERGREEN", Some("evergreen")),
            ("[[evergreen]]", Some("evergreen")),
            ("[[ Seedling ]]", Some("seedling")),
            ("ripe", None),
            ("", None),
            ("seedling, budding", None),
            ("[[seedling]], [[budding]]", None),
            ("[[seedling]] [[budding]]", None),
            ("#seedling", None),
            ("seedlings", None),
        ] {
            assert_eq!(maturity_stage(value), stage, "{value:?}");
        }
    }

    #[test]
    fn maturity_labels_match_the_browser_module() {
        let module = std::str::from_utf8(
            PAGE_MATURITY
                .iter()
                .find(|file| file.path == "page-maturity.mjs")
                .unwrap()
                .contents,
        )
        .unwrap();
        for stage in MATURITY_STAGES {
            let (name, description) = maturity_label(stage).unwrap();
            assert!(
                module.contains(&format!("{stage}: ['{name}', '{description}']")),
                "{stage}"
            );
        }
        assert_eq!(maturity_label("ripe"), None);
    }

    #[test]
    fn parts_and_commands() {
        for plugin in [FirstParty::PageMaturity, FirstParty::PodcastEpisode] {
            assert_eq!(
                plugin.parts(),
                [Part::Site, Part::Server, Part::Neovim],
                "{}",
                plugin.id()
            );
        }
        for plugin in [FirstParty::AbletonSet, FirstParty::SequenceHeader] {
            assert_eq!(plugin.parts(), [Part::Site], "{}", plugin.id());
        }
        assert_eq!(FirstParty::PageMaturity.command(), "lsg.pageMaturity");
        assert_eq!(FirstParty::PodcastEpisode.command(), "lsg.podcastEpisode");
        assert_eq!(FirstParty::AbletonSet.command(), "lsg.abletonSet");
    }

    #[test]
    fn https_recognition() {
        assert!(is_https("https://example.com/a.mp3"));
        assert!(is_https("HTTPS://example.com/a.mp3"));
        assert!(!is_https("http://example.com/a.mp3"));
        assert!(!is_https("../assets/a.mp3"));
        assert!(!is_https("https://example.com/a b.mp3"));
    }
}
