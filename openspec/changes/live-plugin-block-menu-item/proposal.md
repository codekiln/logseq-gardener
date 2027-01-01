## Why

A live view plugin can add a command to the block editor's `/` menu, but not to a block's right-click menu, which [Issue #2331](https://github.com/codekiln/logseq-gardener/issues/2331) built from Logseq's block menu. A Logseq plugin adds its own item there with `logseq.Editor.registerBlockContextMenuItem(label, action)` ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L587)), so a person can right-click a bullet and run the plugin on that block without opening its editor. [Issue #2332](https://github.com/codekiln/logseq-gardener/issues/2332), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306), asks for the same call in the live view.

## What Changes

- The live plugin host gains `host.registerBlockContextMenuItem(label, callback)`, which adds an item to the block menu and returns a function that removes it.
- The block menu lists the plugins' items after Collapse all, in the order they were registered, where Logseq draws them. The selection menu stays as it is, as in Logseq.
- Choosing a plugin's item calls the callback with `{ block }`, the same block name `registerSlashCommand` passes, in place of Logseq's `uuid`.
- The published host doesn't offer the member, and the host API stays at version `1`.
- The Plugin Host API reference, the How To for site plugins, the How To for the live view and the plugins row of the Logseq-Desktop-in-Neovim audit show the new member; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for a plugin's items in the block menu.
- `published-plugin-host`: the Host API requirement leaves `registerBlockContextMenuItem` out of the published host, as it does `registerSlashCommand`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `live.js`, and `crates/logseq-gardener-sdk/src/site/host.mjs`.
- `tests/live-host.test.cjs` and the browser tests of live and published plugins.
- Docs: `lsg/Ref/Plugin-Host-API`, `lsg/How-To/Add-a-Site-Plugin`, `lsg/How-To/See-a-Page-Live-in-a-Browser`, and the Logseq-Desktop-in-Neovim audit row for plugins.
