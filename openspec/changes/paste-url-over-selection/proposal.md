## Why

In Logseq, pasting a URL over selected text makes the text a link to the URL, so a person writes `[label](url)` in one step. In Neovim with `lsg`, `p` over a selection replaces the text with the URL, and the person has to press `\l` first and paste the URL in Insert mode. [Issue #1470 · Paste a URL over selected text to make a Markdown link, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1470) tracks the gap, which the External Links page of the Logseq Desktop audit found.

## What Changes

- In a Logseq graph buffer, pasting a URL over selected text on one line writes `[text](url)`, and pasting one line of text over a selected URL writes `[text](url)`, as Logseq 0.10.15 does. Every other paste works as before.
- The rule covers both ways a LazyVim user pastes: the terminal's paste key, such as `Cmd-V` on macOS, which reaches Neovim through `vim.paste`, and `p` or `P` in visual mode, which LazyVim's `clipboard=unnamedplus` makes a paste from the system clipboard.
- `p` and `P` hand every paste that does not make a link to the mapping the person already had, such as yanky.nvim's, or to Vim's own.
- New key settings `paste` and `paste_before`, `p` and `P` by default, where `false` leaves Vim's key alone, and a new option `paste_link`, on by default, for the terminal's paste.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for pasting a URL over a selection.

## Impact

- `lua/lsg/link.lua`: the paste rule and the visual `p` and `P` handlers.
- `lua/lsg/init.lua`, `lua/lsg/keys.lua`: the `paste` and `paste_before` keys, and the `vim.paste` wrapper.
- `tests/nvim/paste_link.lua` and `.mise/tasks/lsp/nvim-check`: checks for each case.
- `logseq-gardener-docs`: key pages for `p` and `P`, from which `doc/lsg.txt` is built, the External Links audit page, the links lesson of the LazyVim Logseq book, the Neovim Cheat Sheet, the plugin's options in the How-To, and a journal entry.
