## Why

Logseq's Shift+Enter adds a line to the block being edited instead of starting a new block. In Neovim with `lsg`, Enter at the end of a block starts a new block, and a person who wants a second line in the same block has to delete the new `- ` by hand. The Logseq Desktop audit found this gap in [Issue #955 · Audit what Logseq Desktop can do that Neovim with lsg can't](https://github.com/codekiln/logseq-gardener/issues/955), and [Issue #1324 · Continue a block on a new line with Shift+Enter, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1324) asks for the key.

## What Changes

- In insert mode in a Logseq graph buffer, `<S-CR>` writes a new line that continues the block under the cursor, indented to line up with the block's text. It writes no bullet.
- `<M-CR>` does the same, for terminals that cannot tell Shift+Enter from Enter.
- With the completion menu open, both keys keep their own meaning. In a code fence or above the first block, they write an ordinary new line.
- The Neovim guide and cheat sheet name both keys and say what a terminal needs to send Shift+Enter.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for the continuation keys.

## Impact

`lua/lsg/outline.lua`, a headless check in `tests/nvim/outline.lua`, and the Neovim guide and cheat sheet in `logseq-gardener-docs/`.
