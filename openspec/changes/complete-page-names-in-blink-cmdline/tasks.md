## 1. Test

- [x] 1.1 Add `tests/nvim/page_cmdline.lua`, which types `:Lsg page Person/Tiago`, `:Lsg page Tiago`, `:Lsg page person/tiago f`, and `\p` followed by `Person/Tiago` in LazyVim, reads blink.cmp's menu after each, accepts the first item for `person/tiago f`, and checks that `:Lsg pa` still lists `page`
- [x] 1.2 Run it from `mise run nvim:lazyvim-check` on a copy of the fixture graph with 120 pages under `Person/` that sort before `Person/Tiago Forte`, and see it fail on main
- [x] 1.3 Delete lazy.nvim's `pkg-cache.lua` in the task, so the check reads the checkout's `lazy.lua`

## 2. Fix

- [x] 2.1 Add `cmdline` in `lua/lsg/completion.lua`, which answers `:Lsg page` and the plugin's page prompt from `lsg.pageNames` for the whole typed name and hands other lines to blink.cmp's source
- [x] 2.2 Override the `cmdline` provider's `get_completions` in `lazy.lua`'s blink.cmp spec
- [x] 2.3 See `mise run nvim:lazyvim-check` pass, and check `:Lsg page Person/Tiago` and `\p` on a copy of logseq-encode-garden

## 3. Record

- [x] 3.1 Add the docs-journal entry for 2026-12-19
