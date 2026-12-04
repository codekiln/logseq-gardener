## Why

In Neovim, `gd` on the date of a `SCHEDULED:` or `DEADLINE:` line opens that day's journal since [PR #789 — go to definition on a planning date opens that day's journal](https://github.com/codekiln/logseq-gardener/pull/789), and `gr` there lists the day's references since [PR #800 — find references on a planning date lists its day's references](https://github.com/codekiln/logseq-gardener/pull/800). `K` on the same date shows nothing, while `K` on a link to that journal shows its title, how many places name it and its first lines. [Issue #804 — Hover on a planning date shows that day's journal](https://github.com/codekiln/logseq-gardener/issues/804) scopes this change.

## What Changes

- `GardenIndex::summary_at` answers a planning date with the range from `<` through `>` and the summary of its day's journal.
- `lsg lsp` answers `textDocument/hover` there with that summary, as on a link to the journal.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the new answer.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the summary at a planning date.
- `language-server`: hover on a planning date.

## Impact

- `crates/logseq-gardener-sdk/src/index/hover.rs`: `summary_at` reads the planning date at the offset with `planning_date_at`, which go to definition and find references already use.
- `tests/lsp_navigation.rs` checks the answer end to end.
- No new dependencies. codekiln's Neovim needs no change: `K` already asks for hover.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
