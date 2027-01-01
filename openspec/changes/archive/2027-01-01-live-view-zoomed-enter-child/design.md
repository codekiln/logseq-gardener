## Decision

Enter on the zoomed block sends its split with a `child: true` flag, and `lsg lsp`'s split then puts the new block first among the block's children, whatever the block holds. The browser knows the zoom and the server knows the text, so each side does the part it can see. This follows Logseq 0.10.15, where `block-self-alone-when-insert?` makes `insert-new-block!` skip both the empty-block-above case and the sibling case ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L457-L462)).

## Context

[PR #2398 · zoom into a block and out again with Logseq's keys](https://github.com/codekiln/logseq-gardener/pull/2398) added zooming to the live view. Enter on the zoomed block today splits it as on any block: with no children the new block follows the zoomed block, outside the zoom, and the editor's `edit` zooms out to the nearest block that holds the new one. [PR #2415 · keep the live view and Neovim zoomed into the same block](https://github.com/codekiln/logseq-gardener/pull/2415) then tells Neovim about that zoom out, so Neovim's window zooms out too.

`lsg lsp` plans every outline edit in `blocks::plan`, from the page text and the edited block's line. The split there already has a first-child branch, for a block with children that isn't collapsed.

## Goals / Non-Goals

**Goals:**

- Enter on the zoomed block keeps the person inside the zoom, as in Logseq.
- The change stays small and apart from the plugin host and PNG export work going on in the same files.

**Non-Goals:**

- Neovim's own zoom. In Neovim, `o` and Enter in a zoomed window are Vim's keys and already add lines where the cursor is.
- Other Logseq callers of `block-self-alone-when-insert?`, such as a page's own block in the sidebar, which the live view doesn't show.

## Decisions

- **A flag on the split, not a new action.** `child` changes only where the new block goes, so the split keeps its code for the text, the hidden `id::` and `collapsed::` lines and the blank lines after the block. A new `split-child` action would repeat that. The flag is named for what the server does, not for the zoom, because the server doesn't know about zooms.
- **The browser decides, not the server.** The server could be told the zoomed block's line on each zoom, but the zoom lives in the browser and can change between requests; sending it with the edit that needs it can't go stale.
- **A new first child with no siblings takes the block's indentation plus a tab.** Logseq writes tabs, as `indent_outdent` already does for Tab. When the block has children, the new block takes the first child's indentation, so a page indented with spaces stays consistent.
- **A collapsed zoomed block stays collapsed.** Logseq's insert doesn't change `collapsed::`, and the zoom shows the children of a collapsed block anyway. The new block shows once the person zooms out and opens the block.
- **The cursor at the start adds no empty block above.** Logseq skips `insert-new-block-before-block-aux!` for the zoomed block, because a block above would sit outside the zoom. The zoomed block keeps the empty text before the cursor and its properties, and its first child takes the text.

## Risks / Trade-offs

- [An older browser page sends no flag] → It gets today's behavior, a sibling and a zoom out, which is what it showed before.
- [A redraw between the key and the answer replaces the zoomed element] → The zoom already follows its block through redraws, and the split names the block by line and page version, so a stale page version is refused as `stale` like any edit.
