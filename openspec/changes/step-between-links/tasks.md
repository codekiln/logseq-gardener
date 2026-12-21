## 1. Server

- [x] 1.1 Add the `lsg.links` command to `crates/logseq-gardener-lsp`: given a document URI, return each link range in document order, from the occurrences that answer `documentHighlight`, with nested links once, embeds and labelled links at their inner reference, and no `id::` value, property key or planning date
- [x] 1.2 Add a Rust test covering each kind of link, a nested link, Unicode, code blocks and inline code

## 2. Plugin

- [x] 2.1 Add `link_next = "]r"` and `link_previous = "[r"` to `keys` in `lua/lsg/init.lua`, set in normal and visual mode with which-key descriptions
- [x] 2.2 In `lua/lsg/link.lua`, ask for `lsg.links`, pick the next or previous link from the cursor or the selection start with a count, follow `'wrapscan'`, and select through the code `ar` uses
- [x] 2.3 Add Neovim tests in `tests/nvim/link_step.lua` for each scenario in the delta spec

## 3. Acceptance and docs

- [ ] 3.1 Launch real Neovim with LazyVim and the branch's plugin on a disposable graph, drive `]r`, `[r` and `var` through RPC, and record the input and the selected text in the pull request
- [ ] 3.2 Add a short section to the LazyVim Logseq book that helps the learner use `]r`, `[r` and `var`, with the "next reference" mnemonic
- [x] 3.3 Add the keys to the Neovim plugin's key list in the docs and an entry to the day's docs journal
