## Why

Below today's journal, Logseq shows two task lists from the `:default-queries` that every new graph's `logseq/config.edn` holds: NOW, the tasks in progress on the journals of the last two weeks, and NEXT, the tasks to do on the journals of the coming week. A person sees what they are working on and what comes next without searching. `lsg` can't run those queries, because they are Datalog queries over blocks, so in Neovim nothing shows the two lists. [Issue #1340 · List the NOW and NEXT tasks of today's journal, as Logseq's default queries do](https://github.com/codekiln/logseq-gardener/issues/1340) asks for them.

## What Changes

- The garden index finds the blocks of Logseq 0.10.15's NOW list, tasks marked `NOW` or `DOING` on the journals from 14 days ago through today, sorted by priority, and of its NEXT list, tasks marked `NOW`, `LATER` or `TODO` on the journals of the six days after today.
- `lsg lsp` gains the command `lsg.nowAndNext`, which answers with both lists for today, or for a day the client gives.
- `\jn`, in the journal group beside `\js`, and `:Lsg now` put both lists in one quickfix list.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: adds the NOW and NEXT lists of a day.
- `language-server`: adds the `lsg.nowAndNext` command.
- `neovim-plugin`: adds the `now` subcommand of `:Lsg` and the `\jn` default key.

## Impact

- A new `crates/logseq-gardener-sdk/src/index/now_next.rs` finds the blocks.
- `crates/logseq-gardener-lsp/src/features/commands.rs` serves `lsg.nowAndNext`.
- `lua/lsg/commands.lua`, `lua/lsg/keys.lua` and `lua/lsg/init.lua` add `:Lsg now` and `\jn`.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks`, the Neovim Cheat Sheet, the How-To for editing in Neovim, `doc/lsg.txt` and book lesson 08 name the key.
