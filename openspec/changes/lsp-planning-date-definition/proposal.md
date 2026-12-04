## Why

In Neovim, `gd` on the date of a `SCHEDULED: <2026-12-04 Fri>` or `DEADLINE: <…>` line does nothing: `lsg lsp` answers go to definition only for links, tags, embeds, block references and property values. A planning date names a day as clearly as `[[Dec 4th, 2026]]` does. [Issue #788 — Go to definition on a SCHEDULED or DEADLINE date opens that day's journal](https://github.com/codekiln/logseq-gardener/issues/788) scopes this change.

## What Changes

- The index finds the planning date at an offset of a document and gives the journal of its date: the journal's file, or the file Logseq would create for it.
- `lsg lsp` answers `textDocument/definition` anywhere from `<` through `>` of a planning date with the start of that journal's file. It creates no file.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the new answer.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the journal of the planning date at an offset.
- `language-server`: go to definition on a planning date.

## Impact

- `crates/logseq-gardener-sdk/src/index/planning_dates.rs` shares one scan of planning lines between the weekday warning and the new lookup; `definition.rs` gives the journal.
- `crates/logseq-gardener-lsp/src/features/definition.rs` answers with it when no link is at the position.
- `tests/lsp_navigation.rs` checks the answer end to end.
- No new dependencies. codekiln's Neovim needs no change: `gd` and `CTRL-]` already ask for the definition.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
