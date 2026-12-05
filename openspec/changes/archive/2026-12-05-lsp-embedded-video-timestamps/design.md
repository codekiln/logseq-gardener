## Context

Since [PR #891](https://github.com/codekiln/logseq-gardener/pull/891), `lsg lsp` answers `textDocument/documentLink` with a link from each `{{youtube-timestamp N}}` to the last YouTube video before it. `PageMedia` in `crates/logseq-gardener-sdk/src/media.rs` finds that video by walking the page's own blocks in outline order, the walk the published site also uses.

Logseq 0.10.15 finds the player differently: [`get-player`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/video/youtube.cljs#L91-L101) takes the last YouTube iframe that comes before the clicked timestamp in the drawn page. An `{{embed [[Talk]]}}` draws the blocks of `Talk` in place, and an `{{embed ((id))}}` draws that block with its nested blocks, so the players they show count. A timestamp after such an embed plays the embedded video in Logseq and has no link in Neovim.

## Goals / Non-Goals

**Goals:**

- `gx` on a timestamp after an embed opens the video that Logseq would seek, with no change to codekiln's configuration.

**Non-Goals:**

- Links on the published site. `lsg publish` draws a timestamp as a button that seeks a player in the page, and keeps calling `PageMedia::of`, so its pages do not change.
- Leaving out a video inside a block that writes `collapsed:: true`, which Logseq does not draw until the block is opened. The links already ignore collapse within a page.

## Decisions

### Ask a function for the video an embed shows

`PageMedia::with_embeds` walks the blocks as `PageMedia::of` does. At an `{{embed …}}` macro it calls a function with the embed's argument, such as `[[Talk]]`, and counts the video the function answers as a YouTube video written at the embed. `PageMedia::of` passes a function that answers nothing. The media code keeps no knowledge of the garden, and the index decides what an embed leads to.

### Resolve embeds in `GardenIndex::timestamp_links`

`GardenIndex::timestamp_links` replaces `IndexedDocument::timestamp_links`, because an embed's page or block is in another document of the index. For `[[Name]]` it takes the one document that `GardenIndex::page_documents` gives, as definition does; a name with no file or several files shows no video. For `((id))` it takes the block that `GardenIndex::block` gives and that block's source up to the next bullet indented no deeper. In both cases the answer is the last YouTube video in that source, found by the same walk, so embeds inside the embedded page count.

### Stop at an embed of a page or block already being drawn

The walk keeps the pages and blocks it is inside. An embed of one of them shows nothing, so a page that embeds itself, or two pages that embed each other, cannot loop. An embed of a block in its own page still counts, as Logseq draws it.

### Compute the links on request

Each request walks the open page and every page its embeds lead to. The index applies unsaved edits first, so an edit to the embedded page changes the link at once. The walk reads parses the index already holds.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on the encode garden, with `vim.ui.open` replaced by a function that records its argument, in an unsaved page holding:

```markdown
- {{embed [[Person/Kevin Leneway/YouTube/Build Cursor on Steroids in 20 Minutes with MCP]]}}
	- {{youtube-timestamp 283}} the part about MCP
- {{embed [[Fruit]]}}
	- {{youtube-timestamp 5}}
```

- The server answered two links in 0.31 ms.
- `gx` on `{{youtube-timestamp 283}}` opened `https://www.youtube.com/watch?v=MAicJ6KKccU&t=283s`, the video the embedded page holds.
- `gx` on `{{youtube-timestamp 5}}` opened the same video at `t=5s`, because the embed of `Fruit` shows no video.

The encode garden's largest page of timestamps, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton`, holds 846 timestamps under one video and no embed. 50 requests took 2.10 ms at the median and 4.47 ms at the 95th percentile, against 2.38 ms and 4.40 ms when PR #891 was measured.

## Risks / Trade-offs

- [A page with many embeds of large pages walks each of them on every request] → Each walk reads a parse the index holds, and the guard stops each page from being walked twice on one path. The measured times stay far below the epic's 100 ms target.

## Resolved Questions

### 1 - Should an embed of a page that several files answer to show a video?

No. Definition and the other requests treat such a name as ambiguous and pick no file, and Logseq would show one page that the server cannot know.

## Open Questions

None.
