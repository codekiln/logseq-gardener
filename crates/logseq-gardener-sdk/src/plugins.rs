//! Site plugin manifests: reading, checking and the page values a plugin may read.
//!
//! A plugin manifest is a JSON file that names an ES module, optional stylesheets, when the
//! browser host loads the module, which page properties the plugin reads and, optionally, a
//! command that runs once per build (see [`ProcessPlugin`]). Every caller (the CLI, the
//! publisher, an editor integration) checks manifests through [`read_plugins`], so each one
//! accepts and rejects the same files. The first-party plugins that ship inside `lsg`
//! ([`crate::first_party`]) pass the same checks and share one id namespace with manifests.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::{BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

use crate::contributions::{BuildPlugin, Contribution, parse_response};
use crate::first_party::FirstParty;
use crate::publication::PluginView;

/// The host API major version this build supports.
pub const API_VERSION: u64 = 1;

/// When the browser host imports a plugin's module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    /// On every page, after first paint.
    AfterLoad,
    /// On the first page whose metadata has an entry for the plugin.
    OnDemand,
}

impl Activation {
    /// The manifest spelling: `after-load` or `on-demand`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AfterLoad => "after-load",
            Self::OnDemand => "on-demand",
        }
    }
}

/// A module or stylesheet named by a manifest, read when the manifest was checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginFile {
    /// The path as written in the manifest, relative to the manifest's folder, `/`-separated.
    pub path: String,
    /// The file's bytes.
    pub contents: Vec<u8>,
}

/// Where a checked manifest came from.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PluginSource {
    /// A manifest file the caller named with `--plugin`.
    File(PathBuf),
    /// A first-party plugin that the garden's `:lsg/plugins` key turns on.
    FirstParty(FirstParty),
}

impl fmt::Display for PluginSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(path) => write!(f, "{}", path.display()),
            Self::FirstParty(plugin) => {
                write!(f, "logseq/config.edn (:lsg/plugins :{})", plugin.id())
            }
        }
    }
}

/// What a plugin runs once per build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildStep {
    /// A manifest's `build` section: a program run without a shell.
    Command(BuildCommand),
    /// A first-party plugin's build step, which runs inside the `lsg` process.
    InProcess(FirstParty),
}

/// A checked plugin manifest with its files read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginManifest {
    /// The manifest file the caller named, or the first-party plugin.
    pub source: PluginSource,
    /// Lower-case letters, digits and single hyphens; unique within a publication.
    pub id: String,
    /// The plugin's own version string.
    pub version: String,
    /// The ES module the host imports; `None` for a plugin that runs only at build time.
    pub module: Option<PluginFile>,
    /// Stylesheets the host adds once, in manifest order.
    pub styles: Vec<PluginFile>,
    /// When the host imports the module; present exactly when `module` is.
    pub activation: Option<Activation>,
    /// Page property names the plugin reads, lower-cased, in manifest order without repeats.
    pub page_properties: Vec<String>,
    /// What runs once per build, when the plugin has a build step.
    pub build: Option<BuildStep>,
}

/// A manifest's `build` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildCommand {
    /// The program and its arguments, run without a shell in the manifest's folder.
    pub command: Vec<String>,
    /// Whether the view the program receives carries blocks.
    pub blocks: bool,
    /// How long the program may run.
    pub timeout: Duration,
}

/// The default and largest `timeoutSeconds`.
const DEFAULT_TIMEOUT: u64 = 60;
const MAX_TIMEOUT: u64 = 600;

impl PluginManifest {
    /// The output folder for this plugin's files, relative to the site root.
    #[must_use]
    pub fn folder(&self) -> String {
        format!("plugins/{}", self.id)
    }

    /// The output path of a module or stylesheet, relative to the site root.
    #[must_use]
    pub fn output_path(&self, file: &PluginFile) -> String {
        format!("{}/{}", self.folder(), file.path)
    }

    /// The values of the named page properties among `visible`, the properties a page shows
    /// readers as `(lower-cased name, authored text)`. The result is empty when the page shows
    /// none of them, so a caller can leave the plugin out of that page's metadata.
    #[must_use]
    pub fn page_values<'a>(
        &self,
        visible: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> BTreeMap<String, String> {
        page_values(&self.page_properties, visible)
    }
}

/// The values of the property `names` among `visible`, the properties a page shows readers as
/// `(lower-cased name, authored text)`; the first value of a name wins and is trimmed.
#[must_use]
pub fn page_values<'a>(
    names: &[String],
    visible: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> BTreeMap<String, String> {
    let wanted: BTreeSet<&str> = names.iter().map(String::as_str).collect();
    let mut values = BTreeMap::new();
    for (name, text) in visible {
        if wanted.contains(name) {
            values
                .entry(name.to_owned())
                .or_insert_with(|| text.trim().to_owned());
        }
    }
    values
}

/// A manifest that cannot be used, naming the manifest and the problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginError {
    /// The manifest file, as the caller named it.
    pub source: PathBuf,
    /// What is wrong, for a person to fix.
    pub problem: String,
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "plugin manifest {}: {}",
            self.source.display(),
            self.problem
        )
    }
}

impl std::error::Error for PluginError {}

/// Read and check every manifest, then order them by id.
///
/// # Errors
///
/// Returns the first manifest that fails [`read_manifest`], or a duplicate id naming both
/// manifest paths. Nothing is written.
pub fn read_manifests(paths: &[PathBuf]) -> Result<Vec<PluginManifest>, PluginError> {
    read_plugins(paths, &[])
}

/// Read and check every manifest, add the turned-on first-party plugins, then order them all
/// by id. Manifests and first-party plugins share one id namespace.
///
/// # Errors
///
/// Returns the first manifest that fails [`read_manifest`], or a repeated id naming both
/// sources; a manifest that repeats a first-party id names `logseq/config.edn`. Nothing is
/// written.
pub fn read_plugins(
    paths: &[PathBuf],
    first_party: &[FirstParty],
) -> Result<Vec<PluginManifest>, PluginError> {
    let mut manifests = paths
        .iter()
        .map(|path| read_manifest(path))
        .collect::<Result<Vec<_>, _>>()?;
    manifests.extend(first_party.iter().map(|plugin| plugin.manifest()));
    manifests.sort_by(|left, right| left.id.cmp(&right.id).then(left.source.cmp(&right.source)));
    for pair in manifests.windows(2) {
        if pair[0].id == pair[1].id {
            let (file, other) = match (&pair[0].source, &pair[1].source) {
                (other, PluginSource::File(file)) | (PluginSource::File(file), other) => {
                    (file.clone(), other)
                }
                (PluginSource::FirstParty(_), PluginSource::FirstParty(_)) => {
                    unreachable!("first-party ids are distinct")
                }
            };
            let problem = match other {
                PluginSource::File(other) => {
                    format!(
                        "id {:?} is also declared by {}",
                        pair[1].id,
                        other.display()
                    )
                }
                PluginSource::FirstParty(_) => format!(
                    "id {:?} is also the id of a first-party plugin that :lsg/plugins in logseq/config.edn turns on",
                    pair[1].id
                ),
            };
            return Err(PluginError {
                source: file,
                problem,
            });
        }
    }
    Ok(manifests)
}

const FIELDS: [&str; 8] = [
    "id",
    "apiVersion",
    "version",
    "module",
    "styles",
    "activation",
    "pageProperties",
    "build",
];

/// Read one manifest and the files it names.
///
/// The manifest must be a JSON object with the fields `id`, `apiVersion` and `version`, the
/// optional `styles`, `pageProperties` and `build`, and `module` with `activation`, which may
/// be left out together when `build` is present. Module and stylesheet paths are relative to
/// the manifest's folder, use `/`, contain no `..`, pass through no symlink and name regular
/// files; the module ends in `.js` or `.mjs` and stylesheets in `.css`. `build` is an object
/// with `command` (a nonempty list of strings, whose first element, when it contains `/`, names
/// a regular file inside the manifest's folder), optional `blocks` (a boolean) and optional
/// `timeoutSeconds` (1 to 600, default 60).
///
/// # Errors
///
/// Returns the manifest path and the first problem found.
pub fn read_manifest(path: &Path) -> Result<PluginManifest, PluginError> {
    let text = fs::read_to_string(path).map_err(|error| PluginError {
        source: path.to_owned(),
        problem: error.to_string(),
    })?;
    let folder = path.parent().unwrap_or(Path::new(""));
    check_manifest(
        &text,
        PluginSource::File(path.to_owned()),
        &|relative: &str, extensions: &[&str]| plugin_file(folder, relative, extensions),
    )
    .map_err(|problem| PluginError {
        source: path.to_owned(),
        problem,
    })
}

/// Reads a module, stylesheet or build program that a manifest names, checking its path.
pub(crate) type FileReader<'a> = dyn Fn(&str, &[&str]) -> Result<PluginFile, String> + 'a;

/// Check manifest text whose named files `file` reads, as [`read_manifest`] describes.
pub(crate) fn check_manifest(
    text: &str,
    source: PluginSource,
    file: &FileReader<'_>,
) -> Result<PluginManifest, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("invalid JSON: {error}"))?;
    let Value::Object(fields) = value else {
        return Err("expected a JSON object".to_owned());
    };
    if let Some(unknown) = fields.keys().find(|key| !FIELDS.contains(&key.as_str())) {
        return Err(format!(
            "unknown field {unknown:?}; expected {}",
            FIELDS.join(", ")
        ));
    }
    let string = |name: &str| match fields.get(name) {
        Some(Value::String(text)) => Ok(text.clone()),
        Some(_) => Err(format!("{name} must be a string")),
        None => Err(format!("missing field {name}")),
    };
    let strings = |name: &str| match fields.get(name) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::String(text) => Ok(text.clone()),
                _ => Err(format!("{name} must be a list of strings")),
            })
            .collect(),
        Some(_) => Err(format!("{name} must be a list of strings")),
    };
    match fields.get("apiVersion") {
        None => return Err("missing field apiVersion".to_owned()),
        Some(Value::Number(number)) if number.as_u64() == Some(API_VERSION) => {}
        Some(other) => {
            return Err(format!(
                "unsupported apiVersion {other}; this lsg supports apiVersion {API_VERSION}"
            ));
        }
    }
    let id = string("id")?;
    if !valid_id(&id) {
        return Err(format!(
            "id {id:?} must be 1 to 64 lower-case letters, digits and single hyphens, starting and ending with a letter or digit"
        ));
    }
    let version = string("version")?;
    if version.trim().is_empty() || version.chars().any(char::is_control) {
        return Err("version must be a nonempty string without control characters".to_owned());
    }
    let has_build = fields.contains_key("build");
    if !has_build && !fields.contains_key("module") {
        return Err("a manifest needs a module, a build section or both".to_owned());
    }
    let activation = match (fields.get("activation"), fields.contains_key("module")) {
        (None, false) if has_build => None,
        (Some(_), false) if has_build => {
            return Err("activation needs a module".to_owned());
        }
        _ => Some(match string("activation")?.as_str() {
            "after-load" => Activation::AfterLoad,
            "on-demand" => Activation::OnDemand,
            other => {
                return Err(format!(
                    "unknown activation {other:?}; expected \"after-load\" or \"on-demand\""
                ));
            }
        }),
    };
    let mut page_properties = Vec::new();
    for name in strings("pageProperties")? {
        let normalized = name.to_lowercase();
        if normalized.is_empty()
            || normalized
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || c == ':')
        {
            return Err(format!(
                "page property {name:?} must be a property name without spaces or colons"
            ));
        }
        if !page_properties.contains(&normalized) {
            page_properties.push(normalized);
        }
    }
    let module = if activation.is_some() {
        let module = string("module")?;
        Some(file(&module, &[".js", ".mjs"])?)
    } else {
        None
    };
    let mut styles = Vec::new();
    let mut seen: BTreeSet<String> = module
        .iter()
        .map(|module| module.path.to_lowercase())
        .collect();
    let style_names = strings("styles")?;
    if module.is_none() && !style_names.is_empty() {
        return Err("styles need a module".to_owned());
    }
    for style in style_names {
        // Compare names without case, before reading: two names that differ only in case are
        // one file on macOS and Windows, and two files elsewhere.
        if !seen.insert(style.to_lowercase()) {
            return Err(format!(
                "{style:?} collides with another file of this plugin in plugins/{id}/"
            ));
        }
        styles.push(file(&style, &[".css"])?);
    }
    let build = match (&source, fields.get("build")) {
        (_, None) => None,
        (PluginSource::File(_), Some(value)) => {
            Some(BuildStep::Command(build_command(file, value)?))
        }
        (PluginSource::FirstParty(_), Some(_)) => {
            return Err("a first-party manifest has no build section".to_owned());
        }
    };
    Ok(PluginManifest {
        source,
        id,
        version,
        module,
        styles,
        activation,
        page_properties,
        build,
    })
}

fn build_command(file: &FileReader<'_>, value: &Value) -> Result<BuildCommand, String> {
    let Value::Object(fields) = value else {
        return Err("build must be an object".to_owned());
    };
    if let Some(unknown) = fields
        .keys()
        .find(|key| !matches!(key.as_str(), "command" | "blocks" | "timeoutSeconds"))
    {
        return Err(format!(
            "unknown build field {unknown:?}; expected command, blocks, timeoutSeconds"
        ));
    }
    let command = match fields.get("command") {
        Some(Value::Array(items)) if !items.is_empty() => items
            .iter()
            .map(|item| match item {
                Value::String(text) if !text.is_empty() && !text.contains('\0') => Ok(text.clone()),
                _ => Err("build.command must be a list of nonempty strings".to_owned()),
            })
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err("build.command must be a nonempty list of strings".to_owned()),
        None => return Err("missing field build.command".to_owned()),
    };
    if command[0].contains('/') {
        // `./build.mjs` and `build.mjs` name the same file in the manifest's folder.
        let relative = command[0].strip_prefix("./").unwrap_or(&command[0]);
        file(relative, &[""])?;
    }
    let blocks = match fields.get("blocks") {
        None => false,
        Some(Value::Bool(blocks)) => *blocks,
        Some(_) => return Err("build.blocks must be true or false".to_owned()),
    };
    let timeout = match fields.get("timeoutSeconds") {
        None => DEFAULT_TIMEOUT,
        Some(Value::Number(number)) => number
            .as_u64()
            .filter(|seconds| (1..=MAX_TIMEOUT).contains(seconds))
            .ok_or_else(|| {
                format!("build.timeoutSeconds must be a whole number from 1 to {MAX_TIMEOUT}")
            })?,
        Some(_) => {
            return Err(format!(
                "build.timeoutSeconds must be a whole number from 1 to {MAX_TIMEOUT}"
            ));
        }
    };
    Ok(BuildCommand {
        command,
        blocks,
        timeout: Duration::from_secs(timeout),
    })
}

/// The most a process plugin may write to its standard output.
pub const OUTPUT_LIMIT: usize = 64 * 1_000_000;

/// A manifest's `build` command, run as a [`BuildPlugin`]: once per build, without a shell, in
/// the manifest's folder. The view goes to the program's standard input as one JSON document,
/// `{"apiVersion": 1, "plugin": {"id", "version"}, "view": …}`, and the program answers on
/// standard output with `{"apiVersion": 1, "contributions": […]}`. Standard error passes
/// through.
#[derive(Debug, Clone)]
pub struct ProcessPlugin {
    id: String,
    version: String,
    page_properties: Vec<String>,
    build: BuildCommand,
    folder: PathBuf,
    output_limit: usize,
}

impl ProcessPlugin {
    /// The build plugin of a manifest with a `build` section.
    #[must_use]
    pub fn new(manifest: &PluginManifest) -> Option<Self> {
        let Some(BuildStep::Command(build)) = manifest.build.clone() else {
            return None;
        };
        let PluginSource::File(source) = &manifest.source else {
            return None;
        };
        let folder = source
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Some(Self {
            id: manifest.id.clone(),
            version: manifest.version.clone(),
            page_properties: manifest.page_properties.clone(),
            build,
            folder: std::path::absolute(folder).unwrap_or_else(|_| folder.to_owned()),
            output_limit: OUTPUT_LIMIT,
        })
    }

    fn run(&self, view: &PluginView<'_>) -> Result<Vec<u8>, String> {
        #[derive(Serialize)]
        struct Request<'r> {
            #[serde(rename = "apiVersion")]
            api_version: u64,
            plugin: PluginName<'r>,
            view: &'r PluginView<'r>,
        }
        #[derive(Serialize)]
        struct PluginName<'r> {
            id: &'r str,
            version: &'r str,
        }
        let program = &self.build.command[0];
        let program = if program.contains('/') {
            self.folder.join(program)
        } else {
            PathBuf::from(program)
        };
        let mut command = Command::new(&program);
        command
            .args(&self.build.command[1..])
            .current_dir(&self.folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        let mut child = spawn_when_not_busy(&mut command)
            .map_err(|error| format!("could not start {}: {error}", program.display()))?;
        let stdin = child.stdin.take().expect("stdin is piped");
        let mut stdout = child.stdout.take().expect("stdout is piped");
        let request = Request {
            api_version: crate::contributions::CONTRIBUTIONS_API_VERSION,
            plugin: PluginName {
                id: &self.id,
                version: &self.version,
            },
            view,
        };
        let oversize = Arc::new(AtomicBool::new(false));
        let limit = self.output_limit;
        // The reader owns its pipe, so a timeout need not wait for a process that the plugin
        // started and that still holds the pipe open.
        let reader = {
            let oversize = Arc::clone(&oversize);
            std::thread::spawn(move || {
                let mut output = Vec::new();
                let read = (&mut stdout)
                    .take(limit as u64 + 1)
                    .read_to_end(&mut output);
                if output.len() > limit {
                    oversize.store(true, Ordering::Relaxed);
                }
                read.map(|_| output)
            })
        };
        std::thread::scope(|scope| {
            scope.spawn(|| {
                // A program that exits without reading its input closes the pipe; its exit
                // status and output decide the result.
                let mut writer = BufWriter::with_capacity(1 << 16, stdin);
                let _ = serde_json::to_writer(&mut writer, &request).map(|()| writer.flush());
            });
            let started = Instant::now();
            let mut pause = Duration::from_millis(1);
            let status = loop {
                if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
                    break status;
                }
                if oversize.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("wrote more than {limit} bytes to standard output"));
                }
                if started.elapsed() >= self.build.timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!(
                        "did not finish within its timeout of {} seconds and was stopped",
                        self.build.timeout.as_secs()
                    ));
                }
                std::thread::sleep(pause);
                pause = (pause * 2).min(Duration::from_millis(20));
            };
            let output = reader
                .join()
                .expect("output reader panicked")
                .map_err(|error| format!("could not read standard output: {error}"))?;
            if output.len() > limit {
                return Err(format!("wrote more than {limit} bytes to standard output"));
            }
            if !status.success() {
                return Err(format!("{} exited with {status}", program.display()));
            }
            Ok(output)
        })
    }
}

/// Start `command`, waiting a moment and trying again while its program is busy.
///
/// Linux refuses to start a program, `ETXTBSY`, while any process holds it open for writing.
/// A program written just before it runs, such as a plugin script that a build tool or a test
/// generates, can still be open in a process that another thread forked before the writer
/// closed it: the forked process holds it until it starts its own program, which takes
/// moments. See issue #2216.
pub(crate) fn spawn_when_not_busy(command: &mut Command) -> std::io::Result<std::process::Child> {
    const PAUSES: [u64; 8] = [1, 2, 5, 10, 20, 50, 100, 200];
    let mut pauses = PAUSES.iter();
    loop {
        match command.spawn() {
            Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                let Some(pause) = pauses.next() else {
                    return Err(error);
                };
                std::thread::sleep(Duration::from_millis(*pause));
            }
            result => return result,
        }
    }
}

impl BuildPlugin for ProcessPlugin {
    fn id(&self) -> &str {
        &self.id
    }
    fn page_properties(&self) -> &[String] {
        &self.page_properties
    }
    fn wants_blocks(&self) -> bool {
        self.build.blocks
    }
    fn contribute(&self, view: &PluginView<'_>) -> Result<Vec<Contribution>, String> {
        parse_response(&self.run(view)?)
    }
}

pub(crate) fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--")
}

/// Check a path that a manifest names: relative to the manifest's folder, `/`-separated,
/// without `..`, ending in one of `extensions`.
pub(crate) fn check_relative(relative: &str, extensions: &[&str]) -> Result<(), String> {
    let shown = format!("{relative:?}");
    if relative.is_empty() || relative.contains('\\') || relative.chars().any(char::is_control) {
        return Err(format!(
            "path {shown} must be a nonempty /-separated path without backslashes"
        ));
    }
    let candidate = Path::new(relative);
    if candidate.is_absolute() || relative.starts_with('/') {
        return Err(format!(
            "path {shown} must be relative to the manifest's folder"
        ));
    }
    if relative
        .split('/')
        .any(|segment| segment.is_empty() || segment == "." || segment == "..")
        || candidate
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(format!(
            "path {shown} must stay inside the manifest's folder: no empty, . or .. segments"
        ));
    }
    if !extensions
        .iter()
        .any(|extension| relative.to_lowercase().ends_with(extension))
    {
        return Err(format!(
            "path {shown} must end in {}",
            extensions.join(" or ")
        ));
    }
    Ok(())
}

fn plugin_file(folder: &Path, relative: &str, extensions: &[&str]) -> Result<PluginFile, String> {
    check_relative(relative, extensions)?;
    let shown = format!("{relative:?}");
    let mut current = folder.to_path_buf();
    for segment in relative.split('/') {
        current.push(segment);
        let metadata =
            fs::symlink_metadata(&current).map_err(|error| format!("path {shown}: {error}"))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("path {shown} passes through a symlink"));
        }
    }
    if !fs::symlink_metadata(&current)
        .map_err(|error| format!("path {shown}: {error}"))?
        .is_file()
    {
        return Err(format!("path {shown} is not a regular file"));
    }
    let contents = fs::read(&current).map_err(|error| format!("path {shown}: {error}"))?;
    Ok(PluginFile {
        path: relative.to_owned(),
        contents,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Folder(PathBuf);
    impl Folder {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "lsg-plugins-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(root.join("player")).unwrap();
            fs::write(root.join("player/player.mjs"), "export default {};\n").unwrap();
            fs::write(root.join("player/player.css"), "audio{}\n").unwrap();
            Self(root)
        }
        fn manifest(&self, name: &str, json: &str) -> PathBuf {
            let path = self.0.join("player").join(name);
            fs::write(&path, json).unwrap();
            path
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    const VALID: &str = r#"{"id":"player","apiVersion":1,"version":"1.2.0","module":"player.mjs","styles":["player.css"],"activation":"after-load","pageProperties":["Recording","recording"]}"#;

    fn error(folder: &Folder, json: &str) -> String {
        let path = folder.manifest("lsg-plugin.json", json);
        let error = read_manifest(&path).unwrap_err();
        assert_eq!(error.source, path);
        assert!(error.to_string().contains("lsg-plugin.json"), "{error}");
        error.problem
    }

    #[test]
    fn valid_manifest_reads_files_and_normalizes_properties() {
        let folder = Folder::new();
        let manifest = read_manifest(&folder.manifest("lsg-plugin.json", VALID)).unwrap();
        assert_eq!(manifest.id, "player");
        assert_eq!(manifest.version, "1.2.0");
        assert_eq!(manifest.activation, Some(Activation::AfterLoad));
        assert_eq!(
            manifest.module.as_ref().unwrap().contents,
            b"export default {};\n"
        );
        assert_eq!(
            manifest.output_path(&manifest.styles[0]),
            "plugins/player/player.css"
        );
        assert_eq!(manifest.page_properties, ["recording"]);
    }

    #[test]
    fn rejects_unsupported_api_version_naming_the_supported_one() {
        let folder = Folder::new();
        let problem = error(
            &folder,
            &VALID.replace("\"apiVersion\":1", "\"apiVersion\":2"),
        );
        assert!(problem.contains("unsupported apiVersion 2"), "{problem}");
        assert!(problem.contains("supports apiVersion 1"), "{problem}");
        let problem = error(
            &folder,
            &VALID.replace("\"apiVersion\":1", "\"apiVersion\":\"1\""),
        );
        assert!(problem.contains("unsupported apiVersion"), "{problem}");
    }

    #[test]
    fn rejects_malformed_ids_and_missing_or_unknown_fields() {
        let folder = Folder::new();
        for id in [
            "", "Player", "-player", "player-", "pl--ayer", "pl_ayer", "pl ayer",
        ] {
            let problem = error(&folder, &VALID.replace("\"player\"", &format!("{id:?}")));
            assert!(problem.contains("must be 1 to 64"), "{id}: {problem}");
        }
        assert!(
            error(&folder, &VALID.replace("\"version\":\"1.2.0\",", ""))
                .contains("missing field version")
        );
        assert!(
            error(&folder, &VALID.replace("\"id\":\"player\",", "")).contains("missing field id")
        );
        assert!(
            error(&folder, &VALID.replace("\"apiVersion\":1,", ""))
                .contains("missing field apiVersion")
        );
        assert!(
            error(&folder, &VALID.replace("{", "{\"extra\":1,"))
                .contains("unknown field \"extra\"")
        );
        assert!(error(&folder, "[]").contains("expected a JSON object"));
        assert!(error(&folder, "{").contains("invalid JSON"));
    }

    #[test]
    fn rejects_unknown_activation() {
        let folder = Folder::new();
        let problem = error(&folder, &VALID.replace("after-load", "eager"));
        assert!(
            problem.contains("unknown activation \"eager\""),
            "{problem}"
        );
    }

    #[test]
    fn rejects_escaping_absolute_and_odd_paths() {
        let folder = Folder::new();
        fs::write(folder.0.join("outside.mjs"), "").unwrap();
        for (path, expected) in [
            ("../outside.mjs", "stay inside"),
            ("./player.mjs", "stay inside"),
            ("a//player.mjs", "stay inside"),
            ("/tmp/player.mjs", "relative"),
            ("sub\\player.mjs", "backslashes"),
            ("", "nonempty"),
            ("player.css", "must end in .js or .mjs"),
            ("missing.mjs", "missing.mjs"),
        ] {
            let problem = error(
                &folder,
                &VALID.replace("\"player.mjs\"", &format!("{path:?}")),
            );
            assert!(problem.contains(expected), "{path}: {problem}");
            if !path.is_empty() {
                assert!(problem.contains(&format!("{path:?}")), "{path}: {problem}");
            }
        }
    }

    #[test]
    fn rejects_directories_and_symlinks() {
        let folder = Folder::new();
        fs::create_dir(folder.0.join("player/dir.css")).unwrap();
        let problem = error(&folder, &VALID.replace("\"player.css\"", "\"dir.css\""));
        assert!(problem.contains("not a regular file"), "{problem}");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(
                folder.0.join("player/player.mjs"),
                folder.0.join("player/link.mjs"),
            )
            .unwrap();
            let problem = error(&folder, &VALID.replace("\"player.mjs\"", "\"link.mjs\""));
            assert!(problem.contains("symlink"), "{problem}");
            std::os::unix::fs::symlink(folder.0.join("player"), folder.0.join("player/linked"))
                .unwrap();
            let problem = error(
                &folder,
                &VALID.replace("\"player.mjs\"", "\"linked/player.mjs\""),
            );
            assert!(problem.contains("symlink"), "{problem}");
        }
    }

    #[test]
    fn rejects_colliding_files_within_a_plugin() {
        let folder = Folder::new();
        let problem = error(
            &folder,
            &VALID.replace("[\"player.css\"]", "[\"player.css\",\"PLAYER.css\"]"),
        );
        assert!(problem.contains("collides"), "{problem}");
    }

    #[test]
    fn orders_by_id_and_rejects_duplicates_naming_both_manifests() {
        let folder = Folder::new();
        let zeta = folder.manifest("zeta.json", &VALID.replace("\"player\"", "\"zeta\""));
        let alpha = folder.manifest("alpha.json", &VALID.replace("\"player\"", "\"alpha\""));
        let ids = |paths: &[PathBuf]| {
            read_manifests(paths)
                .unwrap()
                .into_iter()
                .map(|manifest| manifest.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&[zeta.clone(), alpha.clone()]), ["alpha", "zeta"]);
        assert_eq!(ids(&[alpha.clone(), zeta.clone()]), ["alpha", "zeta"]);
        let copy = folder.manifest("copy.json", &VALID.replace("\"player\"", "\"zeta\""));
        let error = read_manifests(&[zeta.clone(), alpha, copy.clone()]).unwrap_err();
        let message = error.to_string();
        assert!(
            message.contains("copy.json") && message.contains("zeta.json"),
            "{message}"
        );
    }

    const BUILD_ONLY: &str = r#"{"id":"lister","apiVersion":1,"version":"1","build":{"command":["./build.sh","--flag"],"blocks":true,"timeoutSeconds":5}}"#;

    #[test]
    fn build_section_makes_module_and_activation_optional() {
        let folder = Folder::new();
        fs::write(folder.0.join("player/build.sh"), "#!/bin/sh\n").unwrap();
        let manifest = read_manifest(&folder.manifest("lsg-plugin.json", BUILD_ONLY)).unwrap();
        assert_eq!(manifest.module, None);
        assert_eq!(manifest.activation, None);
        let Some(BuildStep::Command(build)) = manifest.build else {
            panic!("expected a command");
        };
        assert_eq!(build.command, ["./build.sh", "--flag"]);
        assert!(build.blocks);
        assert_eq!(build.timeout, Duration::from_secs(5));
        let path_command = BUILD_ONLY.replace(
            r#""build":{"command":["./build.sh","--flag"],"blocks":true,"timeoutSeconds":5}"#,
            r#""build":{"command":["node","build.mjs"]}"#,
        );
        let Some(BuildStep::Command(build)) =
            read_manifest(&folder.manifest("lsg-plugin.json", &path_command))
                .unwrap()
                .build
        else {
            panic!("expected a command");
        };
        assert!(!build.blocks);
        assert_eq!(build.timeout, Duration::from_secs(60));
        let both = VALID.replace(
            "\"pageProperties\"",
            "\"build\":{\"command\":[\"node\"]},\"pageProperties\"",
        );
        let manifest = read_manifest(&folder.manifest("lsg-plugin.json", &both)).unwrap();
        assert!(manifest.module.is_some() && manifest.build.is_some());
    }

    #[test]
    fn rejects_malformed_build_sections() {
        let folder = Folder::new();
        fs::write(folder.0.join("player/build.sh"), "").unwrap();
        fs::write(folder.0.join("outside.sh"), "").unwrap();
        let build =
            r#""build":{"command":["./build.sh","--flag"],"blocks":true,"timeoutSeconds":5}"#;
        for (replacement, expected) in [
            (r#""build":{"command":["../outside.sh"]}"#, "stay inside"),
            (r#""build":{"command":["sub/missing.sh"]}"#, "missing.sh"),
            (r#""build":{"command":[]}"#, "nonempty list"),
            (
                r#""build":{"command":["node",1]}"#,
                "list of nonempty strings",
            ),
            (r#""build":{}"#, "missing field build.command"),
            (
                r#""build":{"command":["node"],"timeoutSeconds":0}"#,
                "from 1 to 600",
            ),
            (
                r#""build":{"command":["node"],"timeoutSeconds":601}"#,
                "from 1 to 600",
            ),
            (
                r#""build":{"command":["node"],"blocks":"yes"}"#,
                "true or false",
            ),
            (
                r#""build":{"command":["node"],"shell":true}"#,
                "unknown build field",
            ),
            (r#""build":["node"]"#, "build must be an object"),
            (
                r#""build":{"command":["node"]},"activation":"after-load""#,
                "activation needs a module",
            ),
            (
                r#""build":{"command":["node"]},"styles":["player.css"]"#,
                "styles need a module",
            ),
        ] {
            let problem = error(&folder, &BUILD_ONLY.replace(build, replacement));
            assert!(problem.contains(expected), "{replacement}: {problem}");
        }
        let problem = error(&folder, r#"{"id":"empty","apiVersion":1,"version":"1"}"#);
        assert!(
            problem.contains("a module, a build section or both"),
            "{problem}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn process_output_over_the_limit_fails() {
        use std::os::unix::fs::PermissionsExt;
        let folder = Folder::new();
        let script = folder.0.join("player/build.sh");
        fs::write(
            &script,
            "#!/bin/sh\ncat > /dev/null\nwhile :; do echo 0123456789; done\n",
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        let manifest = read_manifest(&folder.manifest("lsg-plugin.json", BUILD_ONLY)).unwrap();
        let mut plugin = ProcessPlugin::new(&manifest).unwrap();
        plugin.output_limit = 100;
        let view = crate::publication::PublicationView::default();
        let error = plugin
            .contribute(&PluginView::new(&view, &[], false))
            .unwrap_err();
        assert!(error.contains("more than 100 bytes"), "{error}");
    }

    /// Issue #2216: on Linux, starting a script fails with `ETXTBSY` while any process holds
    /// it open for writing. A process that another thread forks between writing the script and
    /// closing it holds the script open until that process starts its own program, so a
    /// script written just before it runs, as every build-plugin test does, could fail to
    /// start. Other threads fork here on purpose, to make that overlap likely. macOS does not refuse
    /// to start such a script, so the test runs on Linux only.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_script_written_while_other_threads_start_processes_still_starts() {
        use std::os::unix::fs::PermissionsExt;
        let folder = Folder::new();
        let script = folder.0.join("player/build.sh");
        fs::write(&script, "").unwrap();
        let manifest = read_manifest(&folder.manifest("lsg-plugin.json", BUILD_ONLY)).unwrap();
        let plugin = ProcessPlugin::new(&manifest).unwrap();
        let view = crate::publication::PublicationView::default();
        let stop = AtomicBool::new(false);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    while !stop.load(Ordering::Relaxed) {
                        let _ = Command::new("true").status();
                    }
                });
            }
            for round in 0..300 {
                let _ = fs::remove_file(&script);
                fs::write(
                    &script,
                    "#!/bin/sh\ncat > /dev/null\necho '{\"apiVersion\":1,\"contributions\":[]}'\n",
                )
                .unwrap();
                fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
                let result = plugin.contribute(&PluginView::new(&view, &[], false));
                if let Err(error) = result {
                    stop.store(true, Ordering::Relaxed);
                    panic!("round {round}: {error}");
                }
            }
            stop.store(true, Ordering::Relaxed);
        });
    }

    #[test]
    fn page_values_keep_only_named_visible_properties() {
        let folder = Folder::new();
        let manifest = read_manifest(&folder.manifest("lsg-plugin.json", VALID)).unwrap();
        let values = manifest.page_values([
            ("type", "episode"),
            ("recording", " https://example.com/a.mp3 "),
        ]);
        assert_eq!(
            values,
            BTreeMap::from([(
                "recording".to_owned(),
                "https://example.com/a.mp3".to_owned()
            )])
        );
        assert!(manifest.page_values([("type", "episode")]).is_empty());
    }
}
