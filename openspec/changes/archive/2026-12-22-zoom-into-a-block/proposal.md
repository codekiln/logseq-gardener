## Why

Logseq lets a person look at one block on its own: a click on the block's bullet, or `alt+right`, shows only that block and its children, and `alt+left` steps back out. In Neovim with `lsg`, a long page has no such view, so a person working on one part of an outline keeps scrolling past the rest. codekiln relies on hiding what they don't need right now, and the fold keys already do part of that. [Issue #1326 · Zoom into a block and out again, as Logseq's bullet click and alt+right do](https://github.com/codekiln/logseq-gardener/issues/1326) asks for the rest.

## What Changes

- `\z` and `:Lsg zoom` show only the block under the cursor and its children in the current window. The lines above and below the block fold away, and the fold above shows the page's title and the block's parents, as Logseq's breadcrumb does.
- `\Z` and `:Lsg zoom out` zoom out to the parent block, and from a top-level block to the whole page, as Logseq's `alt+left` does.
- Inside a zoom, every edit goes straight to the page, and the fold keys fold the zoomed block's children and write `collapsed::` as they do on the whole page. They leave the lines outside the zoom hidden and write nothing for them.
- `:Lsg <Tab>` lists `zoom`, and `:Lsg zoom <Tab>` lists `in` and `out`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the zoom requirement, the `zoom` subcommand of `:Lsg`, and the `\z` and `\Z` default keys.

## Impact

- `lua/lsg/zoom.lua` is new. `lua/lsg/fold.lua`, `lua/lsg/display.lua`, `lua/lsg/keys.lua`, `lua/lsg/commands.lua` and `lua/lsg/init.lua` learn about the zoom.
- `tests/nvim/zoom.lua` runs in `mise run lsp:nvim-check`.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing` marks zoom Works, and `lsg/Ref/Neovim-Cheat-Sheet` lists the keys.
- `lsg lsp` does not change.
