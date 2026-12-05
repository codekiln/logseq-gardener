//! Favicons: the checked `:lsg/favicon` files, their output names and the page links.
//!
//! A garden names its browser-tab icons with `:lsg/favicon` in its own `logseq/config.edn`; see
//! [`crate::garden_settings::read_favicon`]. The publisher copies each file unchanged to the
//! name this module gives it and adds the links that [`Favicons::head`] returns to every full
//! page.
//!
//! ```
//! use logseq_gardener_sdk::garden_settings::parse_favicon;
//!
//! let favicons = parse_favicon(
//!     r#"{:lsg/favicon {:svg "favicon.svg"}}"#,
//!     std::path::Path::new("."),
//! );
//! // The file is checked, so a missing file stops the build with a message.
//! assert!(favicons.unwrap_err().to_string().contains("favicon.svg"));
//! ```

use std::fmt;
use std::path::Path;

use crate::install::{png_size, read_inside};

/// The ICO file, at the conventional name so a garden at a host root also answers the
/// browser's automatic request.
pub const ICO_ROUTE: &str = "favicon.ico";
/// The PNG favicon.
pub const PNG_ROUTE: &str = "lsg-favicon.png";
/// The SVG favicon.
pub const SVG_ROUTE: &str = "lsg-favicon.svg";
/// The touch icon that iOS uses for a Home Screen bookmark.
pub const TOUCH_ROUTE: &str = "lsg-apple-touch-icon.png";

/// The largest accepted file for any entry. KB is 1,000.
pub const MAX_BYTES: u64 = 100_000;
/// The smallest accepted touch icon side, in pixels.
pub const TOUCH_MIN_SIDE: u32 = 120;
/// The largest accepted touch icon side, in pixels.
pub const TOUCH_MAX_SIDE: u32 = 1024;

/// An `:lsg/favicon` value or file that cannot be used. The build stops before it writes output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaviconError {
    /// What is wrong, naming the entry and the path when a file failed.
    pub problem: String,
}

impl fmt::Display for FaviconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "logseq/config.edn: :lsg/favicon {}", self.problem)
    }
}

impl std::error::Error for FaviconError {}

/// One kind of favicon entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// `:ico`, written to [`ICO_ROUTE`].
    Ico,
    /// `:png`, written to [`PNG_ROUTE`].
    Png,
    /// `:svg`, written to [`SVG_ROUTE`].
    Svg,
    /// `:apple-touch-icon`, written to [`TOUCH_ROUTE`].
    Touch,
}

impl Kind {
    /// Every kind, in the order the links appear in a page's head.
    pub const ALL: [Self; 4] = [Self::Ico, Self::Png, Self::Svg, Self::Touch];

    /// The entry's key in the `:lsg/favicon` map.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Ico => ":ico",
            Self::Png => ":png",
            Self::Svg => ":svg",
            Self::Touch => ":apple-touch-icon",
        }
    }

    /// The kind whose key is `key`, if any.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// The file's name at the site root.
    #[must_use]
    pub fn route(self) -> &'static str {
        match self {
            Self::Ico => ICO_ROUTE,
            Self::Png => PNG_ROUTE,
            Self::Svg => SVG_ROUTE,
            Self::Touch => TOUCH_ROUTE,
        }
    }
}

/// A checked favicon file: its kind, its bytes and, for a PNG, its side in pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Favicon {
    kind: Kind,
    side: Option<u32>,
    bytes: Vec<u8>,
}

impl Favicon {
    /// Read and check the file at `path`, relative to the garden folder `root`.
    ///
    /// # Errors
    ///
    /// Returns an error naming the entry, the path and the check that failed: a path outside the
    /// garden folder, a missing or unreadable file, a file over 100 KB, or a file that does not
    /// match its entry's format.
    pub fn read(root: &Path, kind: Kind, path: &str) -> Result<Self, FaviconError> {
        let fail = |check: &str| FaviconError {
            problem: format!("{} {path:?}: {check}", kind.key()),
        };
        let bytes = read_inside(root, path, MAX_BYTES).map_err(|check| fail(&check))?;
        let side = match kind {
            Kind::Ico => {
                if !is_ico(&bytes) {
                    return Err(fail("the file is not an ICO image"));
                }
                None
            }
            Kind::Svg => {
                if !is_svg(&bytes) {
                    return Err(fail(
                        "the file is not an SVG image; its first element must be <svg",
                    ));
                }
                None
            }
            Kind::Png | Kind::Touch => {
                let (width, height) = png_size(&bytes)
                    .ok_or_else(|| fail("the file is not a PNG image; use a square PNG"))?;
                if width != height {
                    return Err(fail(&format!(
                        "the image is {width} by {height} pixels; it must be square"
                    )));
                }
                if kind == Kind::Touch && !(TOUCH_MIN_SIDE..=TOUCH_MAX_SIDE).contains(&width) {
                    return Err(fail(&format!(
                        "the image is {width} by {height} pixels; each side must be {TOUCH_MIN_SIDE} to {TOUCH_MAX_SIDE}"
                    )));
                }
                Some(width)
            }
        };
        Ok(Self { kind, side, bytes })
    }

    /// The entry this file was named by.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The file's bytes, written unchanged to [`Kind::route`].
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The link element for this file. Its URL is relative to the site root.
    fn link(&self) -> String {
        let route = self.kind.route();
        match (self.kind, self.side) {
            (Kind::Ico, _) => format!("<link rel=\"icon\" href=\"{route}\">"),
            (Kind::Png, Some(side)) => format!(
                "<link rel=\"icon\" type=\"image/png\" sizes=\"{side}x{side}\" href=\"{route}\">"
            ),
            (Kind::Png, None) => format!("<link rel=\"icon\" type=\"image/png\" href=\"{route}\">"),
            (Kind::Svg, _) => {
                format!("<link rel=\"icon\" type=\"image/svg+xml\" href=\"{route}\">")
            }
            (Kind::Touch, _) => format!("<link rel=\"apple-touch-icon\" href=\"{route}\">"),
        }
    }
}

/// The checked `:lsg/favicon` files: at least one, at most one of each kind, in head order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Favicons(Vec<Favicon>);

impl Favicons {
    /// Keep the checked files in head order.
    ///
    /// # Errors
    ///
    /// Returns an error when `files` is empty or names a kind twice.
    pub fn new(mut files: Vec<Favicon>) -> Result<Self, FaviconError> {
        if files.is_empty() {
            return Err(FaviconError {
                problem: format!(
                    "needs at least one of {}",
                    Kind::ALL.map(Kind::key).join(", ")
                ),
            });
        }
        files.sort_by_key(Favicon::kind);
        if let Some(pair) = files.windows(2).find(|pair| pair[0].kind == pair[1].kind) {
            return Err(FaviconError {
                problem: format!("{} appears twice", pair[0].kind.key()),
            });
        }
        Ok(Self(files))
    }

    /// The checked files, in head order.
    #[must_use]
    pub fn files(&self) -> &[Favicon] {
        &self.0
    }

    /// Whether the key names a touch icon, which replaces the installation's touch icon link.
    #[must_use]
    pub fn has_touch_icon(&self) -> bool {
        self.0.iter().any(|file| file.kind == Kind::Touch)
    }

    /// The link elements every full page carries, in the order ICO, PNG, SVG, touch icon.
    #[must_use]
    pub fn head(&self) -> String {
        self.0.iter().map(Favicon::link).collect()
    }
}

/// Whether `bytes` start with an ICO header: reserved 0, type 1, and at least one image.
fn is_ico(bytes: &[u8]) -> bool {
    matches!(bytes, [0, 0, 1, 0, low, high, ..] if u16::from_le_bytes([*low, *high]) > 0)
}

/// Whether `bytes` are UTF-8 text whose first element is `<svg`, after an optional byte order
/// mark, XML declaration, comments, processing instructions and doctype.
fn is_svg(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    loop {
        rest = rest.trim_start();
        let close = if rest.starts_with("<?") {
            "?>"
        } else if rest.starts_with("<!--") {
            "-->"
        } else if rest.starts_with("<!") {
            ">"
        } else {
            break;
        };
        match rest.find(close) {
            Some(end) => rest = &rest[end + close.len()..],
            None => return false,
        }
    }
    rest.strip_prefix("<svg")
        .and_then(|after| after.chars().next())
        .is_some_and(|next| next.is_whitespace() || next == '>' || next == '/')
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
        bytes.extend(b"IHDR");
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.resize(200, 0);
        bytes
    }

    fn ico() -> Vec<u8> {
        let mut bytes = vec![0, 0, 1, 0, 3, 0];
        bytes.resize(200, 0);
        bytes
    }

    const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\"/>";

    fn garden(files: &[(&str, Vec<u8>)]) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "lsg-favicon-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        for (name, bytes) in files {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        root
    }

    #[test]
    fn valid_files_keep_their_bytes_and_link_in_head_order() {
        let root = garden(&[
            ("a/f.ico", ico()),
            ("a/f.png", png(32, 32)),
            ("a/f.svg", SVG.as_bytes().to_vec()),
            ("a/touch.png", png(180, 180)),
        ]);
        let files = vec![
            Favicon::read(&root, Kind::Touch, "a/touch.png").unwrap(),
            Favicon::read(&root, Kind::Svg, "a/f.svg").unwrap(),
            Favicon::read(&root, Kind::Ico, "a/f.ico").unwrap(),
            Favicon::read(&root, Kind::Png, "a/f.png").unwrap(),
        ];
        assert_eq!(files[1].bytes(), SVG.as_bytes());
        let favicons = Favicons::new(files).unwrap();
        assert!(favicons.has_touch_icon());
        assert_eq!(
            favicons.head(),
            "<link rel=\"icon\" href=\"favicon.ico\"><link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"lsg-favicon.png\"><link rel=\"icon\" type=\"image/svg+xml\" href=\"lsg-favicon.svg\"><link rel=\"apple-touch-icon\" href=\"lsg-apple-touch-icon.png\">"
        );
    }

    #[test]
    fn an_svg_may_start_with_a_declaration_comments_and_a_doctype() {
        for text in [
            SVG.to_owned(),
            format!("\u{feff}<?xml version=\"1.0\"?>\n<!-- logo -->\n<!DOCTYPE svg>\n{SVG}"),
            "<svg>".to_owned(),
        ] {
            assert!(is_svg(text.as_bytes()), "{text}");
        }
        for text in ["<svgx>", "<html><svg/>", "<!-- open", "plain text", ""] {
            assert!(!is_svg(text.as_bytes()), "{text}");
        }
        assert!(!is_svg(&png(32, 32)));
    }

    #[test]
    fn a_bad_file_names_the_entry_the_path_and_the_check() {
        let root = garden(&[
            ("png.png", png(32, 32)),
            ("wide.png", png(32, 16)),
            ("small.png", png(57, 57)),
            ("big.svg", vec![b' '; 100_001]),
            ("empty.ico", vec![0, 0, 1, 0, 0, 0]),
            ("dir/x", vec![]),
        ]);
        let cases = [
            (Kind::Svg, "png.png", "not an SVG image"),
            (Kind::Ico, "png.png", "not an ICO image"),
            (Kind::Ico, "empty.ico", "not an ICO image"),
            (Kind::Png, "wide.png", "must be square"),
            (Kind::Png, "big.svg", "the limit is 100 KB"),
            (Kind::Touch, "small.png", "each side must be 120 to 1024"),
            (Kind::Png, "missing.png", "does not exist"),
            (Kind::Png, "../png.png", "inside the garden folder"),
            (Kind::Png, "/png.png", "inside the garden folder"),
            (Kind::Png, "dir", "not a file"),
        ];
        for (kind, path, check) in cases {
            let error = Favicon::read(&root, kind, path).unwrap_err().to_string();
            assert!(
                error.starts_with(&format!("logseq/config.edn: :lsg/favicon {}", kind.key())),
                "{error}"
            );
            assert!(error.contains(path), "{error}");
            assert!(error.contains(check), "{path}: {error}");
        }
    }

    #[test]
    fn the_set_needs_one_file_and_each_kind_once() {
        let root = garden(&[("f.svg", SVG.as_bytes().to_vec())]);
        let svg = || Favicon::read(&root, Kind::Svg, "f.svg").unwrap();
        assert!(
            Favicons::new(vec![])
                .unwrap_err()
                .to_string()
                .contains("needs at least one of :ico, :png, :svg, :apple-touch-icon")
        );
        assert!(
            Favicons::new(vec![svg(), svg()])
                .unwrap_err()
                .to_string()
                .contains(":svg appears twice")
        );
        let one = Favicons::new(vec![svg()]).unwrap();
        assert!(!one.has_touch_icon());
        assert_eq!(
            one.head(),
            "<link rel=\"icon\" type=\"image/svg+xml\" href=\"lsg-favicon.svg\">"
        );
    }
}
