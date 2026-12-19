## Why

codekiln wanted a quick way to start a task while editing a Logseq page in LazyVim, as Logseq's `/TODO` command gives, and searched LazyVim's keymap list for "todo" ([Issue #1223 · Make starting a task in Neovim as quick as Logseq's /TODO and Ctrl+Enter](https://github.com/codekiln/logseq-gardener/issues/1223)). The key exists, `\t`, but its description, "Next task state", has no "todo" in it, so the search misses it. People name a task by its marker, and Logseq names the action "Toggle TODO". Adding the markers to the description lets a search for "todo" or "task" find the key, with no new key to learn. A new insert-mode key, the issue's other sketch, waits until a check shows it is needed.

## What Changes

- The which-key description of `\t` becomes `Next task state (TODO, DOING, DONE)`.
- `mise run nvim:lazyvim-check` searches LazyVim's keymap picker for `todo` and for `task` in a Logseq page, and fails unless the picker lists `\t`.
- The same check types `- /todo` into a page and fails unless blink.cmp's menu lists `TODO` first and accepting it writes `- TODO `.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: the description of `\t` names the task markers, and the LazyVim check finds `\t` by "todo" and "task" in LazyVim's keymap picker and completes `/todo`.

## Impact

- `lua/lsg/keys.lua`, `tests/nvim/defaults.lua`, `tests/nvim/lazyvim.lua` or a new test file run by `.mise/tasks/nvim/lazyvim-check`
- No server change.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
