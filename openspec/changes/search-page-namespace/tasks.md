## 1. Server

- [x] 1.1 Add `namespace_files` to the index, built on `namespace_tree`, with the page's own file first, aliases followed and `up` applied
- [x] 1.2 Add `lsg.namespaceFiles` to the server's commands and its dispatch
- [x] 1.3 Test each scenario of the requirement `lsg.namespaceFiles` lists the files of a page and every page under it, with a fixture holding a namespace parent with no file, a `title::` page and an alias

## 2. Plugin

- [x] 2.1 Add `search` to `:Lsg`, with name completion from `lsg.pageNames`
- [x] 2.2 Open `Snacks.picker.grep` on the files, or fall back to `vim.ui.input`, `vimgrep` and the quickfix list
- [x] 2.3 Add the `search` action on `<localleader>/`, with its count, and its which-key description
- [x] 2.4 Add the key to the plugin spec's key table, the LazyVim key check and the headless Neovim checks

## 3. Try it

- [x] 3.1 Build with `mise run build:release` and run the acceptance test with `mise run nvim:try` on a disposable graph with a nested namespace, a parent with no file and a `title::` page; record the keys typed and the results in the pull request

## 4. Docs

- [x] 4.1 Add the key to the Neovim Cheat Sheet
- [x] 4.2 Write the Search page of the Logseq Desktop in Neovim audit, with namespace search as a LazyVim addition, and set its status in the audit's index
- [x] 4.3 Add the docs journal entry and the pull request's `## Changelog`
