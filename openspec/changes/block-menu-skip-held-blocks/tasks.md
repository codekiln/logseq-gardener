## 1. Index and candidates

- [x] 1.1 Keep each bullet's parent start in `index/mod.rs`.
- [x] 1.2 Skip the cursor's block and its parents, with and without an id, in `block_candidates` in `index/completion.rs`.
- [x] 1.3 Add a language server test for the scenario in the delta spec.

## 2. Documentation

- [x] 2.1 Update the Block References and Embeds page of the Logseq-Desktop-in-Neovim audit: the row, and the Gaps and plans table.
- [x] 2.2 Add a journal entry for today in `logseq-gardener-docs/journals/`.

## 3. Check

- [x] 3.1 Run the tests, `mise run docs:check`, `mise run lsp:typing` and `openspec validate --strict`.
- [x] 3.2 Try `((` with `mise run nvim:try --garden` on a copy of logseq-encode-garden.
