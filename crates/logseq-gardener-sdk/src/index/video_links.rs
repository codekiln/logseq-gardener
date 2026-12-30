//! Links from each `{{youtube-timestamp …}}` to the YouTube video it plays, for an editor
//! to open.
//!
//! In Logseq 0.10.15 a click on a timestamp seeks the last YouTube player drawn before it
//! ([`get-player` in `youtube.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/video/youtube.cljs#L91-L101)),
//! including a player that an `{{embed …}}` shows. [`GardenIndex::timestamp_links`] gives
//! each such timestamp the video's watch URL at that time, which a browser opens at the
//! same point.

use std::ops::Range;
use std::path::PathBuf;

use super::{GardenIndex, IndexedDocument, SourceRange};
use crate::media::{PageMedia, VideoEmbed, watch_at};

/// A `{{youtube-timestamp …}}` macro and the video it plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimestampLink {
    /// The whole macro, from `{{` through `}}`.
    pub range: SourceRange,
    /// The video's watch URL at the timestamp, such as
    /// `https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s`.
    pub target: String,
    /// The time as Logseq shows it, such as `01:39`.
    pub time: String,
}

/// A page, or a block by where it starts, that an embed walk is inside.
type Shown = (PathBuf, Option<usize>);

impl GardenIndex {
    /// Every `{{youtube-timestamp …}}` in `document` that follows a YouTube `{{video …}}`
    /// or `{{youtube …}}` macro, or an embed of a page or block that shows one, in source
    /// order. A timestamp with no YouTube video before it, or whose argument Logseq does
    /// not read as a time, has no link.
    pub fn timestamp_links(&self, document: &IndexedDocument) -> Vec<TimestampLink> {
        // Finding the videos parses the page again, which a page with no timestamp skips.
        let name = b"youtube-timestamp";
        let windows = document.source().as_bytes().windows(name.len());
        if !windows
            .into_iter()
            .any(|window| window.eq_ignore_ascii_case(name))
        {
            return Vec::new();
        }
        let mut shown = vec![(document.path().to_owned(), None)];
        let media = self.media(document, &mut shown);
        media
            .timestamps_by_offset()
            .filter_map(|(start, time, video)| {
                Some(TimestampLink {
                    range: SourceRange::new(start, document.macro_end(start)?),
                    target: watch_at(video?, time.seconds),
                    time: time.display(),
                })
            })
            .collect()
    }

    fn media(&self, document: &IndexedDocument, shown: &mut Vec<Shown>) -> PageMedia {
        PageMedia::with_embeds(&document.parse().blocks, &mut |argument| {
            self.embedded_video(argument, shown)
        })
    }

    /// The last YouTube video that an embed of `argument`, such as `[[Talk]]` or
    /// `((6a0f…))`, shows. An embed of a page or block the walk is already inside shows
    /// nothing, as Logseq draws no embed of itself.
    fn embedded_video(&self, argument: &str, shown: &mut Vec<Shown>) -> Option<VideoEmbed> {
        let inner = |open: &str, close: &str| {
            argument
                .strip_prefix(open)
                .and_then(|rest| rest.strip_suffix(close))
        };
        let (document, block, range) = if let Some(name) = inner("[[", "]]") {
            let [document] = self.page_documents(name)[..] else {
                return None;
            };
            (document, None, 0..document.source().len())
        } else {
            let found = self.block(inner("((", "))")?)?;
            let start = found.site.block_start;
            (
                found.document,
                Some(start),
                found.document.block_span(start),
            )
        };
        let key = (document.path().to_owned(), block);
        if shown
            .iter()
            .any(|(path, _)| path == document.path() && block.is_none())
            || shown.contains(&key)
        {
            return None;
        }
        shown.push(key);
        let media = self.media(document, shown);
        shown.pop();
        media.last_seekable_in(range).cloned()
    }
}

impl IndexedDocument {
    /// The end of the closing braces of the macro whose opening braces start at `start`.
    fn macro_end(&self, start: usize) -> Option<usize> {
        let open = self
            .macros
            .binary_search_by_key(&start, |range| range.start)
            .ok()?;
        self.macros.get(open + 1).map(|close| close.end)
    }

    /// The source of the block whose bullet line starts at `start`, with its nested
    /// blocks: up to the next bullet indented no deeper, or the end of the page.
    fn block_span(&self, start: usize) -> Range<usize> {
        let source = self.source();
        let indent = |at: usize| {
            source[at..]
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .count()
        };
        let own = indent(start);
        let end = self
            .bullets
            .iter()
            .map(|bullet| bullet.start)
            .filter(|&next| next > start)
            .find(|&next| indent(next) <= own)
            .unwrap_or(source.len());
        start..end
    }
}
