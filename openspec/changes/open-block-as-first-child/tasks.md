## 1. Indent a new block under a block with children

- [x] 1.1 Add an `indentexpr` to `lua/lsg/outline.lua` that returns the first child's indent for a bare new `- ` line between a block and a deeper block, outside a code fence, and `-1` otherwise; set it and `indentkeys=o,O` in `attach`.
- [x] 1.2 Add checks to `tests/nvim/outline.lua`: `o` and Enter on a block with children give a first child; `o` on a block without children and on a closed fold give a sibling; `=` leaves an empty `-` block with children as it is.
- [x] 1.3 Run `mise run nvim:lazyvim-check` and the plugin checks, and repeat the reproduction from [Issue #1224 · o and Enter on a block with children make the new block the parent of those children](https://github.com/codekiln/logseq-gardener/issues/1224).

## 2. Record the change

- [x] 2.1 Add a journal entry in `logseq-gardener-docs/journals/2026_12_19.md`.
