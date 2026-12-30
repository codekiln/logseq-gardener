## Why

Below each page, Logseq 0.10.15 lists the blocks that link the page, grouped by page, each block under its parent blocks and with its children, and you edit each one there ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245)). In LazyVim, `gr` lists each place in a picker, one line each, with no children, and you edit a block only after opening its page. [Issue #2084 · Show a page's linked references with their children in a split, and edit them there](https://github.com/codekiln/logseq-gardener/issues/2084) asks for the Logseq view. It is the first open gap in Links and Pages, the first area marked Partly in the [Logseq Desktop in Neovim audit](https://codekiln.github.io/logseq-gardener/lsg/Ref/Logseq-Desktop-in-Neovim/).

## What Changes

- `\L` and `:Lsg linked` open the current page's linked references in a split below the page. Each block shows under a title line with its page and its nearest parent blocks, then its lines and all its children's.
- You edit the blocks there, and `:w` saves each block you changed to its own page, as `\qe` already does for a query's results.
- `gr` stays LazyVim's references picker.
- `lsg lsp` gains the `lsg.linkedReferences` command, which answers with a page's linked references as the lines each page holds.
- The view of a query's results and the new view share one Lua module, `lsg.blocks_view`, so both save and refuse in the same way.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for the linked references split.
- `language-server`: a new requirement for `lsg.linkedReferences`.

## Impact

- `crates/logseq-gardener-sdk/src/index/linked_references.rs`: the blocks and their lines, built on `GardenIndex::reference_blocks`.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: the `lsg.linkedReferences` command.
- `lua/lsg/blocks_view.lua`, `lua/lsg/linked.lua`, `lua/lsg/query_edit.lua`: the shared view, the new view, and the query view moved onto the shared one.
- `lua/lsg/init.lua`, `keys.lua`, `commands.lua`: the `\L` key and `:Lsg linked`.
- Tests: an SDK test, an LSP test and a Neovim check.
- `logseq-gardener-docs`: the Links and Pages audit row and its gap, a key page for `\L`, the How-To, lesson 03 of the book, the cheat sheet and a journal entry. `doc/lsg.txt` is generated again.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
