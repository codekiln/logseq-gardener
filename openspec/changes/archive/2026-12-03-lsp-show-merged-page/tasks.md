## 1. Server

- [x] 1.1 Remember the merge a rename answered with when the request names the renamed page's document
- [x] 1.2 Send `window/showDocument` for the page that received the blocks when that document closes or its file is reported deleted, and the file is gone
- [x] 1.3 Share the `window/showDocument` request with `lsg.openJournal`

## 2. End-to-end tests

- [x] 2.1 Extend `tests/lsp_rename.rs` with a merge from the renamed page's document in both orders of close and delete, a merge from another document, a plain rename and a client that shows no documents

## 3. Neovim and documentation

- [x] 3.1 Say under "Rename a page or a tag" in `lsg/How To/Edit a Garden in Neovim` that Neovim shows the other page
- [x] 3.2 Extend `mise run lsp:nvim-check` to fail unless the window shows `pages/Pear tart.md` after the merge
- [x] 3.3 Describe the request in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 3.4 Record what Neovim showed with codekiln's configuration in `design.md` and in the PR
