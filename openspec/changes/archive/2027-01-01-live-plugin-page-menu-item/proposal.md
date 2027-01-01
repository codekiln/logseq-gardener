## Why

The live view's More now shows Logseq's page items ([Issue #2445](https://github.com/codekiln/logseq-gardener/issues/2445)), but a plugin can't add its own there. A Logseq plugin adds a page menu item with `logseq.App.registerPageMenuItem(label, action)` ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L492-L495)), so a person can run it on the whole page, such as "Count words on this page". [Issue #2446](https://github.com/codekiln/logseq-gardener/issues/2446), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306), asks for the same call in the live view.

## What Changes

- The live plugin host gains `host.registerPageMenuItem(label, callback)`, which adds an item to the page items in More and returns a function that removes it.
- More lists the plugins' items after Make public or Make private, the last page item, in the order they were registered, where Logseq draws them. They show and hide with the other page items, so they are absent while zoomed.
- Choosing a plugin's item calls the callback with `{ page }`, the page's name in lower case, as Logseq passes it. `host.getPage` reads that name.
- The published host doesn't offer the member, and the host API stays at version `1`.
- The Plugin Host API reference, the How To for site plugins, the How To for the live view and the plugins row of the Logseq-Desktop-in-Neovim audit show the new member; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for a plugin's items in More's page items.
- `published-plugin-host`: the Host API requirement leaves `registerPageMenuItem` out of the published host, as it does `registerBlockContextMenuItem`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `live.js`, and `crates/logseq-gardener-sdk/src/site/host.mjs`.
- `tests/live-host.test.cjs` and the browser tests of live and published plugins.
- Docs: `lsg/Ref/Plugin-Host-API`, `lsg/How-To/Add-a-Site-Plugin`, `lsg/How-To/See-a-Page-Live-in-a-Browser`, and the Logseq-Desktop-in-Neovim audit row for plugins.
