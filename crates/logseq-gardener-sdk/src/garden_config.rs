//! Read publication settings without evaluating EDN or following symlinks.
use std::fs;
use std::io::Read;
use std::path::Path;

const MAX_BYTES: usize = 1_048_576;
const MAX_DEPTH: usize = 64;
const MAX_FORMS: usize = 100_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReferenceConfig {
    pub threshold: i64,
    pub open_depth: i64,
    pub properties: bool,
    pub properties_collapsed: bool,
    pub sequence: bool,
    pub hidden_properties: Vec<String>,
}
impl Default for ReferenceConfig {
    fn default() -> Self {
        Self {
            threshold: 100,
            open_depth: 2,
            properties: false,
            properties_collapsed: true,
            sequence: true,
            hidden_properties: Vec::new(),
        }
    }
}

/// The property keys a collection of keywords such as `#{:Secret :next}` names, without
/// their colons and in lower case, or `None` when the form holds anything else.
pub(crate) fn property_keys(form: Form) -> Option<Vec<String>> {
    let Form::Collection { items, .. } = form else {
        return None;
    };
    items
        .into_iter()
        .map(|item| match item {
            Form::Atom(v) if v.starts_with(':') && v.len() > 1 => Some(v[1..].to_lowercase()),
            _ => None,
        })
        .collect()
}

#[derive(Debug)]
pub(crate) enum Form {
    Atom(String),
    Str(String),
    Map(Vec<(Form, Form)>),
    /// A vector, list or set; `vector` is true for `[...]`.
    Collection {
        items: Vec<Form>,
        vector: bool,
    },
    Other,
}
struct Reader<'a> {
    input: &'a [u8],
    pos: usize,
    work: usize,
}
impl Reader<'_> {
    fn whitespace(&mut self) {
        loop {
            while self
                .input
                .get(self.pos)
                .is_some_and(|c| c.is_ascii_whitespace() || *c == b',')
            {
                self.pos += 1;
            }
            if self.input.get(self.pos) != Some(&b';') {
                break;
            }
            while self.input.get(self.pos).is_some_and(|c| *c != b'\n') {
                self.pos += 1;
            }
        }
    }

    fn string(&mut self) -> Result<String, &'static str> {
        let mut text = Vec::new();
        loop {
            match self.input.get(self.pos).copied() {
                Some(b'\\') => {
                    self.pos += 1;
                    let escaped = *self.input.get(self.pos).ok_or("unterminated string")?;
                    text.push(match escaped {
                        b'n' => b'\n',
                        b't' => b'\t',
                        b'r' => b'\r',
                        other => other,
                    });
                    self.pos += 1;
                }
                Some(b'"') => {
                    self.pos += 1;
                    return String::from_utf8(text).map_err(|_| "invalid UTF-8");
                }
                Some(byte) => {
                    text.push(byte);
                    self.pos += 1;
                }
                None => return Err("unterminated string"),
            }
        }
    }

    fn collection(&mut self, close: u8, map: bool, depth: usize) -> Result<Form, &'static str> {
        // Retain the outer map, maps and vectors in its values, and vectors in those maps,
        // such as `:default-home {:sidebar [..]}`. Nested values are never evaluated.
        let mut values = Vec::new();
        let mut count = 0;
        loop {
            self.whitespace();
            if self.input.get(self.pos) == Some(&close) {
                self.pos += 1;
                break;
            }
            if self.input.get(self.pos..self.pos + 2) == Some(b"#_") {
                self.pos += 2;
                self.form(depth + 1)?.ok_or("missing discarded form")?;
                continue;
            }
            let value = self.form(depth + 1)?.ok_or("unterminated collection")?;
            count += 1;
            if (map && depth <= 1) || (!map && (depth == 1 || depth == 2)) {
                values.push(value);
            }
        }
        if map && count % 2 != 0 {
            return Err("map has an unmatched key");
        }
        if !map && (depth == 1 || depth == 2) {
            return Ok(Form::Collection {
                items: values,
                vector: close == b']',
            });
        }
        if !map || depth > 1 {
            return Ok(Form::Other);
        }
        let mut pairs = Vec::new();
        let mut values = values.into_iter();
        while let Some(key) = values.next() {
            pairs.push((key, values.next().unwrap()));
        }
        Ok(Form::Map(pairs))
    }

    fn form(&mut self, depth: usize) -> Result<Option<Form>, &'static str> {
        if depth > MAX_DEPTH {
            return Err("nesting exceeds 64 levels");
        }
        if self.work >= MAX_FORMS {
            return Err("form count exceeds 100000");
        }
        self.work += 1;
        self.whitespace();
        while self.input.get(self.pos..self.pos + 2) == Some(b"#_") {
            self.pos += 2;
            self.form(depth + 1)?.ok_or("missing discarded form")?;
            self.whitespace();
        }
        let Some(c) = self.input.get(self.pos).copied() else {
            return Ok(None);
        };
        self.pos += 1;
        if c == b'"' {
            return self.string().map(|text| Some(Form::Str(text)));
        }
        if matches!(c, b'{' | b'[' | b'(') {
            let close = match c {
                b'{' => b'}',
                b'[' => b']',
                _ => b')',
            };
            return self.collection(close, c == b'{', depth).map(Some);
        }
        if matches!(c, b'}' | b']' | b')') {
            return Err("unexpected closing delimiter");
        }
        // Sets have collection semantics, never map key/value semantics.
        if c == b'#' && self.input.get(self.pos) == Some(&b'{') {
            self.pos += 1;
            return self.collection(b'}', false, depth).map(Some);
        }
        let start = self.pos - 1;
        if c == b'\\'
            && self
                .input
                .get(self.pos)
                .is_some_and(|b| b"{}[]()\";".contains(b))
        {
            self.pos += 1;
        } else {
            while self
                .input
                .get(self.pos)
                .is_some_and(|c| !c.is_ascii_whitespace() && !b",{}[]()\";".contains(c))
            {
                self.pos += 1;
            }
        }
        let atom =
            std::str::from_utf8(&self.input[start..self.pos]).map_err(|_| "invalid UTF-8")?;
        if atom.starts_with("##") {
            // EDN symbolic floating-point values are complete scalar forms.
            return match atom {
                "##Inf" | "##-Inf" | "##NaN" => Ok(Some(Form::Other)),
                _ => Err("unsupported symbolic value"),
            };
        }
        if atom.starts_with('#') {
            // Tagged values (including #inst and #uuid) are consumed as one form.
            // Reading the payload does not invoke a tag reader or evaluate code.
            self.form(depth + 1)?.ok_or("missing tagged value")?;
            return Ok(Some(Form::Other));
        }
        Ok(Some(Form::Atom(atom.to_owned())))
    }
}

fn defaults(reason: &str) -> (ReferenceConfig, Vec<String>) {
    (
        ReferenceConfig::default(),
        vec![format!("Reference settings use defaults: {reason}")],
    )
}

/// Read the top-level map, keeping its keys and direct collection values.
pub(crate) fn top_level(text: &str) -> Result<Vec<(Form, Form)>, &'static str> {
    if text.len() > MAX_BYTES {
        return Err("config.edn exceeds 1 MiB");
    }
    let mut reader = Reader {
        input: text.as_bytes(),
        pos: 0,
        work: 0,
    };
    let pairs = match reader.form(0)? {
        Some(Form::Map(pairs)) => pairs,
        _ => return Err("config.edn must contain an EDN map"),
    };
    match reader.form(0)? {
        None => Ok(pairs),
        Some(_) => Err("extra EDN config content"),
    }
}

pub(crate) fn parse(text: &str) -> (ReferenceConfig, Vec<String>) {
    let mut result = ReferenceConfig::default();
    let pairs = match top_level(text) {
        Ok(pairs) => pairs,
        Err(reason) => return defaults(reason),
    };
    let mut diagnostics = Vec::new();
    for (key, value) in pairs {
        let Form::Atom(key) = key else {
            continue;
        };
        let boolean = match key.as_str() {
            ":publishing/page-properties?" => Some((&mut result.properties, false)),
            ":publishing/page-properties-collapsed?" => {
                Some((&mut result.properties_collapsed, true))
            }
            ":publishing/page-sequence?" => Some((&mut result.sequence, true)),
            _ => None,
        };
        if let Some((destination, default)) = boolean {
            match value {
                Form::Atom(ref v) if v == "true" => *destination = true,
                Form::Atom(ref v) if v == "false" => *destination = false,
                _ => {
                    *destination = default;
                    diagnostics.push(format!(
                        "Publication setting {key} is not a boolean; using its default"
                    ));
                }
            }
            continue;
        }
        if key == ":block-hidden-properties" {
            match property_keys(value) {
                Some(keys) => result.hidden_properties = keys,
                None => diagnostics.push(
                    "Hidden properties must be a collection of keywords; using the default".into(),
                ),
            }
            continue;
        }
        let destination = match key.as_str() {
            ":ref/linked-references-collapsed-threshold" => &mut result.threshold,
            ":ref/default-open-blocks-level" => &mut result.open_depth,
            _ => continue,
        };
        if let Form::Atom(value) = value
            && let Ok(value) = value.parse::<i64>()
        {
            *destination = value;
        } else {
            diagnostics.push(format!(
                "Reference setting {key} is not a supported integer; using its default"
            ));
            *destination = if key.ends_with("threshold") { 100 } else { 2 };
        }
    }
    (result, diagnostics)
}

/// Read `logseq/config.edn` as text; `Ok(None)` means the garden has no config.
pub(crate) fn read_text(root: &Path) -> Result<Option<String>, &'static str> {
    let directory = root.join("logseq");
    let path = directory.join("config.edn");
    for component in [&directory, &path] {
        match fs::symlink_metadata(component) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Ok(meta) if !meta.file_type().is_symlink() => {}
            _ => return Err("config path is unavailable or a symlink"),
        }
    }
    let meta = fs::metadata(&path).map_err(|_| "cannot read config.edn")?;
    if !meta.is_file() {
        return Err("config.edn must be a regular file");
    }
    if meta.len() > MAX_BYTES as u64 {
        return Err("config.edn exceeds 1 MiB");
    }
    let mut content = Vec::new();
    fs::File::open(&path)
        .and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut content))
        .map_err(|_| "cannot read config.edn")?;
    if content.len() > MAX_BYTES {
        return Err("config.edn exceeds 1 MiB");
    }
    String::from_utf8(content)
        .map(Some)
        .map_err(|_| "cannot read config.edn as UTF-8")
}

/// The string entries of `:hidden`, Logseq's list of path prefixes to leave out of the graph.
///
/// A config that cannot be read or parsed hides nothing; the settings readers report it.
pub(crate) fn hidden_patterns(root: &Path) -> Vec<String> {
    let Ok(Some(text)) = read_text(root) else {
        return Vec::new();
    };
    let Ok(pairs) = top_level(&text) else {
        return Vec::new();
    };
    pairs
        .into_iter()
        .filter_map(|(key, value)| match (key, value) {
            (Form::Atom(key), Form::Collection { items, .. }) if key == ":hidden" => Some(items),
            _ => None,
        })
        .next_back()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| match value {
            Form::Str(pattern) => Some(pattern),
            _ => None,
        })
        .collect()
}

/// The string that `:default-home {:page "…"}` names as the garden's home page, and the
/// start and end of its literal in `text`, quotes included. `None` when the config does not
/// parse, has no such string, or writes a discarded form before it.
pub(crate) fn default_home_page(text: &str) -> Option<(String, usize, usize)> {
    if text.len() > MAX_BYTES {
        return None;
    }
    let mut reader = Reader {
        input: text.as_bytes(),
        pos: 0,
        work: 0,
    };
    reader.whitespace();
    reader.open_map()?;
    loop {
        let key = reader.map_key()?;
        if !matches!(&key, Form::Atom(key) if key == ":default-home") {
            reader.form(1).ok()??;
            continue;
        }
        reader.whitespace();
        reader.open_map()?;
        loop {
            let key = reader.map_key()?;
            reader.whitespace();
            let start = reader.pos;
            let value = reader.form(2).ok()??;
            if matches!(&key, Form::Atom(key) if key == ":page") {
                return match value {
                    Form::Str(page) if reader.input.get(start) == Some(&b'"') => {
                        Some((page, start, reader.pos))
                    }
                    _ => None,
                };
            }
        }
    }
}

impl Reader<'_> {
    /// Step over the `{` that opens a map, or `None` when the next character is another.
    fn open_map(&mut self) -> Option<()> {
        (self.input.get(self.pos) == Some(&b'{')).then(|| self.pos += 1)
    }

    /// The next key of the map the reader is in, or `None` at the map's end and for text
    /// that does not parse.
    fn map_key(&mut self) -> Option<Form> {
        self.whitespace();
        if matches!(self.input.get(self.pos), None | Some(b'}')) {
            return None;
        }
        self.form(1).ok()?
    }
}

/// The string literals in `logseq/config.edn` that name pages a rename may change: each
/// string in the top-level `:favorites` vector and each target of the top-level
/// `:lsg/redirects` map, with the start and end of its literal in `text`, quotes included.
/// A redirect's old name, a form other than a string and a string after a discarded form
/// `#_` are left out. Empty when the config does not parse.
pub(crate) fn renamable_names(text: &str) -> Vec<ConfigName> {
    if text.len() > MAX_BYTES {
        return Vec::new();
    }
    let mut reader = Reader {
        input: text.as_bytes(),
        pos: 0,
        work: 0,
    };
    let mut found = Vec::new();
    if reader.renamable_names(&mut found).is_none() {
        return Vec::new();
    }
    found
}

/// Which setting of `logseq/config.edn` a [`ConfigName`] comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConfigSetting {
    Favorites,
    Redirects,
}

/// A page name written as a string in `logseq/config.edn`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ConfigName {
    pub setting: ConfigSetting,
    pub name: String,
    /// The literal's start and end in the text, quotes included.
    pub start: usize,
    pub end: usize,
}

impl Reader<'_> {
    fn renamable_names(&mut self, found: &mut Vec<ConfigName>) -> Option<()> {
        self.whitespace();
        self.open_map()?;
        loop {
            let Some(key) = self.map_key() else {
                self.whitespace();
                return (self.input.get(self.pos) == Some(&b'}')).then_some(());
            };
            self.whitespace();
            match &key {
                Form::Atom(key)
                    if key == ":favorites" && self.input.get(self.pos) == Some(&b'[') =>
                {
                    self.pos += 1;
                    loop {
                        self.whitespace();
                        match self.input.get(self.pos) {
                            Some(b']') => {
                                self.pos += 1;
                                break;
                            }
                            None => return None,
                            _ => {}
                        }
                        self.string_item(ConfigSetting::Favorites, found)?;
                    }
                }
                Form::Atom(key)
                    if key == ":lsg/redirects" && self.input.get(self.pos) == Some(&b'{') =>
                {
                    self.pos += 1;
                    while self.map_key().is_some() {
                        self.whitespace();
                        self.string_item(ConfigSetting::Redirects, found)?;
                    }
                    self.whitespace();
                    (self.input.get(self.pos) == Some(&b'}')).then(|| self.pos += 1)?;
                }
                _ => {
                    self.form(1).ok()??;
                }
            }
        }
    }

    /// Read one form at depth 2, after any discarded forms, recording it when it is a string
    /// literal.
    fn string_item(&mut self, setting: ConfigSetting, found: &mut Vec<ConfigName>) -> Option<()> {
        self.whitespace();
        while self.input.get(self.pos..self.pos + 2) == Some(b"#_") {
            self.pos += 2;
            self.form(3).ok()??;
            self.whitespace();
        }
        if matches!(self.input.get(self.pos), Some(b']' | b'}')) {
            // A discarded form was the collection's last.
            return Some(());
        }
        let start = self.pos;
        let value = self.form(2).ok()??;
        if let Form::Str(name) = value
            && self.input.get(start) == Some(&b'"')
        {
            found.push(ConfigName {
                setting,
                name,
                start,
                end: self.pos,
            });
        }
        Some(())
    }
}

/// Where the top-level `:favorites` setting sits in `logseq/config.edn`, for an edit that
/// adds or removes one of its entries without touching the rest of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FavoritesLayout {
    /// The value of `:favorites`, or `None` when the map has no such key.
    pub value: Option<FavoritesValue>,
    /// The offset of the `{` that opens the top-level map.
    pub map_start: usize,
    /// The offset of the `}` that closes the top-level map.
    pub map_end: usize,
}

/// The value of `:favorites` and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FavoritesValue {
    /// The value's start and end in the text.
    pub start: usize,
    pub end: usize,
    /// Whether the value is a vector, `[…]`. Anything else, such as `nil`, holds no entries.
    pub vector: bool,
    /// The vector's string entries in order, with their ranges.
    pub entries: Vec<ConfigName>,
}

/// Find the top-level `:favorites` value and the end of the top-level map. `None` when the
/// config does not parse. When the map writes `:favorites` more than once, the last one wins,
/// as it does for each other setting `lsg` reads.
pub(crate) fn favorites_layout(text: &str) -> Option<FavoritesLayout> {
    if text.len() > MAX_BYTES {
        return None;
    }
    let mut reader = Reader {
        input: text.as_bytes(),
        pos: 0,
        work: 0,
    };
    reader.whitespace();
    let map_start = reader.pos;
    reader.open_map()?;
    let mut value = None;
    loop {
        let Some(key) = reader.map_key() else {
            reader.whitespace();
            if reader.input.get(reader.pos) != Some(&b'}') {
                return None;
            }
            let map_end = reader.pos;
            reader.pos += 1;
            reader.whitespace();
            return (reader.pos == reader.input.len()).then_some(FavoritesLayout {
                value,
                map_start,
                map_end,
            });
        };
        reader.whitespace();
        if !matches!(&key, Form::Atom(key) if key == ":favorites") {
            reader.form(1).ok()??;
            continue;
        }
        // Discarded forms before the value belong to no setting.
        while reader.input.get(reader.pos..reader.pos + 2) == Some(b"#_") {
            reader.pos += 2;
            reader.form(2).ok()??;
            reader.whitespace();
        }
        let start = reader.pos;
        if reader.input.get(reader.pos) == Some(&b'[') {
            reader.pos += 1;
            let mut entries = Vec::new();
            loop {
                reader.whitespace();
                match reader.input.get(reader.pos) {
                    Some(b']') => {
                        reader.pos += 1;
                        break;
                    }
                    None => return None,
                    _ => {}
                }
                reader.string_item(ConfigSetting::Favorites, &mut entries)?;
            }
            value = Some(FavoritesValue {
                start,
                end: reader.pos,
                vector: true,
                entries,
            });
        } else {
            reader.form(1).ok()??;
            value = Some(FavoritesValue {
                start,
                end: reader.pos,
                vector: false,
                entries: Vec::new(),
            });
        }
    }
}

pub(crate) fn read(root: &Path) -> (ReferenceConfig, Vec<String>) {
    match read_text(root) {
        Ok(None) => (ReferenceConfig::default(), Vec::new()),
        Ok(Some(text)) => parse(&text),
        Err(reason) => defaults(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_property_booleans_and_hidden_keywords_use_top_level_only() {
        let (config, diagnostics) = parse(
            "{:publishing/page-properties? true :publishing/page-properties-collapsed? false :publishing/page-sequence? false :block-hidden-properties #{:Secret :next} :nested {:publishing/page-properties? false}}",
        );
        assert!(config.properties);
        assert!(!config.properties_collapsed);
        assert!(!config.sequence);
        assert_eq!(config.hidden_properties, ["secret", "next"]);
        assert!(diagnostics.is_empty());
        let (invalid, diagnostics) =
            parse("{:publishing/page-properties? 1 :block-hidden-properties [1]}");
        assert!(!invalid.properties);
        assert!(invalid.hidden_properties.is_empty());
        assert_eq!(diagnostics.len(), 2);
        let (nested, _) = parse(
            "{:nested {:publishing/page-properties? true} :text \":publishing/page-properties? true\"}",
        );
        assert!(!nested.properties);
    }

    #[test]
    fn zero_and_signed_integer_overrides_are_preserved() {
        let (config, diagnostics) = parse(
            "{:ref/linked-references-collapsed-threshold 0 :ref/default-open-blocks-level -3}",
        );
        assert_eq!(
            config,
            ReferenceConfig {
                threshold: 0,
                open_depth: -3,
                ..ReferenceConfig::default()
            }
        );
        assert!(diagnostics.is_empty());
        assert_eq!(parse("{:ref/default-open-blocks-level +4}").0.open_depth, 4);
    }

    #[test]
    fn comments_strings_nested_and_discarded_forms_do_not_change_settings() {
        let input = r##"{; :ref/default-open-blocks-level 99
            :note ":ref/default-open-blocks-level 8"
            :nested {:ref/default-open-blocks-level 9}
            #_ :ref/linked-references-collapsed-threshold #_ 0
            :ref/default-open-blocks-level 2 #_ {:ignored true}}
            #_ {:ref/default-open-blocks-level 99}"##;
        let (config, errors) = parse(input);
        assert_eq!(config, ReferenceConfig::default());
        assert!(errors.is_empty(), "{errors:?}");
        // The outer discard consumes the next readable form after the inner discard.
        assert_eq!(
            parse("{#_ #_ :discarded 99 :ref/default-open-blocks-level 4}")
                .0
                .open_depth,
            4
        );
    }

    #[test]
    fn common_edn_values_do_not_consume_neighboring_settings() {
        let input = r##"{:set #{:a :b :c} :empty #{} :list (a b c)
            :date #inst "2026-10-23T00:00:00Z" :id #uuid "not-evaluated"
            :custom #app/data {:nested #{:one}} :infinite ##Inf :negative ##-Inf :nan ##NaN
            :ratio 1/2 :big 1N :decimal 2M :boolean true :nil nil
            :characters [\; \" \} \newline] :escaped "quote: \" slash: \\"
            :ref/default-open-blocks-level 5 :ref/linked-references-collapsed-threshold 7}"##;
        let (config, diagnostics) = parse(input);
        assert_eq!(
            config,
            ReferenceConfig {
                threshold: 7,
                open_depth: 5,
                ..ReferenceConfig::default()
            }
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn malformed_and_non_integer_settings_use_defaults_with_diagnostics() {
        for input in [
            r#"{:ref/default-open-blocks-level "2"}"#,
            "{:ref/default-open-blocks-level [2]}",
            "{:ref/default-open-blocks-level ##Inf}",
            "{:ref/default-open-blocks-level 9223372036854775808}",
            "{:ref/default-open-blocks-level 2",
            "{} {}",
            "{:a}",
            "{:x [)}",
            "{:x #inst}",
            "{:x #_}",
            r#"{:x "unterminated}"#,
        ] {
            let (config, diagnostics) = parse(input);
            assert_eq!(config, ReferenceConfig::default(), "{input}");
            assert!(!diagnostics.is_empty(), "{input}");
        }
        // A bad value only defaults its own key.
        assert_eq!(
            parse(
                "{:ref/default-open-blocks-level nil :ref/linked-references-collapsed-threshold 9}"
            )
            .0
            .threshold,
            9
        );
    }

    #[test]
    fn reader_enforces_size_depth_and_form_limits() {
        assert!(parse(&" ".repeat(MAX_BYTES + 1)).1[0].contains("1 MiB"));
        let deep = format!(
            "{{:x {}0{}}}",
            "[".repeat(MAX_DEPTH + 1),
            "]".repeat(MAX_DEPTH + 1)
        );
        assert!(parse(&deep).1[0].contains("64 levels"));
        let work = format!("{{:x [{}]}}", "0 ".repeat(MAX_FORMS));
        assert!(parse(&work).1[0].contains("100000"));
        let boundary = format!("{{}}{}", " ".repeat(MAX_BYTES - 2));
        assert!(parse(&boundary).1.is_empty());
    }

    #[test]
    fn read_handles_absent_invalid_and_oversized_files() {
        let root = std::env::temp_dir().join(format!(
            "gardener-reference-config-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir_all(&root).unwrap();
        assert_eq!(read(&root), (ReferenceConfig::default(), vec![]));
        fs::create_dir(root.join("logseq")).unwrap();
        let path = root.join("logseq/config.edn");
        fs::write(&path, "{:ref/default-open-blocks-level 0}").unwrap();
        assert_eq!(read(&root).0.open_depth, 0);
        fs::write(&path, [0xff]).unwrap();
        assert!(read(&root).1[0].contains("UTF-8"));
        fs::write(&path, vec![b' '; MAX_BYTES + 1]).unwrap();
        assert!(read(&root).1[0].contains("1 MiB"));
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(read(&root).1[0].contains("regular file"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn hidden_patterns_keep_the_string_entries_of_the_last_hidden_vector() {
        let root = std::env::temp_dir().join(format!(
            "gardener-hidden-config-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir_all(root.join("logseq")).unwrap();
        assert!(hidden_patterns(&root).is_empty());
        let path = root.join("logseq/config.edn");
        fs::write(
            &path,
            r#"{;; :hidden ["/commented"]
             :hidden ["/archived" "README.md" :keyword "../CLAUDE.md"]
             :nested {:hidden ["nested"]}}"#,
        )
        .unwrap();
        assert_eq!(
            hidden_patterns(&root),
            ["/archived", "README.md", "../CLAUDE.md"]
        );
        fs::write(&path, "{:hidden [").unwrap();
        assert!(hidden_patterns(&root).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn read_refuses_symlinked_config_and_logseq_directory() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!(
            "gardener-reference-symlink-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir_all(root.join("logseq")).unwrap();
        let real = root.join("real.edn");
        fs::write(&real, "{:ref/default-open-blocks-level 9}").unwrap();
        symlink(&real, root.join("logseq/config.edn")).unwrap();
        assert!(read(&root).1[0].contains("symlink"));
        fs::remove_file(root.join("logseq/config.edn")).unwrap();
        fs::remove_dir(root.join("logseq")).unwrap();
        fs::create_dir(root.join("real-logseq")).unwrap();
        symlink(root.join("real-logseq"), root.join("logseq")).unwrap();
        assert!(read(&root).1[0].contains("symlink"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn finds_the_home_page_string_and_its_range() {
        let text = "{;; home\n :hidden [\"a\"]\n :default-home {:sidebar [\"x\"] :page \"My \\\"Home\\\"\"}\n :other 1}";
        let (page, start, end) = default_home_page(text).unwrap();
        assert_eq!(page, "My \"Home\"");
        assert_eq!(&text[start..end], "\"My \\\"Home\\\"\"");
        assert_eq!(default_home_page("{:default-home {:sidebar \"x\"}}"), None);
        assert_eq!(default_home_page("{:default-home {:page :keyword}}"), None);
        assert_eq!(
            default_home_page("{:default-home {:page #_ 1 \"x\"}}"),
            None
        );
        assert_eq!(default_home_page("{:a {:page \"x\"}}"), None);
        assert_eq!(default_home_page("{:default-home"), None);
    }

    #[test]
    fn finds_the_favorites_vector_its_entries_and_the_end_of_the_map() {
        let text = "{:a 1\n :favorites [\"Fruit\" :x \"Pie\"] ; note\n}\n";
        let layout = favorites_layout(text).unwrap();
        let value = layout.value.unwrap();
        assert!(value.vector);
        assert_eq!(&text[value.start..value.end], "[\"Fruit\" :x \"Pie\"]");
        let names: Vec<&str> = value.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["Fruit", "Pie"]);
        assert_eq!(&text[layout.map_end..], "}\n");

        let layout = favorites_layout("{:favorites nil :b 2}").unwrap();
        let value = layout.value.unwrap();
        assert!(!value.vector);
        assert_eq!((value.start, value.end), (12, 15));

        assert_eq!(favorites_layout("{:b 2}").unwrap().value, None);
        assert_eq!(favorites_layout("{:favorites [\"a\"").map(|_| ()), None);
        assert_eq!(favorites_layout("{} {}").map(|_| ()), None);
    }

    #[test]
    fn finds_favorites_and_redirect_targets_with_their_ranges() {
        let text = "{:hidden [\"a\"]\n :favorites [\"Fruit\" :x #_ \"skip\" \"Fruit/Apple\"]\n :nested {:favorites [\"no\"]}\n :lsg/redirects {\"Old\" \"New \\\"One\\\"\" \"Old2\" :kw}}";
        let found = renamable_names(text);
        let names: Vec<(ConfigSetting, &str, &str)> = found
            .iter()
            .map(|name| {
                (
                    name.setting,
                    name.name.as_str(),
                    &text[name.start..name.end],
                )
            })
            .collect();
        assert_eq!(
            names,
            [
                (ConfigSetting::Favorites, "Fruit", "\"Fruit\""),
                (ConfigSetting::Favorites, "Fruit/Apple", "\"Fruit/Apple\""),
                (
                    ConfigSetting::Redirects,
                    "New \"One\"",
                    "\"New \\\"One\\\"\""
                ),
            ]
        );
        assert!(renamable_names("{:favorites [\"a\"").is_empty());
        assert!(renamable_names("{:lsg/redirects {\"a\"}}").is_empty());
        assert!(renamable_names("{:a 1}").is_empty());
    }
}
