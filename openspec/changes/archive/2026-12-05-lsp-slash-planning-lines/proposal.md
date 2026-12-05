## Why

In Logseq, `/Scheduled` and `/Deadline` add a `SCHEDULED:` or `DEADLINE:` line to the block, with a date picker that starts on today. In Neovim, `lsg lsp` completes Logseq's other `/` commands that change the block, such as `/TODO` and `/h2`, but leaves these two out, so a person coming from Logseq types the whole planning line by hand on the right line with the right indent. [Issue #930 — Complete Logseq's /Scheduled and /Deadline commands in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/930) scopes this change.

## What Changes

- `textDocument/completion` after a `/` also offers `Deadline` and `Scheduled`, after the task markers, in Logseq's order.
- A chosen command removes the typed `/…` and writes `SCHEDULED: <…>` or `DEADLINE: <…>` with today's date after the block's first line, two spaces past the bullet. When the block already has that line, the command writes today's date in its place.
- The commands are left out on a block whose first line has no text, where Logseq refuses them.
- An item's `detail` shows the first line it writes that has text, so the planning commands show the line they write.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention the new commands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion of `/Scheduled` and `/Deadline`.

## Impact

- `crates/logseq-gardener-sdk/src/index/slash_commands.rs`: the new commands and the edit they plan.
- `crates/logseq-gardener-sdk/src/index/planning_dates.rs`: shares the written date.
- `crates/logseq-gardener-lsp/src/features/completion.rs`: the item's `detail`.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`commands-map` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L262-L269)
- [`:editor/show-date-picker` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L694-L703)
- [`set-block-timestamp!` in Logseq 0.10.15's `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L924-L939)
- [`add-timestamp` and `remove-timestamp` in Logseq 0.10.15's `text.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/text.cljs#L35-L59)
