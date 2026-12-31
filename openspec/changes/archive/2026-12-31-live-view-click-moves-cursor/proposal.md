## Why

The live view marks and scrolls to the block under Neovim's cursor, but a click on a block in the browser leaves Neovim's cursor where it was. A person who finds a block by reading the rendered page then has to search for it again in Neovim before they can keep writing there. [Issue #2189 · Move Neovim's cursor to the block you click in the live view](https://github.com/codekiln/logseq-gardener/issues/2189) asks for that direction, as part of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306), which asks to use the two "side by side with them live sync'd".

## What Changes

- A click on a block's text in the live view moves the cursor of the Neovim the browser follows to the start of that block's text, and opens that block's editor in the browser as before.
- The click opens the page in Neovim first when Neovim shows another page.
- Neovim moves only while following is on, the same `<leader>uV` switch that makes the browser follow Neovim.
- The browser doesn't scroll again when Neovim reports the block it just asked for.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: a new requirement, Move Neovim's cursor to the clicked block.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: the visit a browser posts carries the block's line, and the main loop asks the leading Neovim to show the page with a selection at that line.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: `window/showDocument` can carry a selection.
- `live.js`: a click on a block's text posts its line.
- The user guide's live-view How To and the live view's row in the Logseq Desktop in Neovim audit.
