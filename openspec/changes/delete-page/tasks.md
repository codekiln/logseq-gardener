## 1. Server

- [ ] 1.1 Add `lsg.deletePage` to `commands.rs`: move the file to `logseq/.recycle/`, take the page out of `:favorites`, refuse Contents
- [ ] 1.2 Add the `delete` page item to `live/page_menu.rs`, which sends `lsg/deletePage` to the editor holding the page
- [ ] 1.3 Test both in `tests/lsp_delete_page.rs` and `tests/lsp_live_view.rs`

## 2. Neovim

- [ ] 2.1 Add `M.delete_page` to `commands.lua`, `:Lsg delete`, the `delete_page` key `\D` with its which-key name, and the `lsg/deletePage` handler in `server.lua`
- [ ] 2.2 Add `tests/nvim/delete_page.lua` to `mise run lsp:nvim-check`
- [ ] 2.3 Document `:Lsg delete` and `\D` in `doc/lsg.txt`

## 3. Live view

- [ ] 3.1 Add Delete page after Copy page URL in More, hidden on Contents, with Logseq's dialog before it runs
- [ ] 3.2 Extend `.mise/tasks/live/page-menu-browser-test.py`: the item's place, Cancel, and Yes moving the file

## 4. Docs

- [ ] 4.1 Update the Use a page's menu row and the Gaps and plans table on the Links and Pages audit page, add `lsg/Keymap/Backslash-Shift-d`, and the Neovim Cheat Sheet
- [ ] 4.2 Add a journal entry file and the pull request's `## Changelog`
