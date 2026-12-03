## Why

Logseq schedules a task with a line such as `SCHEDULED: <2026-12-04 Fri>` under the block, written by its date picker. In Neovim, `lsg lsp` offers nothing after `SCHEDULED: <`, so the date and its weekday are typed by hand, and a weekday that does not match the date goes unnoticed. [Issue #778 — Complete the date after SCHEDULED: < and DEADLINE: < in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/778) scopes this change.

## What Changes

- Completion reads the date after `SCHEDULED: <` and `DEADLINE: <` at the start of a line that is not a bullet.
- The candidates are today, tomorrow and the 12 days after them, each written `yyyy-MM-dd EEE` with the closing `>`. Typed text keeps the days whose date or weekday starts with it; `tom`, `tod` and `yes` keep that day; a typed `yyyy-MM-dd` offers that date with its weekday.
- A time or a repeater after the weekday stays when a date is picked.
- The server adds `<` to its completion trigger characters.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the completion context and candidates for a planning date.
- `language-server`: the trigger character `<` and the items for a planning date.

## Impact

- `crates/logseq-gardener-sdk/src/index/planning_dates.rs` holds the candidates; `completion.rs` reads the context.
- `crates/logseq-gardener-lsp/src/features/completion.rs` adds the trigger and the item kind.
- `tests/lsp_completion.rs` checks the items, a typed date and a kept time.
- No new dependencies. codekiln's Neovim needs no change: `blink.cmp` asks the server on its trigger characters.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
