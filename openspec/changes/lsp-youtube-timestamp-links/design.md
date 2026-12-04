## Context

The encode garden keeps notes on a YouTube video as a `{{video https://www.youtube.com/watch?v=…}}` block whose nested blocks start with `{{youtube-timestamp N}}`. Logseq 0.10.15 draws each timestamp as a clock and a time such as `01:39`; a click [seeks the last YouTube player before the timestamp](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/video/youtube.cljs#L82-L111) to that second. The argument is whole seconds, `M:SS` or `H:MM:SS` ([`parse-timestamp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/video/youtube.cljs#L123-L138)).

`lsg publish` already binds each timestamp to its video for a published page: `PageMedia` in `crates/logseq-gardener-sdk/src/media.rs` walks a page's blocks in outline order, keeps the last seekable YouTube video, and parses each timestamp as Logseq does. `lsg lsp` answers no document links.

Neovim 0.12's `gx` asks every attached server that supports `textDocument/documentLink` for the page's links and opens each target whose range holds the cursor with `vim.ui.open`. When no link holds the cursor it falls back to the URL or file name under the cursor.

## Goals / Non-Goals

**Goals:**

- `gx` on a timestamp in Neovim opens its video in the browser at that time, with no change to codekiln's configuration.

**Non-Goals:**

- Playing the video inside Neovim, or seeking a player that is already open.
- Links for other macros, such as `{{video …}}` itself, whose URL `gx` already opens from the text under the cursor.
- Videos in a page that an `{{embed [[…]]}}` brings in. Logseq would find those players in the page as drawn; the server reads only the page's own text.

## Decisions

### Reuse `PageMedia`

`IndexedDocument::timestamp_links` builds `PageMedia` from the document's parse and maps each timestamp that has a video to a link. The published site and the editor then agree on which video a timestamp plays and on which arguments count as a time. A new `PageMedia::timestamps_by_offset` gives the offset where each macro starts, and the index's macro delimiters give where its closing braces end.

### Link to the watch URL with `t=<seconds>s`

YouTube's watch page starts playback at `t=<seconds>s`. The watch URL from `PageMedia` keeps a `{{youtube-nocookie …}}` video on `www.youtube.com`, which a browser opens in the same way.

### Compute the links on request

The index applies each `textDocument/didChange` before a later request, so the links follow unsaved edits. Building `PageMedia` walks the parse once.

### No resolve

The target is known when the link is made, so the server advertises `resolveProvider: false`.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on the encode garden's `Person/Kevin Leneway/YouTube/Build Cursor on Steroids in 20 Minutes with MCP`, with `vim.ui.open` replaced by a function that records its argument:

- The server attached with document link support.
- `gx` on `{{youtube-timestamp 99}}` opened `https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s`, and `gx` on `{{youtube-timestamp 283}}` opened the same video with `t=283s`.
- `gx` on the plain text after a timestamp opened the word under the cursor, as before.
- With the installed v0.0.83, the server advertised no document links, and `gx` on a timestamp opened the word `youtube-timestamp`.

The encode garden's largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton`, holds 846 timestamps under one video. 50 requests took 2.38 ms at the median and 4.40 ms at the 95th percentile, each answer holding 846 links.

## Risks / Trade-offs

- [`gx` on a timestamp opens a browser tab each time] → That is what `gx` does for any link, and it is the closest Neovim gets to Logseq's in-page player.

## Resolved Questions

### 1 - Should a timestamp before any YouTube video link to the first video after it?

No. Logseq seeks only a player before the timestamp, and does nothing for one with no player before it.

## Open Questions

None.
