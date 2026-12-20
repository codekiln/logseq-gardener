## Why

A screenshot belongs in a Logseq page as a file in the graph's `assets/` folder and an image link to it. Logseq Desktop does both when a person pastes. A LazyVim user editing the same graph with `lsg` has to save the file and type the link by hand ([Issue #1298](https://github.com/codekiln/logseq-gardener/issues/1298)). A graph edited from both editors should hold the same files and links whichever one pasted. So `lsg` names the file and writes the link as Logseq 0.10.15 does, and reads the clipboard as img-clip.nvim does, the plugin LazyVim users already use for this. The design's Context compares the two and says what `lsg` takes from each.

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
