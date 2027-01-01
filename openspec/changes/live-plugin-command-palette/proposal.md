## Why

The live view now has a command palette on `Mod+Shift+P` ([Issue #2334](https://github.com/codekiln/logseq-gardener/issues/2334), PR [#2352](https://github.com/codekiln/logseq-gardener/pull/2352)), but only the view's own commands are in it. A site plugin can add a `/` command to the block editor, yet it has no way to offer a command that works outside the editor, such as one that acts on the selected blocks, and no way to give a command a key ([Issue #2335](https://github.com/codekiln/logseq-gardener/issues/2335), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq 0.10.15 lets a plugin do both with `logseq.App.registerCommandPalette({ key, label, keybinding }, action)` ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L374-L389)).

## What Changes

- The live plugin host gains `host.registerCommandPalette({ key, label, keybinding }, callback)`, which adds a command to the palette and returns a function that removes it.
- The palette lists a plugin's commands with the view's own, in Logseq's order, filtered by the same fuzzy score, each with its key when it has one.
- Running a plugin's command from the block editor saves the block's text as leaving the editor does, closes the editor, and calls the callback with the block's name. From a selection, the callback receives the selected blocks' names, and the selection stays.
- A `keybinding` binds the command to a key. A key that types or edits text, a key the live view or the browser uses, a key an earlier command took, and a key sequence stay unbound: the host logs a warning and registers the command without its key.
- The published host doesn't offer the member, and the host API stays at version `1`.
- The Plugin Host API reference, the How To for the live view and the plugins row of the Logseq-Desktop-in-Neovim audit show the new member; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for a plugin's commands in the command palette, with their keys.
- `published-plugin-host`: the Host API requirement leaves `registerCommandPalette` out of the published host, as it does `registerSlashCommand`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`host.mjs`, `live.js`) and `crates/logseq-gardener-sdk/src/site/host.mjs`.
- `tests/live-host.test.cjs`, the palette's browser test, and the published plugins' browser test.
- Docs: `lsg/Ref/Plugin-Host-API`, `lsg/How-To/See-a-Page-Live-in-a-Browser`, and the Logseq-Desktop-in-Neovim audit row for plugins.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
