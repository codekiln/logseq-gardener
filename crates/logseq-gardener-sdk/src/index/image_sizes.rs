//! The size Logseq saves after an image link, `{:height 331, :width 397}`.
//!
//! In Logseq 0.10.15, a drag on an image's edge ends in
//! [`resize-image!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1836-L1844),
//! which merges the new `:width` and `:height` into the map after the link and writes the map
//! back as ClojureScript prints it. [`GardenIndex::resize_image`] plans the same edit, and
//! with no size takes the size away again.

use std::fmt;
use std::path::Path;

use super::{GardenIndex, ImageLink, Replacement, SourceRange};

/// An image's size in pixels, as Logseq saves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSize {
    pub width: u32,
    pub height: u32,
}

/// The edit that writes or takes away an image's size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageSizeEdit {
    /// The size the edit writes, or `None` when it takes the size away.
    pub size: Option<ImageSize>,
    /// The edit to the image link's map, or the empty range after the link for a new map.
    pub edit: Replacement,
}

impl ImageSizeEdit {
    /// What the edit does, as an editor names it.
    pub fn title(&self) -> String {
        match self.size {
            Some(size) => format!("Resize image to {} by {}", size.width, size.height),
            None => "Show image at its own size".to_owned(),
        }
    }
}

/// Why no edit was planned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSizeRefusal {
    NoDocument,
    NoImage,
    NoSize,
    UnreadableMap,
}

impl fmt::Display for ImageSizeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoDocument => "the document is not a page of the garden",
            Self::NoImage => "no image link, such as ![photo](../assets/photo.png), is there",
            Self::NoSize => "the image has no saved size",
            Self::UnreadableMap => {
                "the map after the image holds a value lsg can't read, such as another map"
            }
        })
    }
}

impl GardenIndex {
    /// The edit that writes `size` after the image link whose text, map included, holds
    /// `offset`, or that takes the size away when `size` is `None`.
    pub fn resize_image(
        &self,
        path: &Path,
        offset: usize,
        size: Option<ImageSize>,
    ) -> Result<ImageSizeEdit, ImageSizeRefusal> {
        let document = self
            .documents
            .get(path)
            .ok_or(ImageSizeRefusal::NoDocument)?;
        let link = image_at(&document.image_links, offset).ok_or(ImageSizeRefusal::NoImage)?;
        size_edit(document.source(), link, size)
    }
}

/// The image link whose text holds `offset`, its last character included.
fn image_at(links: &[ImageLink], offset: usize) -> Option<&ImageLink> {
    links
        .iter()
        .find(|link| link.range.start <= offset && offset < link.range.end)
}

/// The edit that sets or takes away the size in `link`'s map.
fn size_edit(
    source: &str,
    link: &ImageLink,
    size: Option<ImageSize>,
) -> Result<ImageSizeEdit, ImageSizeRefusal> {
    let range = link
        .map
        .unwrap_or(SourceRange::new(link.range.end, link.range.end));
    // The parser ends a map at its first `}`, as Logseq's does, so a map that holds another
    // map is cut short. Writing over the part read would leave the rest after the new map.
    let mut pairs = match link.map {
        Some(map) => map_pairs(map.text(source)).ok_or(ImageSizeRefusal::UnreadableMap)?,
        None => Vec::new(),
    };
    match size {
        Some(size) => {
            set(&mut pairs, ":height", size.height.to_string());
            set(&mut pairs, ":width", size.width.to_string());
        }
        None => {
            let before = pairs.len();
            pairs.retain(|(key, _)| key != ":height" && key != ":width");
            if pairs.len() == before {
                return Err(ImageSizeRefusal::NoSize);
            }
        }
    }
    let text = if pairs.is_empty() {
        String::new()
    } else {
        let written: Vec<String> = pairs
            .iter()
            .map(|(key, value)| format!("{key} {value}"))
            .collect();
        format!("{{{}}}", written.join(", "))
    };
    Ok(ImageSizeEdit {
        size,
        edit: Replacement { range, text },
    })
}

/// Give `key` the value `value`, in its place when the map has it, else at the end, as
/// ClojureScript's `merge` orders a small map's keys.
fn set(pairs: &mut Vec<(String, String)>, key: &str, value: String) {
    match pairs.iter_mut().find(|(written, _)| written == key) {
        Some(pair) => pair.1 = value,
        None => pairs.push((key.to_owned(), value)),
    }
}

/// The keys and values of an EDN map with keyword keys, as written, such as
/// `{:height 331, :width 397}`. `None` when the text is not such a map.
fn map_pairs(text: &str) -> Option<Vec<(String, String)>> {
    let inner = text.strip_prefix('{')?.strip_suffix('}')?;
    let mut rest = inner;
    let mut pairs = Vec::new();
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        if rest.is_empty() {
            return Some(pairs);
        }
        let (key, after) = form(rest)?;
        if !key.starts_with(':') {
            return None;
        }
        let after = after.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        let (value, after) = form(after)?;
        pairs.push((key.to_owned(), value.to_owned()));
        rest = after;
    }
}

/// The first EDN form of `text` and the text after it: a string, a collection, or a token.
fn form(text: &str) -> Option<(&str, &str)> {
    let mut chars = text.char_indices();
    let (_, first) = chars.next()?;
    let end = match first {
        '"' => {
            let mut escaped = false;
            let mut close = None;
            for (index, c) in chars {
                match (escaped, c) {
                    (true, _) => escaped = false,
                    (false, '\\') => escaped = true,
                    (false, '"') => {
                        close = Some(index + 1);
                        break;
                    }
                    _ => {}
                }
            }
            close?
        }
        '{' | '[' | '(' => {
            let mut depth = 0usize;
            let mut in_string = false;
            let mut escaped = false;
            let mut close = None;
            for (index, c) in text.char_indices() {
                if in_string {
                    match (escaped, c) {
                        (true, _) => escaped = false,
                        (false, '\\') => escaped = true,
                        (false, '"') => in_string = false,
                        _ => {}
                    }
                    continue;
                }
                match c {
                    '"' => in_string = true,
                    '{' | '[' | '(' => depth += 1,
                    '}' | ']' | ')' => {
                        depth = depth.checked_sub(1)?;
                        if depth == 0 {
                            close = Some(index + 1);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            close?
        }
        '}' | ']' | ')' => return None,
        _ => text
            .find(|c: char| {
                c.is_whitespace() || matches!(c, ',' | '{' | '}' | '[' | ']' | '(' | ')' | '"')
            })
            .unwrap_or(text.len()),
    };
    Some((&text[..end], &text[end..]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::parse_document;
    use crate::index::occurrences::extract;

    /// The source after resizing the image at the first `^`, which the source then loses.
    fn resized(marked: &str, size: Option<(u32, u32)>) -> Result<String, ImageSizeRefusal> {
        let offset = marked.find('^').expect("a ^ marks the position");
        let source = marked.replacen('^', "", 1);
        let links = extract(&source, &parse_document(&source).blocks, &[]).image_links;
        let link = image_at(&links, offset).ok_or(ImageSizeRefusal::NoImage)?;
        let size = size.map(|(width, height)| ImageSize { width, height });
        let edit = size_edit(&source, link, size)?;
        let mut out = source.clone();
        out.replace_range(edit.edit.range.start..edit.edit.range.end, &edit.edit.text);
        Ok(out)
    }

    #[test]
    fn writes_height_then_width_after_a_link_with_no_map() {
        assert_eq!(
            resized("- ![ca^ke](../assets/cake.png) after\n", Some((400, 300))).unwrap(),
            "- ![cake](../assets/cake.png){:height 300, :width 400} after\n"
        );
    }

    #[test]
    fn replaces_the_saved_size_in_place() {
        assert_eq!(
            resized(
                "- ![cake](../assets/cake.png)^{:height 331, :width 397}\n",
                Some((500, 417))
            )
            .unwrap(),
            "- ![cake](../assets/cake.png){:height 417, :width 500}\n"
        );
        assert_eq!(
            resized(
                "- ![cake](../assets/cake.png){:height 331, :width 397^}\n",
                Some((500, 417))
            )
            .unwrap(),
            "- ![cake](../assets/cake.png){:height 417, :width 500}\n"
        );
    }

    #[test]
    fn keeps_other_keys_and_adds_missing_ones_at_the_end() {
        assert_eq!(
            resized(
                "- ^![cake](https://example.com/cake.png){:width 397, :title \"Cake, big\"}\n",
                Some((200, 150))
            )
            .unwrap(),
            "- ![cake](https://example.com/cake.png){:width 200, :title \"Cake, big\", :height 150}\n"
        );
    }

    #[test]
    fn takes_the_size_away() {
        assert_eq!(
            resized(
                "- ![cake](../assets/cake.png)^{:height 331, :width 397}\n",
                None
            )
            .unwrap(),
            "- ![cake](../assets/cake.png)\n"
        );
        assert_eq!(
            resized("- ![cake](a.png){:width 3, :title \"C\"}^\n", None).unwrap_err(),
            ImageSizeRefusal::NoImage
        );
        assert_eq!(
            resized("- ^![cake](a.png){:width 3, :title \"C\"}\n", None).unwrap(),
            "- ![cake](a.png){:title \"C\"}\n"
        );
        assert_eq!(
            resized("- ^![cake](a.png)\n", None).unwrap_err(),
            ImageSizeRefusal::NoSize
        );
    }

    #[test]
    fn picks_the_image_that_holds_the_position() {
        assert_eq!(
            resized("- ![a](a.png) and ^![b](b.png){:width 9}\n", Some((20, 10))).unwrap(),
            "- ![a](a.png) and ![b](b.png){:width 20, :height 10}\n"
        );
    }

    #[test]
    fn refuses_what_is_not_an_image() {
        for marked in [
            "- [[Ca^ke]]\n",
            "- [pa^per](../assets/paper.pdf)\n",
            "- `![co^de](../assets/code.png)`\n",
            "- ![cake](a.png) ^text\n",
        ] {
            assert_eq!(
                resized(marked, Some((1, 1))).unwrap_err(),
                ImageSizeRefusal::NoImage,
                "{marked}"
            );
        }
    }

    #[test]
    fn refuses_a_map_it_cannot_read() {
        for marked in [
            "- ^![cake](a.png){:width}\n",
            "- ^![cake](a.png){:a {:b 1}, :width 3}\n",
        ] {
            assert_eq!(
                resized(marked, Some((20, 10))).unwrap_err(),
                ImageSizeRefusal::UnreadableMap,
                "{marked}"
            );
        }
    }
}
