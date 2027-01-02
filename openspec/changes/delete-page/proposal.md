## Why

codekiln wanted to delete a page that a journal links to, and `lsg` had no way to do it ([Issue #2497 · Delete a page from Neovim, as Logseq's Delete page does](https://github.com/codekiln/logseq-gardener/issues/2497)). Logseq 0.10.15's page menu has Delete page: it asks to confirm, moves the page's file to `logseq/.recycle/`, and takes the page out of `:favorites`. Links to the page stay, so the page lives on as a page with no file ([`page_menu.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L22-L53), [`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L179-L385)). The live view's More left the item out until a decision about a file that a Neovim buffer holds ([PR #2458 design](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2027-01-01-live-view-page-menu/design.md)); this change makes that decision.

## What Changes

- `lsg lsp` gets `lsg.deletePage`: it moves the page's file to `logseq/.recycle/`, as Logseq does, and takes the page out of `:favorites`.
- Neovim gets `:Lsg delete` and `\D`, which ask Logseq's question, then delete the page and close its buffer. A buffer with unsaved changes is refused, as Vim's `:bdelete` refuses one.
- The live view's More, and the title's right-click menu, get Delete page after Copy page URL, in Logseq's order. It asks in the browser, then asks Neovim to delete the page.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: the `lsg.deletePage` command.
- `neovim-plugin`: `:Lsg delete` and `\D`.
- `live-web-view`: Delete page in More and in the title's menu.

## Impact

- `crates/logseq-gardener-lsp/src/features/commands.rs`, `live/page_menu.rs`, `live/live.js` and `live/live.css`.
- `lua/lsg/commands.lua`, `keys.lua`, `init.lua`, `server.lua`, `doc/lsg.txt`.
- Tests: `tests/lsp_delete_page.rs`, `tests/lsp_live_view.rs`, `tests/nvim/delete_page.lua`, `.mise/tasks/live/page-menu-browser-test.py`.
- Docs: the Links and Pages audit page, a keymap page for `\D`, the Neovim Cheat Sheet and a journal entry.
