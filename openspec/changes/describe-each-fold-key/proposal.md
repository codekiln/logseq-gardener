## Why

Every fold key in a Logseq page had the same description, "Fold, and write collapsed:: to the page as Logseq does". LazyVim's keymaps picker (`<leader>sk`) therefore listed eight rows that differed only in the key, and which-key's `z` popup lost the names that tell `zc` from `zM`. [Issue #1344 · Give each fold key its own description, so the keymaps picker tells them apart](https://github.com/codekiln/logseq-gardener/issues/1344) asks for a description per key.

## What Changes

- Each of `zc`, `zo`, `za`, `zC`, `zO`, `zA`, `zM` and `zR` gets its own description. The description starts with what the key does, in the words of Neovim's `:help fold-commands`, and ends with `(writes collapsed::)`. A cut-off description in the picker or the popup still shows what the key does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: "Fold keys write the fold to the page" names each key's description.

## Impact

- `lua/lsg/fold.lua` and `tests/nvim/fold.lua`.
