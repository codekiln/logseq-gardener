## Why

In Vim, `.` repeats the last change, and a person who adds a block under one block and then wants the same block under another expects `.` to do it. In a Logseq graph buffer, `o` on a block with properties such as `id::` moves to the block's last line before it opens the new block, so the properties stay on the old block, as Logseq keeps them. `.` repeats only the `o` and the typed text, not that move, so on a second block with properties it opens the new block above them and takes them from that block. A block reference to that block then breaks. [Issue #1245 · Make . repeat the o that opens a block after its properties](https://github.com/codekiln/logseq-gardener/issues/1245) tracks this. [Pull request #1243 · o and Enter open the new block below a block's properties](https://github.com/codekiln/logseq-gardener/pull/1243) added lsg's `o` and listed this as a known limit in [its design](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-12-19-keep-properties-on-new-block/design.md).

## What Changes

- `.` after lsg's `o` opens the new block where `o` would on the block the cursor is on, with the same text and count. A count typed before `.`, as in `3.`, replaces the count given to `o`.
- `o` with a count on a block with properties opens every new block at the level of the first. Before, the second block went one tab deeper, because Neovim's own count repeated the keys that wrote the first block's bullet.
- `u` still undoes `o` with a count, or `.`, in one step.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: the requirement "Outline editing keys in a Logseq graph buffer" says what `.` repeats after `o` and where `o` with a count puts its blocks.

## Impact

- `lua/lsg/outline.lua`: the `o` mapping, and a repeat function set as `operatorfunc`.
- `tests/nvim/outline.lua` and `tests/nvim/lazyvim.lua`: checks for `.`, a count, and `u`.
- `logseq-gardener-docs`: a journal entry.
