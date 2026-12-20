//! The file name and link Logseq 0.10.15 writes for a file pasted into a page.
//!
//! Logseq's `save-assets!` names the file in `assets/` from the pasted file's stem, the time
//! and the file's place in the paste, and `upload-asset` links it from the page being edited
//! ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1559),
//! [assets.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/assets.cljs#L117-L127)).
//!
//! ```
//! use std::path::Path;
//! use logseq_gardener_sdk::pasted_assets::{pasted_file_name, pasted_link};
//!
//! let name = pasted_file_name("image.png", 1_766_246_400_000, 0);
//! assert_eq!(name, "image_1766246400000_0.png");
//! let link = pasted_link("image.png", Path::new("journals/2026_12_20.md"), &Path::new("assets").join(&name));
//! assert_eq!(link, "![image.png](../assets/image_1766246400000_0.png)");
//! ```

use std::path::{Component, Path};

/// The extensions Logseq 0.10.15's `extname-of-supported?` knows: its image, document,
/// audio, video, markup and text formats
/// ([config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L112-L147),
/// [graph_parser/config.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/config.cljs#L61-L64)).
const SUPPORTED: &[&str] = &[
    // Images.
    "png",
    "jpg",
    "jpeg",
    "bmp",
    "gif",
    "webp",
    "svg",
    "heic",
    // Documents.
    "doc",
    "docx",
    "xls",
    "xlsx",
    "ppt",
    "pptx",
    "one",
    "pdf",
    "epub",
    // Audio.
    "mp3",
    "ogg",
    "mpeg",
    "wav",
    "m4a",
    "flac",
    "wma",
    "aac",
    // Video.
    "mp4",
    "webm",
    "mov",
    "flv",
    "avi",
    "mkv",
    // Markup.
    "org",
    "md",
    "markdown",
    "asciidoc",
    "adoc",
    "rst",
    // Text.
    "json",
    "yml",
    "dat",
    "txt",
    "html",
    "js",
    "ts",
    "edn",
    "clj",
    "ml",
    "rb",
    "ex",
    "erl",
    "java",
    "php",
    "c",
    "css",
    "excalidraw",
    "tldr",
    "sh",
];

/// The extensions whose link Logseq writes as an embed, with `!`: its images, the audio and
/// video an HTML5 player plays, and PDF.
const EMBEDDED: &[&str] = &[
    "png", "jpg", "jpeg", "bmp", "gif", "webp", "svg", "heic", "mp3", "mpeg", "wav", "m4a", "flac",
    "aac", "mp4", "webm", "mov", "flv", "avi", "pdf",
];

/// The name Logseq gives the file at `index` of a paste, counting from 0, at `millis`
/// milliseconds since the Unix epoch. Each space, `%` and `/` in the stem becomes `_`, the
/// time and index follow, runs of `_` collapse into one, and the extension ends the name.
pub fn pasted_file_name(file_name: &str, millis: u128, index: usize) -> String {
    let base = file_name.rsplit(['/', '\\']).next().unwrap_or(file_name);
    let extension = extension(base);
    let stem = &base[..base.len() - extension.len()];
    let stem: String = stem
        .chars()
        .map(|c| if matches!(c, ' ' | '%' | '/') { '_' } else { c })
        .collect();
    let name = format!("{stem}_{millis}_{index}");
    let mut collapsed = String::with_capacity(name.len());
    for c in name.chars() {
        if !(c == '_' && collapsed.ends_with('_')) {
            collapsed.push(c);
        }
    }
    collapsed + extension
}

/// The link Logseq inserts for a pasted file: `[file_name](path)`, where `path` runs from the
/// folder of `document` to `asset`, both relative to the garden root, and is not
/// percent-encoded. The link starts with `!` for an image, audio, video or PDF file.
pub fn pasted_link(file_name: &str, document: &Path, asset: &Path) -> String {
    let embed = last_extension(file_name)
        .is_some_and(|extension| EMBEDDED.contains(&extension.to_lowercase().as_str()));
    let path = relative_path(document.parent().unwrap_or(Path::new("")), asset);
    format!("{}[{file_name}]({path})", if embed { "!" } else { "" })
}

/// The extension with its dot: the last one when Logseq supports it, and otherwise the
/// complete extension, from the first `.` after the name's first character, as the
/// `path-complete-extname` package gives it. A name with no extension gives "".
fn extension(name: &str) -> &str {
    let Some(last) = last_extension(name) else {
        return "";
    };
    if SUPPORTED.contains(&last.to_lowercase().as_str()) {
        return &name[name.len() - last.len() - 1..];
    }
    name.char_indices()
        .skip(1)
        .find(|&(_, c)| c == '.')
        .map_or("", |(at, _)| &name[at..])
}

/// The text after the last `.` of a name, unless the name starts with its only `.`.
fn last_extension(name: &str) -> Option<&str> {
    let dot = name.rfind('.')?;
    (dot > 0 && dot + 1 < name.len()).then(|| &name[dot + 1..])
}

/// The path from folder `from` to `to`, both relative to the same root, with `/` between
/// names.
fn relative_path(from: &Path, to: &Path) -> String {
    let names = |path: &Path| -> Vec<String> {
        path.components()
            .filter_map(|part| match part {
                Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect()
    };
    let from = names(from);
    let to = names(to);
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".to_owned(); from.len() - shared];
    parts.extend(to[shared..].iter().cloned());
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screenshot_gets_the_name_and_link_logseq_writes() {
        let name = pasted_file_name("image.png", 1_766_246_400_000, 0);
        assert_eq!(name, "image_1766246400000_0.png");
        let asset = Path::new("assets").join(&name);
        assert_eq!(
            pasted_link("image.png", Path::new("journals/2026_12_20.md"), &asset),
            "![image.png](../assets/image_1766246400000_0.png)"
        );
    }

    #[test]
    fn spaces_and_percent_signs_become_one_underscore() {
        assert_eq!(
            pasted_file_name("My  notes%2.txt", 7, 0),
            "My_notes_2_7_0.txt"
        );
        assert_eq!(pasted_file_name("trailing_ .png", 7, 1), "trailing_7_1.png");
    }

    #[test]
    fn an_unsupported_extension_keeps_every_part() {
        assert_eq!(pasted_file_name("backup.tar.gz", 7, 0), "backup_7_0.tar.gz");
        assert_eq!(pasted_file_name("photo.v2.PNG", 7, 0), "photo.v2_7_0.PNG");
        assert_eq!(pasted_file_name("README", 7, 0), "README_7_0");
        assert_eq!(pasted_file_name(".hidden", 7, 0), ".hidden_7_0");
    }

    #[test]
    fn only_images_audio_video_and_pdf_are_embedded() {
        let page = Path::new("pages/Recipes.md");
        assert_eq!(
            pasted_link("a.PDF", page, Path::new("assets/a_7_0.PDF")),
            "![a.PDF](../assets/a_7_0.PDF)"
        );
        assert_eq!(
            pasted_link("a.txt", page, Path::new("assets/a_7_0.txt")),
            "[a.txt](../assets/a_7_0.txt)"
        );
        assert_eq!(
            pasted_link("a.mkv", page, Path::new("assets/a_7_0.mkv")),
            "[a.mkv](../assets/a_7_0.mkv)"
        );
    }

    #[test]
    fn the_path_climbs_from_the_document_folder() {
        let asset = Path::new("assets/a_7_0.png");
        assert_eq!(
            pasted_link("a.png", Path::new("pages/sub/Note.md"), asset),
            "![a.png](../../assets/a_7_0.png)"
        );
        assert_eq!(
            pasted_link("a.png", Path::new("Top.md"), asset),
            "![a.png](assets/a_7_0.png)"
        );
    }
}
