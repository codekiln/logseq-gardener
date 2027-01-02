## Why

A live view plugin can add commands to menus and the palette, but it has no place of its own on the page for a button, such as one that opens today's review page or turns the plugin's view on and off. A Logseq plugin adds such a button with `logseq.App.registerUIItem` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L487-L490)) and answers its clicks with `logseq.provideModel` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L1003)). [Issue #2521](https://github.com/codekiln/logseq-gardener/issues/2521), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306), asks for the same calls in the live view.

## What Changes

- The live plugin host gains `host.registerUIItem(type, { key, template })`, which draws a plugin's HTML template in the header, before More, for `toolbar`, or beside the page title for `pagebar`, and returns a function that removes the item.
- The live plugin host gains `host.provideModel(model)`, which adds the functions that an element's `data-on-click="name"`, and Logseq's other `data-on-<event>` attributes, call with a description of the event.
- A later call with the same key from the same plugin replaces the item, and an empty template removes it, as in Logseq.
- The items stay when the page changes, hide beside the title while the view is zoomed into a block, and go when the reader leaves the page or the plugin's `setup` throws.
- A published site's host doesn't offer either call, and the host API stays at version `1`.
- `lsg/Ref/Plugin-Host-API`, the plugins row of the Logseq-Desktop-in-Neovim audit and the Changelog show the new calls.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for a plugin's buttons in the header and beside the page title.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `live.css`.
- The browser test of live plugins, `.mise/tasks/live/plugin-browser-test.py`.
- Docs: `lsg/Ref/Plugin-Host-API` and the Logseq-Desktop-in-Neovim audit row for plugins.
