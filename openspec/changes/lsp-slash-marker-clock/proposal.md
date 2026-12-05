## Why

In Logseq, a task started with `/DOING` or `/NOW` gets an open `CLOCK:` line in its `:LOGBOOK:` drawer, and `/DONE` closes that line with the time the task ran. `lsg lsp` changes the marker for these `/` commands and writes no `CLOCK:` line, so a task started with `/DOING` in Neovim records no time, and `lsg.cycleTask` later finds no open line to close. [Issue #950 — Clock in and out when a / command changes a task marker in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/950) scopes this change.

## What Changes

- While the garden tracks time, a `/` task marker command also edits the block's logbook by Logseq's rules: `/DOING` or `/NOW` on a block without a marker, `/DOING` on a `TODO` block and `/NOW` on a `LATER` block write an open `CLOCK:` line; `/DONE` on a `DOING` or `NOW` block, `/TODO` on a `DOING` block and `/LATER` on a `NOW` block close the open line.
- `lsg.cycleTask` reads the same rules, which give the same steps it takes today.
- With a client that takes snippets, the cursor stays on the block's first line when the logbook goes after it.
- The item's `detail` names the marker, not the logbook, when the command writes the logbook in its own place.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention the clock.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the `/` task marker commands record time in the block's logbook.

## Impact

- `crates/logseq-gardener-sdk/src/index/logbook.rs`: Logseq's rules for when a marker change starts or stops the clock.
- `crates/logseq-gardener-sdk/src/index/slash_commands.rs`: the logbook edit beside the marker edit, and the cursor.
- `crates/logseq-gardener-sdk/src/index/task_markers.rs`: `lsg.cycleTask` reads the shared rules.
- `crates/logseq-gardener-lsp/src/features/completion.rs`: the item's `detail`.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`with-marker-time` in Logseq 0.10.15's `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256-L284)
- [`clock-in` and `clock-out` in Logseq 0.10.15's `clock.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/clock.cljs#L69-L100)
