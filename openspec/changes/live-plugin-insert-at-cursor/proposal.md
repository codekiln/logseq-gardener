## Why

A Logseq plugin that types for the person, such as one that inserts the current time at the caret from a key, can't do so in the live view: the host has no call for the open block editor, and a plugin command run from the editor closes it before the callback runs ([Issue #2546](https://github.com/codekiln/logseq-gardener/issues/2546), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq 0.10.15 gives plugins `logseq.Editor.insertAtEditingCursor`, `getEditingCursorPosition` and `getEditingBlockContent` for this ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L610-L618)), and runs a plugin's `/` command, palette command or key with the editor still open.

## What Changes

- The live plugin host gains `host.insertAtEditingCursor(text)`, `host.getEditingCursorPosition()` and `host.getEditingBlockContent()`, with Logseq's names. Each acts on the open block editor and settles with nothing useful when no editor is open, as Logseq's do.
- `insertAtEditingCursor` types the text at the caret as a paste of plain text does, so the editor's own undo takes it back and the block saves when the person leaves the editor.
- A plugin's `/` command, palette command or key run from the block editor still saves the block first, and now opens the editor again on the saved block, at the caret, before the callback runs. The callback finds the editor open, as in Logseq, and still receives the saved block's name.
- The published host offers none of the three calls, and the host API stays at version `1`.
- The Plugin Host API reference documents the calls and the changed commands, the How-To for site plugins names them, and the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for typing at the caret from a plugin, and the `/` command and palette command requirements keep the editor open for the callback.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js` and `host.mjs`. No new route and no change in `lsg lsp`.
- Node tests in `tests/live-host.test.cjs` and cases in `mise run live:plugin-browser-test`.
- Docs: `lsg/Ref/Plugin-Host-API` and `lsg/How-To/Add-a-Site-Plugin`.
