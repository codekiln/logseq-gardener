## Why

In Logseq Desktop, `mod+shift+r` with the cursor in a block reference puts the block's text in place of the reference, and right-clicking a reference offers "Replace with text" and "Replace with embed". Neovim with lsg had no way to do either, so a person who wanted a block's words where a reference stood had to open the block, copy its lines and delete the reference by hand. codekiln's garden holds hundreds of block references and thousands of embeds. [Issue #1351 · Replace a block reference with the block's text or an embed, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1351) asks for both.

## What Changes

- `lsg lsp` offers two code actions on a `((id))`: `Replace with text` puts the block's text in its place, without the block's properties and its logbook, and `Replace with embed` writes `{{embed ((id))}}`.
- In a Logseq graph buffer, `\rt` and `\re` run them, `:Lsg replace text` and `:Lsg replace embed` do the same, and `\l` lists both.
- The Block References and Embeds page of the Logseq Desktop in Neovim audit marks the feature Works, and lesson 07 of the LazyVim Logseq book, the How-To and the cheat sheet show the keys.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds a requirement for the two code actions on a block reference.
- `neovim-plugin`: adds a requirement for `\rt`, `\re` and `:Lsg replace`.

## Impact

- `crates/logseq-gardener-sdk/src/index/reference_replacements.rs`: plans both edits.
- `crates/logseq-gardener-lsp/src/features/code_actions.rs`: offers them, and the server advertises `refactor.inline` and `refactor.rewrite`.
- `lua/lsg/commands.lua`, `keys.lua`, `init.lua` and `link.lua`: the keys, the subcommand and the menu entries.
- Tests: `tests/lsp_code_actions.rs`, `tests/nvim/replace_reference.lua` and `tests/nvim/defaults.lua`.
