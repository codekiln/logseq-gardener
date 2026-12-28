## Why

Logseq shows a "SCHEDULED AND DEADLINE" list on today's journal: every block not yet done that is scheduled or due from today through the next seven days, plus repeating tasks whose date has passed. A person sees the week ahead without searching for it. In Neovim with `lsg`, `gr` in a journal lists only that day's dates, finished tasks included, so nothing shows the coming days. [Issue #1339 · List the tasks scheduled or due in the coming days, as Logseq's list on today's journal does](https://github.com/codekiln/logseq-gardener/issues/1339) asks for the list.

## What Changes

- The garden index finds the blocks that Logseq 0.10.15 puts in the list: each block with a `SCHEDULED: <…>` or `DEADLINE: <…>` date from today through `:scheduled/future-days` days ahead, seven by default, whose marker is not `DONE`, `CANCELED` or `CANCELLED`. A block with a repeater keeps its place after its date passes.
- `lsg lsp` gains the command `lsg.scheduledDeadlines`, which answers with those blocks for today, or for a day the client gives.
- `\js`, in the journal group beside `\jj`, `\jt` and `\jy`, and `:Lsg scheduled` put the list in the quickfix list.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: adds the list of blocks scheduled or due in the coming days, and reads `:scheduled/future-days`.
- `language-server`: adds the `lsg.scheduledDeadlines` command.
- `neovim-plugin`: adds the `scheduled` subcommand of `:Lsg` and the `\js` default key.

## Impact

- `crates/logseq-gardener-sdk/src/index/planning_dates.rs` finds the blocks; `crates/logseq-gardener-sdk/src/garden_settings.rs` reads `:scheduled/future-days`.
- `crates/logseq-gardener-lsp/src/features/commands.rs` serves `lsg.scheduledDeadlines`.
- `lua/lsg/commands.lua`, `lua/lsg/keys.lua` and `lua/lsg/init.lua` add `:Lsg scheduled` and `\js`.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks`, the Neovim Cheat Sheet, the How-To for editing in Neovim and book lesson 08 name the key.
