## 1. Server

- [x] 1.1 Add `lsg.namespace` to `crates/logseq-gardener-lsp/src/features/commands.rs`, reading the namespace index, with unit tests for each scenario of "The namespace command"
- [x] 1.2 Check in the Logseq 0.10.15 app whether a page hidden by `public:: false` or `:hidden` shows in a parent's Hierarchy, and open a `parity` issue if the index differs. Checked in Logseq's 0.10.15 source, not the app: `get-namespace-pages` in `frontend/db/model.cljs` applies no visibility filter, so a `public:: false` page shows in the Hierarchy, and Logseq never reads a file under `:hidden`. `\h` offers the `public:: false` page and leaves out the hidden folder's page, so no parity issue is needed

## 2. Plugin

- [x] 2.1 Add `lua/lsg/winbar.lua` with the top line, its narrow-window shortening and its handling of another plugin's `winbar`, plus the `winbar` setup option and the `lsg_winbar` switch on `<leader>uB`
- [x] 2.2 Change `:Lsg hierarchy` to the parent-and-children picker on `lsg.namespace`, and keep the code lens on the full list from `lsg.namespacePages`
- [x] 2.3 Add `:Lsg name` and `\yp`, and add both to `:Lsg <Tab>` completion and the which-key names
- [x] 2.4 Add `tests/nvim/namespace.lua` to `mise run lsp:nvim-check`, covering each plugin scenario

## 3. Acceptance and docs

- [x] 3.1 Drive the breadcrumb, copy, parent and child keys in real LazyVim with the branch's plugin on a disposable graph, check the heading outline still works, and record the input and results in the pull request
- [x] 3.2 Add a short exercise to the LazyVim Logseq book and the keys to `lsg/Ref/Neovim-Cheat-Sheet`
- [x] 3.3 Mark the namespace rows of the Logseq Desktop audit for issue #955
