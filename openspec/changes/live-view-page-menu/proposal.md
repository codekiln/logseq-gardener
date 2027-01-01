## Why

A person who moves from Logseq to the live view looks in More for what they do to a page: favorite it, make it public, copy its link, open its file. Today the view's More has only the site's items, so they return to Neovim for each one ([Issue #2445 · Add Logseq's page menu items to More in the live view](https://github.com/codekiln/logseq-gardener/issues/2445)). A browser page can't write a file or open an app, so each item has to go through `lsg lsp` and the editor that holds the page, the way the block menu's edits already do. The design's Context lists which of Logseq 0.10.15's items the view takes and why the others wait.

## What Changes

- In the live view, More on a page shows Logseq's page items in Logseq's order: Add to favorites or Unfavorite, Copy page URL, Open in directory, Open with default app, and Make public or Make private. The site's items stay.
- Add to favorites asks Neovim to add the page to `:favorites` in `logseq/config.edn`, or take it out, and lsg's plugin saves the file, as `\F` does.
- Make public and Make private write `public:: true` or `public:: false` in the page's leading properties, through the Neovim buffer.
- Copy page URL copies Logseq's `logseq://graph/<graph>?page=<page>` address.
- Open in directory and Open with default app ask the editor to open the page's folder or file with the computer's default app, through the language server's `window/showDocument`.
- The page items are absent while the view is zoomed into a block, as Logseq shows no page menu on a block's page.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: More on a page adds Logseq's page items.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/page_menu.rs`, new: the page's menu state, the `public::` edit, and the favorite and file-opening requests.
- `crates/logseq-gardener-lsp/src/features/live/http.rs` and `mod.rs`: one route, `/_lsg/live/page-menu`, and a `public` edit action.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: a request that asks the editor to open a file with the computer's default app.
- `lua/lsg/server.lua`: the plugin answers `lsg/favorite` as `\F` does.
- `crates/logseq-gardener-lsp/src/features/live/live.js`: the items in More.
- The live view's How-To and the audit rows for favorites and page menus.
