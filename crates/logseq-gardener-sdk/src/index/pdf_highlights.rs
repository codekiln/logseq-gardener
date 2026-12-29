//! Links from each PDF highlight block, and from each reference to one, to its PDF at the
//! highlighted page, for an editor to open.
//!
//! Logseq 0.10.15 writes a highlight made in its PDF viewer as a block with `ls-type::
//! annotation` and `hl-page::` on a page named `hls__` and the PDF's name, whose
//! `file-path::` names the PDF ([`ensure-ref-block!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L181-L204)).
//! A click on the block, or on a reference to it, opens the PDF at that page; a page with no
//! `file-path::` names `../assets/<name>.pdf`
//! ([`open-block-ref!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L220-L237)).

use std::path::{Path, PathBuf};

use super::occurrences::percent_decode;
use super::{
    ASSETS_DIRECTORY, GardenIndex, IndexedDocument, OccurrenceKind, SourceRange, Target, asset_file,
};

/// Where a highlight's PDF is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PdfLocation {
    /// A file on disk, by its absolute path.
    File(PathBuf),
    /// An `http` or `https` URL.
    Url(String),
}

/// A highlight block, or a reference or embed of one, and the PDF page it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfHighlightLink {
    /// The text of the highlight block's bullet line, or the whole reference or embed.
    pub range: SourceRange,
    pub pdf: PdfLocation,
    /// The page number, counted from 1.
    pub page: u32,
}

impl PdfLocation {
    /// The file name, such as `paper.pdf`, for a tooltip.
    pub fn file_name(&self) -> String {
        match self {
            Self::File(path) => path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            Self::Url(url) => url
                .split(['?', '#'])
                .next()
                .and_then(|url| url.rsplit('/').next())
                .unwrap_or(url)
                .to_owned(),
        }
    }
}

impl GardenIndex {
    /// Every PDF highlight block in `document`, and every block reference or embed in it of a
    /// highlight block anywhere in the garden, in source order. A highlight whose PDF is a
    /// file that does not exist has no link.
    pub fn pdf_highlight_links(&self, document: &IndexedDocument) -> Vec<PdfHighlightLink> {
        let mut links: Vec<PdfHighlightLink> = document
            .bullets
            .iter()
            .filter_map(|bullet| {
                let (pdf, page) = self.highlight(document, bullet.start)?;
                Some(PdfHighlightLink {
                    range: bullet_text(document.source(), bullet.start)?,
                    pdf,
                    page,
                })
            })
            .collect();
        links.extend(document.occurrences.iter().filter_map(|occurrence| {
            if !matches!(
                occurrence.kind,
                OccurrenceKind::BlockReference | OccurrenceKind::BlockEmbed
            ) {
                return None;
            }
            let Target::Block(id) = &occurrence.target else {
                return None;
            };
            let found = self.block(id)?;
            let (pdf, page) = self.highlight(found.document, found.site.block_start)?;
            Some(PdfHighlightLink {
                range: occurrence.range,
                pdf,
                page,
            })
        }));
        links.sort_by_key(|link| link.range.start);
        links
    }

    /// The PDF and page of the block whose bullet line starts at `block_start`, when it is a
    /// highlight block whose PDF can be found.
    fn highlight(
        &self,
        document: &IndexedDocument,
        block_start: usize,
    ) -> Option<(PdfLocation, u32)> {
        let property = |key: &str| {
            document
                .properties
                .iter()
                .find(|line| line.block_start == block_start && line.key == key)
                .map(|line| line.value.as_str())
        };
        if !property("ls-type")?.eq_ignore_ascii_case("annotation") {
            return None;
        }
        let page = property("hl-page")?
            .parse::<u32>()
            .ok()
            .filter(|page| *page > 0)?;
        Some((self.highlight_pdf(document)?, page))
    }

    /// The PDF that a highlight page names: its `file-path::`, or `assets/<name>.pdf` for a
    /// page titled `hls__<name>` with none.
    fn highlight_pdf(&self, document: &IndexedDocument) -> Option<PdfLocation> {
        let file_path = crate::query::leading_properties(&document.document)
            .into_iter()
            .find(|(key, _)| key == "file-path")
            .map(|(_, value)| value);
        let pdf = match file_path {
            Some(value) => self.pdf_location(&value)?,
            None => {
                let title = document.title.as_deref()?;
                let name = title
                    .get(..5)
                    .filter(|start| start.eq_ignore_ascii_case("hls__"))
                    .map(|_| &title[5..])?;
                PdfLocation::File(
                    self.root()
                        .join(ASSETS_DIRECTORY)
                        .join(format!("{name}.pdf")),
                )
            }
        };
        match &pdf {
            PdfLocation::File(path) if !path.is_file() => None,
            _ => Some(pdf),
        }
    }

    fn pdf_location(&self, value: &str) -> Option<PdfLocation> {
        let lower = value.to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            return Some(PdfLocation::Url(value.to_owned()));
        }
        if let Some(relative) = asset_file(value) {
            return Some(PdfLocation::File(self.root().join(relative)));
        }
        // A PDF outside the graph: an absolute path, or a `file:` URI, either one with percent
        // escapes.
        let local = value
            .strip_prefix("file://localhost")
            .or_else(|| value.strip_prefix("file://"))
            .unwrap_or(value);
        let local = percent_decode(local).unwrap_or_else(|| local.to_owned());
        let path = Path::new(&local);
        path.is_absolute()
            .then(|| PdfLocation::File(path.to_owned()))
    }
}

/// The text of the bullet line that starts at `start`, after its indentation and `- `.
fn bullet_text(source: &str, start: usize) -> Option<SourceRange> {
    let line_end = source[start..]
        .find('\n')
        .map_or(source.len(), |at| start + at);
    let line = &source[start..line_end];
    let dash = line.find(|c: char| c != ' ' && c != '\t')?;
    let rest = line[dash..].strip_prefix(['-', '*', '+'])?;
    let text = rest.len() - rest.trim_start().len();
    let text_start = start + dash + 1 + text;
    let text_end = start + line.trim_end().len();
    (text_start < text_end).then(|| SourceRange::new(text_start, text_end))
}
