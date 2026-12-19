## Why

codekiln wanted a quick way to start a task while editing a Logseq page in LazyVim, as Logseq's `/TODO` command gives, and searched LazyVim's keymap list for "todo" ([Issue #1223 · Make starting a task in Neovim as quick as Logseq's /TODO and Ctrl+Enter](https://github.com/codekiln/logseq-gardener/issues/1223)). The key exists, `\t`, but its description, "Next task state", has no "todo" in it, so the search misses it. People name a task by its marker, and Logseq names the action "Toggle TODO". Adding the markers to the description lets a search for "todo" or "task" find the key, with no new key to learn. The issue also sketched a key that marks a task without leaving insert mode. This change leaves that key out, because `/t` and Enter already write `TODO` while you type.

## What Changes

- The which-key description of `\t` becomes `Next task state (TODO/LATER, DOING/NOW, DONE)`.
- `mise run nvim:lazyvim-check` searches LazyVim's keymap picker for `todo` and for `task` in a Logseq page, and checks that the picker lists `\t`.
- The same check types `/todo` on one new page and `/t` on another, and checks each time that blink.cmp's menu lists `TODO` first and that accepting `TODO` writes `- TODO `.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: the description of `\t` names the task markers, and the LazyVim check finds `\t` by "todo" and "task" in LazyVim's keymap picker and completes `/todo` and `/t`.

## Impact

- `lua/lsg/keys.lua` and `tests/nvim/defaults.lua`, for the new description
- `tests/nvim/find_task.lua`, a new test, and `.mise/tasks/nvim/lazyvim-check`, which runs it
- No server change.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
