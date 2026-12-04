## Why

The encode garden keeps notes on YouTube videos as a `{{video https://www.youtube.com/…}}` block with a `{{youtube-timestamp N}}` before each passage. In Logseq 0.10.15 a click on a timestamp plays the video from that point. In Neovim the timestamp is plain text, so reaching the passage in the video means typing the time into the player by hand. [Issue #890 — Open a YouTube timestamp at its time with gx in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/890) scopes this change.

## What Changes

- `lsg lsp` advertises a document link provider and answers `textDocument/documentLink` with one link for each `{{youtube-timestamp …}}` that follows a YouTube `{{video …}}` or `{{youtube …}}` macro on the same page.
- A link covers the whole macro. Its target is the video's watch URL at the timestamp, such as `https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s`, and its tooltip gives the time as Logseq shows it, such as `Play the video from 01:39`.
- Neovim 0.12's `gx` opens a document link under the cursor, so `gx` on a timestamp opens the video at that time in the browser.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the links.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: document links from YouTube timestamps to their videos.

## Impact

- `crates/logseq-gardener-sdk/src/index/video_links.rs` adds `IndexedDocument::timestamp_links`, which reuses `PageMedia` from `media.rs`, the code that binds each timestamp to its video on a published site.
- `crates/logseq-gardener-lsp/src/features/links.rs` answers the request. No new dependencies. codekiln's Neovim needs no change: `gx` asks every attached server for document links.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`get-player` and `timestamp` in Logseq 0.10.15's `youtube.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/video/youtube.cljs#L82-L111)
- [`parse-timestamp` in Logseq 0.10.15's `youtube.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/video/youtube.cljs#L123-L138)
- [LSP 3.17 — Document Link Request](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_documentLink)
- [`get_lsp_urls` in Neovim 0.12's `runtime/lua/vim/ui.lua`](https://github.com/neovim/neovim/blob/v0.12.0/runtime/lua/vim/ui.lua)
