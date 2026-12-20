## Why

When a person pastes a screenshot into Logseq Desktop, Logseq saves the image in the graph's `assets/` folder and puts a link to it in the block. A person editing the same graph in LazyVim with `lsg` has to save the file and type the link by hand, as [Issue #1298 · Paste an image from the clipboard into assets/ with a link, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1298) reports. This change adds `<localleader>i` to `lsg`'s LazyVim plugin, which saves the clipboard's image under the name Logseq 0.10.15 would give it and puts in the link Logseq would write, so the graph looks the same whichever editor pasted. `lsg` reads the clipboard the way img-clip.nvim does, the plugin LazyVim users already install for pasting images.

## What Changes

- A new server command, `lsg.assetLink`, answers with the file Logseq would write for a pasted file and the link Logseq would insert from the page being edited, such as `assets/image_1766246400000_0.png` and `![image.png](../assets/image_1766246400000_0.png)`.
- A new `:Lsg image` subcommand and a buffer-local key, `<localleader>i`, with the which-key name `Paste clipboard image`, save the clipboard's image to that file, creating `assets/` when it is missing, and put the link after the cursor.
- With no image on the clipboard, or no clipboard tool, the command says so and changes nothing.
- The Neovim guide, the cheat sheet and the docs journal describe the key, and the journeys page says that `tests/nvim/paste_image.lua` checks the paste.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the `lsg.assetLink` command.
- `neovim-plugin`: adds `:Lsg image` and the `<localleader>i` key to the default keys.

## Impact

- `crates/logseq-gardener-sdk/src/pasted_assets.rs` (new): the file name and link Logseq writes for a pasted file, with unit tests.
- `crates/logseq-gardener-lsp/src/features/commands.rs` and `clock.rs`: the `lsg.assetLink` command and the time in milliseconds.
- `lua/lsg/clipboard.lua` (new), `lua/lsg/commands.lua`, `lua/lsg/keys.lua`, `plugin/lsg.lua`: reading the clipboard, the subcommand and the key.
- Tests: `tests/lsp_assets.rs` (new), `tests/nvim/defaults.lua`, a new `tests/nvim/paste_image.lua` with a stand-in clipboard tool.
- `logseq-gardener-docs/`: the Neovim guide, the cheat sheet, the journeys page and a journal entry.
- `THIRD_PARTY_NOTICES.md`: credits img-clip.nvim, whose clipboard commands `lsg` follows.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md): `lsg` matches Logseq by default, and a preference is a setting that is off by default.
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md): the key works with the plugin's install spec alone.
- [My/Principle/Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md): the clipboard commands are the ones img-clip.nvim already proved across platforms.
