//! What the servers that show a garden on this computer share: `lsg preview` and the live web
//! view of `lsg lsp`. Both prepare the garden with the same options, so a page looks the same
//! in each, and both answer with the same content types.

use std::path::PathBuf;

use super::{PageUrls, SearchOptions, SiteOptions};

/// The options a local server prepares the garden with: journals, readable addresses, every
/// page whatever `public::` says, since only the person who runs the server sees it, and search
/// built the first time a page asks. The graph's layout is kept in [`layout_cache`].
pub fn local_options() -> SiteOptions {
    SiteOptions {
        journals: true,
        layout_cache: layout_cache(|name| std::env::var_os(name)),
        page_urls: PageUrls::Readable,
        every_page: true,
        search: Some(SearchOptions::default()),
        garden_stylesheet: true,
        ..SiteOptions::default()
    }
}

/// The folder that keeps the graph view's layout between preparations and runs:
/// `lsg/graph-layout` in `$XDG_CACHE_HOME`, `~/.cache` or, on Windows, `%LOCALAPPDATA%`.
/// `None` when none of them names an absolute folder, and the graph is laid out every time.
pub fn layout_cache(var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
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

/// The `Content-Type` of the file at a route.
pub fn content_type(route: &str) -> &'static str {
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
pub fn percent_decode(text: &str) -> String {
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
