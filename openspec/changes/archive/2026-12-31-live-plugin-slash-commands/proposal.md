## Why

A site plugin in the live view can read and change blocks, but it has no place in the block editor's menus ([Issue #2243](https://github.com/codekiln/logseq-gardener/issues/2243), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). A person can't type `/` in a block and pick a plugin's command, such as one that stamps the block with today's weather or adds a checklist under it. Logseq 0.10.15 lets a plugin add such a command with `logseq.Editor.registerSlashCommand` ([`LSPlugin.user.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L286-L299)), and [Issue #2240](https://github.com/codekiln/logseq-gardener/issues/2240) has since given the live view's block editor a `/` menu.

## What Changes

- The live plugin host gains `host.registerSlashCommand(label, callback)`, which adds a command to the block editor's `/` menu and returns a function that removes it.
- The menu lists the plugins' commands after `lsg`'s own, filtered by the text typed after `/` with the same matching `lsg`'s commands use.
- Picking a plugin's command removes the typed `/` text, saves the block's text as leaving the editor does, and then calls the callback with the block's name in the page version that holds the saved text, so the callback can pass it to `host.edit`, `host.insert` or `host.text`.
- Logseq's other form, a list of editor steps in place of a callback, stays out of this version.
- The published host doesn't offer the member, and the host API stays at version `1`.
- The Plugin Host API reference, the How To for site plugins and the plugins row of the Logseq-Desktop-in-Neovim audit show the new member; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for a plugin's `/` commands in the block editor.
- `published-plugin-host`: the Host API requirement leaves `registerSlashCommand` out of the published host, as it does `edit` and `text`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`host.mjs`, `live.js`, `complete.rs`, `http.rs`, `mod.rs`), `crates/logseq-gardener-sdk/src/site/host.mjs`, and the SDK's command ranking.
- `tests/lsp_live_view.rs`, a unit test in `block_commands.rs`, and the browser tests of live and published plugins.
- Docs: `lsg/Ref/Plugin-Host-API`, `lsg/How-To/Add-a-Site-Plugin`, and the Logseq-Desktop-in-Neovim audit row for plugins.
