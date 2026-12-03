## 1. Server

- [x] 1.1 Keep the inlay hints of each open document in the server's state
- [x] 1.2 Add `inlay_hints::refresh`, which compares the hints of the open documents after a change to the index and sends `workspace/inlayHint/refresh` to a client that supports it
- [x] 1.3 Call it after an opened, changed and closed buffer in `features/sync.rs` and after a change on disk in `features/watch.rs`

## 2. End-to-end tests

- [x] 2.1 Let the test client announce `workspace.inlayHint.refreshSupport`
- [x] 2.2 Cover in `tests/lsp_inlay_hints.rs` a referenced block that changes in another buffer, an edit that changes no hint, a closed buffer, an edit of the page that shows the hint, a file that changes and goes on disk, and a client without refresh support

## 3. Neovim and documentation

- [x] 3.1 Say in `lsg/How To/Edit a Garden in Neovim` that a hint follows the referenced block
- [x] 3.2 Extend `mise run lsp:nvim-check` to change the referenced block in a buffer of `pages/Fruit___Apple.md` and check the hint in `pages/Recipes.md`
- [x] 3.3 Describe the request in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 3.4 Record the time of an edit on the encode garden in the PR
