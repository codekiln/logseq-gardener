## 1. Command

- [x] 1.1 Add `lua/lsg/tutorial.lua`: find the plugin's documentation graph, sync the copy and the release folder with the three-way merge, and open the front page or a lesson
- [x] 1.2 Add the `tutorial` subcommand to `lua/lsg/commands.lua`, with lesson-number completion and command modifiers, and list it in `plugin/lsg.lua`'s description
- [x] 1.3 Add `tests/nvim/tutorial.lua`, run by the existing Neovim test task, covering each scenario of the delta spec

## 2. Book and reference pages

- [ ] 2.1 Replace each lesson's long path into the plugin's clone with `:Lsg tutorial`, on the book's front page and in lessons 01 to 08, and in lesson 09 when it is on main
- [x] 2.2 Add `:Lsg tutorial` to the Neovim Cheat Sheet and to a row of the Logseq Desktop in Neovim audit, on a new Help page for Logseq's help menu, marked Works, with its Learn it link
- [x] 2.3 Add the docs journal entry for #1200

## 3. Related issues

- [x] 3.1 Comment on #1197 that `:Lsg tutorial` is the one entry point and narrow it to `:help lsg`
- [ ] 3.2 Close #1532 with lesson 09's review step and a `mise run nvim:first-session` check when lesson 09 is on main; otherwise comment on #1532 with the steps left

## 4. Check

- [ ] 4.1 `mise run build:release`, then try `:Lsg tutorial` in `mise run nvim:try`
- [ ] 4.2 `mise run docs:check` and the Neovim tests pass
