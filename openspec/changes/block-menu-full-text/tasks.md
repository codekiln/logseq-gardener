## 1. Index and candidates

- [x] 1.1 Keep each bullet's end and whole searched text, without the property lines Logseq hides, in `index/mod.rs`.
- [x] 1.2 Match block candidates, with and without an id, against that text, and give each candidate the block's lines, in `index/completion.rs`.
- [x] 1.3 Send a block candidate's lines as the completion item's Markdown documentation in the language server.
- [x] 1.4 Add SDK and language server tests for the scenarios in the delta specs.

## 2. LazyVim

- [x] 2.1 Turn the report in `tests/nvim/block_completion.lua` for two blocks drawn as one line into a check that the documentation window shows the selected block.

## 3. Documentation

- [x] 3.1 Update the Block References and Embeds page of the Logseq-Desktop-in-Neovim audit: the row, and the Gaps and plans table.
- [x] 3.2 Describe what the `((` menu matches and the window beside it in the How-To for editing a graph in Neovim and the Neovim Cheat Sheet.
- [x] 3.3 Add a journal entry for today in `logseq-gardener-docs/journals/`.

## 4. Check

- [ ] 4.1 Run the tests, `mise run docs:check`, `mise run lsp:typing` and `openspec validate --strict`.
- [ ] 4.2 Try `((` with `mise run nvim:try --garden` on a copy of logseq-encode-garden.
