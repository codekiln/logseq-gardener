## Why

Reading back through a week of journals is a daily habit in Logseq: `g n` and `g p` open the day after or before the journal on screen, and a day with no journal still opens. In Neovim, `:LsgJournal` counts every day from today, so stepping through journals means typing each date. The server already knows each journal's date from its file name, so it can count from the journal on screen the way Logseq does, and any editor gets the same steps. [Issue #986 — Open the next or previous day's journal from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/986) scopes this change.

## What Changes

- `lsg.openJournal` takes `next` and `previous` with the URI of the document on screen, and opens the day after or before that document's journal. A journal with no file counts by the date in its file name. A page that is not a journal, or no document, counts from today.
- `lsg/How To/Edit a Garden in Neovim` adds `]j` and `[j` to its `:LsgJournal` configuration, and `mise run lsp:nvim-check` steps through journals with them.
- `lsg/Ref/Command Line` and the `lsg lsp` help text describe the new words.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the journal command names the day after or before a document's journal, and the Neovim guide steps through journals with `]j` and `[j`.

## Impact

- `crates/logseq-gardener-sdk/src/index/definition.rs`: the index reads the date of a journal path.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: `lsg.openJournal` reads `next` and `previous`.
- `.mise/tasks/lsp/nvim-check`, the Neovim guide, the command line reference and `src/help.rs`.
- No new dependencies. codekiln's dotfiles get the same keys in a separate change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`go-to-next-journal!` in Logseq 0.10.15's `handler/journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/journal.cljs#L34-L46)
- [`:go/next-journal` in Logseq 0.10.15's shortcut `config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L463-L467)
