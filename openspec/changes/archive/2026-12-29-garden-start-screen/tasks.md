## 1. Plugin

- [x] 1.1 Add `start_screen = "dashboard"` to `lua/lsg/init.lua`'s defaults
- [x] 1.2 Write `lua/lsg/dashboard.lua`: find the garden from the working folder, start its `lsg lsp` without attaching, build the section generator, and open today's journal for `"journal"`
- [x] 1.3 Add the optional snacks.nvim spec to `lazy.lua` that inserts the generator after the header
- [x] 1.4 Make `:Lsg page`, its completion and `:Lsg cards` use the garden's running client when the buffer has none

## 2. Checks

- [x] 2.1 Add `tests/nvim/dashboard.lua` to `mise run nvim:lazyvim-check`: draw the dashboard in a garden and outside one, read its lines and keys, press `a` from cold and open a page, press `t` and a recent page's number, check no key meets LazyVim's, and keep `logseq/` files out of recent pages, and check `start_screen = false`
- [x] 2.2 Try it with `mise run nvim:try --garden` on logseq-encode-garden and look at the screen

## 3. Docs

- [x] 3.1 Describe the start screen and `start_screen` in `doc/lsg.txt`
- [x] 3.2 Add the start screen to the Journals audit page, the Neovim Cheat Sheet and book lesson 01
- [x] 3.3 Changelog bullet in the pull request, docs journal entry, cleanup sub-issue
