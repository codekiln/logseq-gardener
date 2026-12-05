## Why

In Logseq 0.10.15 a click on `{{youtube-timestamp N}}` seeks the last YouTube player drawn before it, and a player that an `{{embed [[…]]}}` or `{{embed ((…))}}` shows counts. A note that embeds the page holding a video and then lists timestamps under the embed works in Logseq, but in Neovim `gx` on those timestamps does nothing, because `lsg lsp` links a timestamp only to a video written in its own page. [Issue #906 — Link a YouTube timestamp to a video that an embed shows](https://github.com/codekiln/logseq-gardener/issues/906) scopes this change.

## What Changes

- When `lsg lsp` answers `textDocument/documentLink`, an embed of a page or of a block counts as the last YouTube video that the embed shows, including through the embeds inside it.
- A `{{youtube-timestamp …}}` after such an embed links to that video at its time, as one after a video in the page itself does.
- An embed that shows no YouTube video, names no page with a file, or names several, changes nothing.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention embeds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: document links from YouTube timestamps to a video that an embed shows.

## Impact

- `crates/logseq-gardener-sdk/src/media.rs`: `PageMedia::with_embeds` walks a page as `PageMedia::of` does and asks a function for the video each embed shows. The published site keeps calling `PageMedia::of`, so its pages do not change.
- `crates/logseq-gardener-sdk/src/index/video_links.rs`: `GardenIndex::timestamp_links` replaces `IndexedDocument::timestamp_links` and resolves each embed through the index.
- `crates/logseq-gardener-lsp/src/features/links.rs` calls the new method. No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`get-player` in Logseq 0.10.15's `youtube.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/video/youtube.cljs#L91-L101)
- [PR #891 — open a YouTube timestamp at its time with gx](https://github.com/codekiln/logseq-gardener/pull/891)
