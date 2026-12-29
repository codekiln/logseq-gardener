## Why

A Logseq journal holds a day's notes, so a person often remembers when they wrote something before they remember where. In LazyVim with `lsg`, a search of one month's journals means typing a file glob such as `-g journals/2026_12_*` and knowing how the garden's `:journal/file-name-format` names its files. Logseq 0.10.15's search box cannot limit itself to dates either ([`cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs)), so this is a LazyVim addition. It follows the namespace search of [Issue #1434](https://github.com/codekiln/logseq-gardener/issues/1434), which lets `lsg` turn a namespace into its files and hands them to LazyVim's grep picker. The same shape fits dates: the server already knows each journal's date, whatever its file name. [Issue #1517 · Search the text of a range of journals from LazyVim](https://github.com/codekiln/logseq-gardener/issues/1517) asks for it. The design's Context compares the ways to name a range.

## What Changes

- The language server gains `lsg.journalFiles`, which answers with the journal files of a range of dates: a year such as `2026`, a month such as `2026-12`, a day, or a span such as `2026-11..2026-12`. From a journal, it answers for the journal's month, or with `up` for its year or every journal.
- `:Lsg search 2026-12` opens LazyVim's grep picker on the journals of December 2026.
- `\/` on a journal searches the journal's month, `1\/` its year and `2\/` every journal, where it said before that a journal has no namespace.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a new requirement for `lsg.journalFiles`.
- `neovim-plugin`: `:Lsg search` and `<localleader>/` search a range of journals.

## Impact

- `crates/logseq-gardener-sdk/src/journals.rs`: reading a range of dates.
- `crates/logseq-gardener-sdk/src/index/`: the journal files of a range.
- `crates/logseq-gardener-lsp/src/features/commands.rs` and `tests/lsp_journal_files.rs`: the command and its tests.
- `lua/lsg/commands.lua`, `lua/lsg/keys.lua` and `.mise/tasks/lsp/nvim-check`: the search and its check.
- `logseq-gardener-docs`: the Search audit page, the key page for `\/`, the Neovim Cheat Sheet, the lesson where a reader learns `\/`, and a journal entry.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
