## Why

The live view follows Neovim, but a link clicked in the browser only moves the browser: the page it reaches shows its file and can't be edited, and Neovim stays where it was. codekiln asks in [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306) to "use them side by side with them live sync'd", which needs both directions. [Issue #2188 · Open the page you click in the live view in Neovim, so you can edit it from either side](https://github.com/codekiln/logseq-gardener/issues/2188) asks for the direction from the browser to Neovim.

## What Changes

- A click on a link to another page of the live view opens that page in the Neovim the browser follows, the one that pressed `\V` last, as `gd` would open it. The browser still loads the page itself, so its Back button works.
- Neovim opens the page only while following is on. With `<leader>uV` off, the browser can be browsed on its own and Neovim stays where it is.
- A page without a file opens at the path Logseq would create, without writing it, as `gd` does.
- Once Neovim has the page open, the browser shows its buffer and the person can edit it from the browser.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: a new requirement, Open the clicked page in Neovim, and `lsg.liveView` takes whether following is on.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: a `POST /_lsg/live/visit` route, a request to the main loop, the leader's following state, and the browser script's click handler.
- `crates/logseq-gardener-sdk/src/site/mod.rs`: the preview site can tell the source file and title of a route.
- `lua/lsg/live.lua`: `:Lsg live` tells the server whether following is on.
- The user guide's live-view How To and the audit row for the live view.
