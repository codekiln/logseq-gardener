## Why

In Logseq, a task marked `TODO`, `DOING`, `LATER` or `NOW` shows a switch beside its marker. A click on it swaps `TODO` and `DOING`, or `LATER` and `NOW`, so a task started by mistake, or put aside for later, goes back in one click. In Neovim with `lsg`, `\t` moves `TODO` to `DOING`, but nothing moves `DOING` back: the only way back is `\t` twice more, through `DONE` and no marker, and then once again to `TODO`. [Issue #1497 · Put a started task back to TODO or LATER, as Logseq's marker switch does](https://github.com/codekiln/logseq-gardener/issues/1497) asks for the switch.

## What Changes

- `lsg lsp` gains the command `lsg.switchTask`, which writes what a click on Logseq's marker switch writes: `DOING` for `TODO`, `TODO` for `DOING`, `NOW` for `LATER` and `LATER` for `NOW`. Any other block has no switch in Logseq, so the command refuses it with a message.
- With a range, the command puts the range's started tasks back; when no task in the range is started, it starts them all.
- `\T` and `:Lsg switch` run the command on the block under the cursor, or on the lines of a visual selection.
- While the garden tracks time, starting a task opens a `CLOCK:` line and putting it back closes that line, as Logseq does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: adds the plan for a click on a task's marker switch, for one block and for a range.
- `language-server`: adds the `lsg.switchTask` command.
- `neovim-plugin`: adds the `switch` subcommand of `:Lsg` and the `\T` default key.

## Impact

- `crates/logseq-gardener-sdk/src/index/task_markers.rs` plans the switch step beside the checkbox step.
- `crates/logseq-gardener-lsp/src/features/commands.rs` serves `lsg.switchTask`.
- `lua/lsg/commands.lua`, `lua/lsg/keys.lua` and `lua/lsg/init.lua` add `:Lsg switch` and `\T`. The plugin's option test, which moved today's journal to `\T`, moves it to `\J`.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks`, the Neovim Cheat Sheet, the How-To for editing in Neovim and book lesson 08 name the key.
