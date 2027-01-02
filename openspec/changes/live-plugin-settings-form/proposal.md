## Why

A live view plugin can keep settings in Logseq's file since [Issue #2447](https://github.com/codekiln/logseq-gardener/issues/2447), but a person can change them only by editing `~/.logseq/settings/<plugin id>.json` by hand. Logseq 0.10.15 draws a form from the plugin's schema, and a plugin can open it with `logseq.showSettingsUI()` ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L1059-L1061)). [Issue #2492](https://github.com/codekiln/logseq-gardener/issues/2492), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306), asks for that form in the live view.

## What Changes

- The live view draws a plugin's settings form as a dialog, with a row for each schema item, as Logseq's plugin settings panel does: a text box or the input `inputAs` names for `string` and `number`, a switch for `boolean`, a list, radio buttons or checkboxes for `enum`, the value as JSON and the file's place for `object`, and a heading for `heading`.
- Each change saves its key through the same path as `host.updateSettings`, at once, or a second after the last keystroke in a text box, as Logseq does. The form follows changes from other tabs and programs, and a save that fails shows an error notice.
- The command palette lists "Settings: <plugin id>" for each plugin with a schema.
- The live plugin host gains `host.showSettingsUI()` and `host.hideSettingsUI()`. The published host doesn't offer them, and the host API stays at version `1`.
- The Plugin Host API reference, the plugins row of the Logseq-Desktop-in-Neovim audit and the Changelog show the form and the calls.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for a plugin's settings form, its palette command and the two calls.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`, `live.css` and `host.mjs`.
- `tests/live-host.test.cjs` and the `live:plugin-browser-test` task.
- Docs: `lsg/Ref/Plugin-Host-API`, `lsg/How-To/Add-a-Site-Plugin` and the Logseq-Desktop-in-Neovim audit.
