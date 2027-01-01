## Why

The live view and `:Lsg zoom` each zoom into a block, but on their own: a person who zooms in Neovim still sees the whole page in the browser, and a zoom in the browser leaves Neovim on the whole page. The epic, [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306), asks for LazyVim and the rendered view side by side and kept in step. [Issue #2391](https://github.com/codekiln/logseq-gardener/issues/2391) asks for that step for zoom, on top of the live view's zoom from [Issue #2387](https://github.com/codekiln/logseq-gardener/issues/2387).

## What Changes

- While following is on, Neovim tells the view which block the current window zooms into, or that it shows the whole page, through a new `lsg.liveZoom` command. The browser on that page zooms to match.
- A zoom the person makes in the browser, by key, bullet, breadcrumb or Back, goes to Neovim through the visit that moves Neovim's cursor, with a `zoom` flag. `lsg lsp` asks the leading Neovim to zoom with a new `lsg/zoom` request, and the plugin zooms the window that shows the page.
- The view follows the zoom of the window the cursor is in, so entering a window that isn't zoomed zooms the browser out.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: adds the requirement `Keep the live view and Neovim zoomed into the same block`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: the `lsg.liveZoom` command, the visit's `zoom` flag, the `lsg/zoom` request, the site thread's zoom per page, and `live.js`.
- `lua/lsg/live.lua`, `lua/lsg/zoom.lua`, `lua/lsg/server.lua` and `lua/lsg/init.lua`: send the window's zoom and answer `lsg/zoom`.
- Tests: a Neovim test and the live zoom browser test.
- The How-To for the live view and the Outline editing audit page.
