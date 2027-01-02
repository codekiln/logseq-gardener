## Why

A Logseq plugin that renames pages, such as one that moves pages into a namespace or fixes a naming style across the graph, calls `logseq.Editor.renamePage` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L751)). The live view can rename the page it shows from its title since [Issue #2522](https://github.com/codekiln/logseq-gardener/issues/2522), but a plugin can't rename any page. [Issue #2523](https://github.com/codekiln/logseq-gardener/issues/2523) asks for the call, a step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view's plugin host gains `host.renamePage(oldName, newName)`, which renames a page the way `<leader>cr` and the live view's title do: the file, its namespace children and every link, or a merge into a page that already has the new name, with no question, as Logseq's `renamePage` asks none.
- `POST /_lsg/live/rename` takes a `page` name, so it can rename any page, not only the one the view shows. The Neovim that holds the page's file applies the rename, or else the Neovim that opened the live view last.
- The browser goes to the new address of the page it shows only when the rename takes its address away, such as when a plugin renames that page or its namespace parent.
- An empty new name shows Logseq's error, and a rename `lsg lsp` refuses logs a warning under the plugin's id.
- Docs: `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement `Renaming a page from a plugin`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `host.mjs` (the call, added through `extend`), `http.rs` (the route's `page`), `mod.rs`, `rename.rs` (finding the page and the Neovim that applies the rename).
- Tests: `tests/lsp_live_view.rs`, `.mise/tasks/live/rename-browser-test.py`.
- Docs: `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
