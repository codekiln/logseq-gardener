## Why

A Logseq page often links a file kept beside it: a PDF to read, a spreadsheet, a recording. Logseq Desktop 0.10.15 adds any file to the graph in three ways, the `/Upload an asset` command, dropping a file on a block, and pasting a file, and each copies the file into `assets/` and writes a link to it. In Neovim with `lsg`, only a clipboard image gets there; any other file means copying it by hand, renaming it as Logseq would, and typing the link, and the Assets audit lists the gap ([Issue #1417](https://github.com/codekiln/logseq-gardener/issues/1417)). Copying the file is a change to the garden, so it belongs in `lsg lsp`, where every editor gets it. A terminal has no file dialog or drop event, so the design's Context compares how a Neovim user can name the file, and follows img-clip.nvim, the plugin LazyVim users already use to drop an image into Neovim.

## What Changes

- A new server command, `lsg.addAsset`, copies a file from anywhere on disk into the garden's `assets/` folder under the name Logseq gives it, and answers with the link Logseq writes.
- `:Lsg asset <path>`, with file-name completion, and the key `\U`, U for Logseq's Upload an asset, add a file and put its link after the cursor. With no path, `\U` types `:Lsg asset ` on the command line.
- In Normal mode, a terminal paste of one absolute path or `file://` URI that names an existing file, which is how a terminal delivers a dropped file, adds that file instead of pasting its path, as img-clip.nvim does for an image.
- The Assets audit row and its gap row, lesson 07 of the LazyVim Logseq book, the Neovim Cheat Sheet, a keymap page for `\U` and the docs journal describe it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: `lsg.addAsset` copies a file into `assets/` and answers with Logseq's link.
- `neovim-plugin`: `:Lsg asset`, `\U` and a pasted file path add a file to `assets/` with its link.

## Impact

- `crates/logseq-gardener-lsp/src/features/commands.rs`: the new command, beside `lsg.assetLink`, using the SDK's `pasted_assets` names and links. An older server lacks the command, and the plugin says the running `lsg` is too old.
- `lua/lsg/commands.lua`, `lua/lsg/link.lua`, `lua/lsg/keys.lua`, `lua/lsg/init.lua`: the subcommand, its completion, the paste handling and the key.
- Tests: `tests/lsp_assets.rs` and a Neovim test run by `mise run lsp:nvim-check`.
- Docs: the Assets audit page, lesson 07, the Neovim Cheat Sheet, `lsg/Keymap/Backslash-Shift-u` and the docs journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
