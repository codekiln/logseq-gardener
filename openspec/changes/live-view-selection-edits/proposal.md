## Why

With blocks selected in Logseq, Tab and Shift+Tab indent and outdent them together, the move keys move them together, and `Mod+C` and `Mod+X` copy and cut them as a Markdown outline. The live view can now select blocks and delete them ([Issue #2272](https://github.com/codekiln/logseq-gardener/issues/2272)), but every other key does nothing to the selection, so a person who wants to move three blocks has to move each one from its editor. [Issue #2273](https://github.com/codekiln/logseq-gardener/issues/2273) asks for the rest of Logseq's selection keys, as part of the live editor epic in [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- With blocks selected, Tab and Shift+Tab indent and outdent them together with their children.
- `Mod+Shift+Up` and `Mod+Shift+Down` (`Alt+Shift+Up` and `Alt+Shift+Down` outside macOS) move them together above the block before them or below the block after them.
- Each of these is one edit, which Neovim records as one undo step, and the selection stays on the moved blocks.
- `Mod+C` copies the selected blocks with their children to the clipboard as a Markdown outline, without their `id::` lines. `Mod+X` copies them the same way and then removes them as Backspace does.
- The live view's edit request takes a `last` line for its `indent`, `outdent`, `move-up` and `move-down` actions, so one request moves every selected block; the block text request takes a list of `lines` and answers with their outline.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: adds indenting, moving, copying and cutting the selected blocks.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`: the selection's new keys and the clipboard.
- `crates/logseq-gardener-lsp/src/features/live/http.rs`, `mod.rs` and `blocks.rs`: the `last` of a shift edit, moving a run of blocks, and the copied outline.
- Docs: the block selection rows of the Logseq Desktop in Neovim audit, the live view How-To and lesson 11 of the book.
