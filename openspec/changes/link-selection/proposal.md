## Why

In Logseq, `mod+l` turns selected text into a link's label, or a selected URL into its target, so a person writes `[label](url)` without typing the brackets. In Neovim with `lsg` a person types every bracket by hand. External links are among the most common things in codekiln's journals. [Issue #1352 · Turn selected text into a Markdown link, as Logseq's mod+l and paste do](https://github.com/codekiln/logseq-gardener/issues/1352) tracks the gap, which the External Links page of the Logseq Desktop audit found.

## What Changes

- `<localleader>l` in visual mode turns the selected text into a Markdown link, as Logseq's `mod+l` does: selected text becomes `[text]()` with the cursor between the parentheses, and a selected URL, page reference or block reference becomes `[](url)` with the cursor between the brackets. Neovim is in Insert mode afterwards, ready for the other half.
- `:Lsg link` does the same for the last visual selection when it has a range, as `:'<,'>` gives it, and with no range writes `[]()` at the cursor and starts Insert mode between the brackets.
- Pasting a URL over selected text, which Logseq turns into `[text](url)`, moves to a follow-up issue. Neovim's visual `p` belongs to Vim and to yanky.nvim in LazyVim, and changing it needs its own design.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for turning a selection into a link, with its key and its `:Lsg link` subcommand.

## Impact

- `lua/lsg/link.lua`: the function that writes the link.
- `lua/lsg/keys.lua`, `lua/lsg/init.lua`, `lua/lsg/commands.lua` and `plugin/lsg.lua`: the key `link_selection` and the subcommand `link`.
- `tests/nvim/link_selection.lua`, `tests/nvim/lazyvim.lua` and `.mise/tasks/lsp/nvim-check`: checks for each case, and for the visual-mode key beside LazyVim's keys.
- `logseq-gardener-docs`: the External Links audit page, the Neovim Cheat Sheet, and a journal entry.
