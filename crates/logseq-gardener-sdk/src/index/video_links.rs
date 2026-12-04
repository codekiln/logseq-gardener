//! Links from each `{{youtube-timestamp …}}` to the YouTube video it plays, for an editor
//! to open.
//!
//! In Logseq 0.10.15 a click on a timestamp seeks the last YouTube player before it on the
//! page ([`get-player` in `youtube.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/video/youtube.cljs#L82-L111)).
//! [`IndexedDocument::timestamp_links`] gives each such timestamp the video's watch URL at
//! that time, which a browser opens at the same point.

use super::{IndexedDocument, SourceRange};
use crate::media::{PageMedia, watch_at};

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

impl IndexedDocument {
    /// Every `{{youtube-timestamp …}}` that follows a YouTube `{{video …}}` or
    /// `{{youtube …}}` macro in the page, in source order. A timestamp with no YouTube video
    /// before it, or whose argument Logseq does not read as a time, has no link.
    pub fn timestamp_links(&self) -> Vec<TimestampLink> {
        let media = PageMedia::of(&self.document.parsed.blocks);
        media
            .timestamps_by_offset()
            .filter_map(|(start, time, video)| {
                Some(TimestampLink {
                    range: SourceRange::new(start, self.macro_end(start)?),
                    target: watch_at(video?, time.seconds),
                    time: time.display(),
                })
            })
            .collect()
    }

    /// The end of the closing braces of the macro whose opening braces start at `start`.
    fn macro_end(&self, start: usize) -> Option<usize> {
        let open = self
            .macros
            .binary_search_by_key(&start, |range| range.start)
            .ok()?;
        self.macros.get(open + 1).map(|close| close.end)
    }
}
