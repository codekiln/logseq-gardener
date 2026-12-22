## Why

In Logseq, one click on a task's checkbox marks it `DONE`, and a second click opens it again as `TODO` or `LATER`. In Neovim with `lsg`, `\t` reaches `DONE` only from `DOING` or `NOW`, so finishing a `TODO` takes two presses and passes through `DOING`, and nothing puts a `DONE` task back to `TODO`. codekiln's garden holds about 1,100 task markers, and finishing tasks is the most common thing done to them. [Issue #1337 · Mark a task done and undone with one key, as Logseq's checkbox does](https://github.com/codekiln/logseq-gardener/issues/1337) asks for the checkbox.

## What Changes

- `lsg lsp` gains the command `lsg.toggleTaskDone`, which writes what a click on Logseq's checkbox writes: `DONE` for an open task, and `TODO` or `LATER`, as the garden's workflow says, for a `DONE` one. A block without a marker, and a `CANCELED` one, have no checkbox in Logseq, so the command refuses them with a message.
- With a range, the command marks the range's open tasks `DONE`; when every task in the range is already `DONE`, it opens them all again.
- `\d` and `:Lsg done` run the command on the block under the cursor, or on the lines of a visual selection.
- While the garden tracks time, marking a `DOING` or `NOW` task `DONE` closes its open `CLOCK:` line, as Logseq does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: adds the plan for a click on a task's checkbox, for one block and for a range.
- `language-server`: adds the `lsg.toggleTaskDone` command.
- `neovim-plugin`: adds the `done` subcommand of `:Lsg` and the `\d` default key.

## Impact

- `crates/logseq-gardener-sdk/src/index/task_markers.rs` plans the checkbox step beside the next task state.
- `crates/logseq-gardener-lsp/src/features/commands.rs` serves `lsg.toggleTaskDone`.
- `lua/lsg/commands.lua`, `lua/lsg/keys.lua` and `lua/lsg/init.lua` add `:Lsg done` and `\d`.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks`, the Neovim Cheat Sheet, the How-To for editing in Neovim and book lesson 08 name the key.
