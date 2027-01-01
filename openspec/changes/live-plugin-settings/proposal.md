## Why

A Logseq plugin lets a person choose its options, such as which tag a kanban board reads, and the live view's plugins have no place to keep them. Logseq 0.10.15 keeps each plugin's settings in `~/.logseq/settings/<plugin id>.json` and gives plugins `logseq.useSettingsSchema`, `logseq.settings`, `logseq.updateSettings` and `logseq.onSettingsChanged` ([LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L611-L632)). [Issue #2447](https://github.com/codekiln/logseq-gardener/issues/2447) asks `lsg` to use the same file, so a person who moves from Logseq keeps the settings they have.

## What Changes

- The live view's plugin host gains `host.useSettingsSchema(schema)`, `host.settings`, `host.updateSettings(attrs)` and `host.onSettingsChanged(listener)`, as Logseq's calls work.
- `lsg lsp` reads and writes `~/.logseq/settings/<plugin id>.json` for the plugins that `:lsg/live-plugins` lists, and only for requests that carry the live view's token.
- A change to the file from any program, such as a text editor or Logseq, reaches the plugin's `onSettingsChanged` listeners.
- Docs: `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement `Plugin settings`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/http.rs` and a new `settings.rs` beside it: the `/_lsg/live/settings` route, which reads, writes and watches the file.
- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `crates/logseq-gardener-sdk/src/site/host.mjs`: the four calls, and loading a plugin's settings before its `setup` runs.
- Tests: `tests/live-host.test.cjs` and `tests/lsp_live_view.rs`.
- A file outside the garden that `lsg lsp` writes: `~/.logseq/settings/<plugin id>.json`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
