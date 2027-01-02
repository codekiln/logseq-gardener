## Why

A Logseq plugin can bind a key that runs its code without listing a command in the palette, such as a plugin that inserts today's weather on `mod+shift+w`. It does so with `logseq.App.registerCommandShortcut(keybinding, action, opts)` ([`LSPlugin.user.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L164-L191)). In the live view a plugin can bind a key only through `host.registerCommandPalette`, which also lists the command in the palette, so such a plugin shows an entry its author never meant to show ([Issue #2548](https://github.com/codekiln/logseq-gardener/issues/2548), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)).

## What Changes

- The live plugin host gains `host.registerCommandShortcut(keybinding, callback, opts)`, which binds a key to the callback and returns a function that removes the key.
- `keybinding` is a key string, which means mode `global`, or a `{ mode, binding, mac }` object, as in Logseq. The key follows the palette command's rules: the same modes, `mod`, `mac`, the same refused keys, and nothing while the focus is in a text field other than the block editor.
- The palette doesn't list the command.
- The published host doesn't offer the member, and the host API stays at version `1`.
- The Plugin Host API reference and the plugins row of the Logseq-Desktop-in-Neovim audit show the new member; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for a plugin's key with no palette entry.
- `published-plugin-host`: the Host API requirement leaves `registerCommandShortcut` out of the published host, as it does `registerCommandPalette`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`host.mjs`, `live.js`) and `crates/logseq-gardener-sdk/src/site/host.mjs`.
- `tests/live-host.test.cjs`, the palette's browser test, and the published plugins' browser test.
- Docs: `lsg/Ref/Plugin-Host-API` and the Logseq-Desktop-in-Neovim audit row for plugins.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
