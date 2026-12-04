## Why

In Neovim, `gd` on the date of a `SCHEDULED:` or `DEADLINE:` line opens that day's journal since [PR #789 — go to definition on a planning date opens that day's journal](https://github.com/codekiln/logseq-gardener/pull/789), and `gr` in that journal lists the tasks planned for the day since [PR #794 — list a day's scheduled and deadline tasks from its journal](https://github.com/codekiln/logseq-gardener/pull/794). `gr` on the date itself still lists the references of the page the task is on, because a planning date is not a link. [Issue #799 — Find references on a planning date lists the references of its day](https://github.com/codekiln/logseq-gardener/issues/799) scopes this change.

## What Changes

- On a planning date, the subject of find references is the journal of its day, as it is on a link to that journal.
- `lsg lsp` answers `textDocument/references` there with the links to that journal and every planning date of the day, the one under the cursor included.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the new answer.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the subject of find references at a planning date.
- `language-server`: find references on a planning date.

## Impact

- `crates/logseq-gardener-sdk/src/index/references.rs`: `subject_at` reads the planning date at the offset with `planning_date_at`, which go to definition already uses.
- `tests/lsp_navigation.rs` checks the answer end to end.
- No new dependencies. codekiln's Neovim needs no change: `gr` already asks for references.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
