## Why

On a long page, the live view shows the top of the page while the person writes further down in Neovim, so they scroll the browser by hand to see the block they are writing. Logseq 0.10.15 keeps the block being edited on screen and marks a block it scrolls to with `block-highlight` ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/ui.cljs#L94-L108)). [Issue #2166](https://github.com/codekiln/logseq-gardener/issues/2166) asks for the same in the live view, part of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- Neovim sends the new command `lsg.liveCursor` with the buffer's URI and the first line of the block under the cursor, each time the cursor moves to another block, through the same channel and the same checks as `lsg.liveFollow` from [PR #2170](https://github.com/codekiln/logseq-gardener/pull/2170).
- The view sends `{ "cursor": line }` to each browser on that page, and remembers the line, so a browser that opens the page later, such as one that just followed Neovim there, gets it too.
- The browser marks the block with Logseq's `block-highlight` class and scrolls it into view when it is off screen.
- The `live_follow` option and its `<leader>uV` switch turn cursor following off with page following, so the person learns one setting.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: adds a requirement that the live view keeps the block under Neovim's cursor in view and marks it.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`mod.rs`, `site.rs`, `live.js`, `live.css`) and `features/commands.rs`
- `lua/lsg/live.lua`, `lua/lsg/init.lua`
- Tests: `tests/lsp_live_view.rs`, `tests/live-view.test.cjs`, a Neovim test under `tests/nvim/`
- Docs: How To See a Page Live in a Browser, the audit row, the `<leader>uV` keymap page
