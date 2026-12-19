## 1. Description

- [x] 1.1 Change the which-key description of the `task` action in `lua/lsg/keys.lua` to `Next task state (TODO/LATER, DOING/NOW, DONE)`
- [x] 1.2 Update the expected description in `tests/nvim/defaults.lua`

## 2. LazyVim check

- [x] 2.1 Add `tests/nvim/find_task.lua`, which searches Snacks' keymap picker for `todo` and `task` and types `/todo` on one new page and `/t` on another
- [x] 2.2 Run it from `.mise/tasks/nvim/lazyvim-check` on a fresh copy of the fixture, and name it in the task's description
- [x] 2.3 Run `mise run nvim:lazyvim-check` and `mise run lsp:nvim-check`

## 3. Docs

- [x] 3.1 Mention the `todo` search and `/todo` in the how-to's task step
- [x] 3.2 Add a journal entry for the day
