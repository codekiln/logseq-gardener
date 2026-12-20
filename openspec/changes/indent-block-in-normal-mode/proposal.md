## Why

A person who writes in Logseq presses Tab and Shift+Tab to indent and outdent a block, whether they are typing in it or have selected it with Escape. In a Logseq graph buffer, lsg gives those keys that meaning in insert and visual mode only. In normal mode, where Escape leaves a Neovim user, `<Tab>` jumps forward in the jumplist and `<S-Tab>` does nothing. A Logseq user who presses Escape and then Tab lands somewhere else in the file, with the block still where it was. codekiln asked for this in their [2026-12-20 lsg log](https://codekiln.github.io/logseq-encode-garden/#/page/lsg%2FLog%2F26%2F12%2F20-Sun), and [Issue #1295 · Indent and outdent a block with Tab and Shift+Tab in normal mode](https://github.com/codekiln/logseq-gardener/issues/1295) tracks it.

## What Changes

- `<Tab>` and `<S-Tab>` in normal mode indent and outdent the cursor's block with its children, as in insert mode. A count repeats the move, one `u` undoes it, and `.` repeats it on another block.
- On a line in a code fence or above the first block, `<Tab>` keeps Neovim's jump forward.
- `<C-i>` stays Neovim's jump forward in a terminal that tells it apart from `<Tab>`.
- When sidekick.nvim, from LazyVim's `ai.sidekick` extra, has a next edit to show, normal-mode `<Tab>` goes to that edit first, as LazyVim sets it.
- `>>` and `<<` keep Neovim's one-line shift.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: the requirement "Outline editing keys in a Logseq graph buffer" adds normal mode to `<Tab>` and `<S-Tab>`, and says what happens to `<C-i>`, `>>` and `<<`.

The change decides no page that lsg knows, offers, shows or publishes, so the page cases in `.rulesync/rules/logseq-parity.md` do not apply.

## Impact

- `lua/lsg/outline.lua`: normal-mode `<Tab>`, `<S-Tab>` and `<C-i>`, and a function that `.` calls through `operatorfunc`.
- `tests/nvim/outline.lua` and `tests/nvim/lazyvim.lua`: checks for normal-mode `<Tab>`, `<S-Tab>`, a count, `u`, `.` and the jump forward.
- `logseq-gardener-docs`: `lsg/How To/Edit a Logseq Graph in Neovim`, lesson 02 of the LazyVim Logseq book, and a journal entry.
