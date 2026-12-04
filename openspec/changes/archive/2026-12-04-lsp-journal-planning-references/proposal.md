## Why

In Neovim, `gr` on a journal lists the links to that day and nothing else. A task with `SCHEDULED: <2026-12-04 Fri>` or `DEADLINE: <2026-12-04 Fri>` names the day as clearly as `[[Dec 4th, 2026]]` does, and [PR #789 — go to definition on a planning date opens that day's journal](https://github.com/codekiln/logseq-gardener/pull/789) already leads from the date to the journal. Logseq lists these tasks on today's journal under "SCHEDULED AND DEADLINE". [Issue #793 — Find references on a journal lists the tasks scheduled or due that day](https://github.com/codekiln/logseq-gardener/issues/793) scopes this change.

## What Changes

- The index keeps the planning dates of each document with their dates.
- The references of a journal, with a file or without one, include each planning date of the journal's day, from `<` through `>`.
- `lsg lsp` answers `textDocument/references` on a journal, or on a link to one, with those ranges among the links.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the new answer.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the planning dates of a journal's day among its references.
- `language-server`: find references on a journal.

## Impact

- `crates/logseq-gardener-sdk/src/index/planning_dates.rs` reads every dated planning date of a text; `mod.rs` keeps them on each indexed document; `references.rs` adds those of a journal's day.
- The hover of a journal link counts the planning dates in its reference count, since it reads the same references.
- `tests/lsp_navigation.rs` checks the answer end to end.
- No new dependencies. codekiln's Neovim needs no change: `gr` already asks for references.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
