## 1. Test

- [x] 1.1 Add a case to `tests/nvim/page_cmdline.lua` that types `:Lsg page`, Enter and `Person/Tiago`, and see `mise run nvim:lazyvim-check` fail with the `input()` prompt

## 2. Fix

- [x] 2.1 Make `:Lsg page` with no name type `:Lsg page ` on the command line in `lua/lsg/commands.lua`, and remove `complete_page`
- [x] 2.2 Remove the `input()` prompt's branch from the blink.cmp command-line override in `lua/lsg/completion.lua`
- [x] 2.3 See `mise run nvim:lazyvim-check` pass, and check `:Lsg page`, Enter and `Person/Tiago` on a copy of logseq-encode-garden

## 3. Record

- [x] 3.1 Say what `:Lsg page` with no name does in the how-to for editing a Logseq graph in Neovim
- [x] 3.2 Add the docs-journal entry for 2026-12-19
