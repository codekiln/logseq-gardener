## Why

When today's journal has no file, or an empty one, Logseq 0.10.15 creates it with the template that `:default-templates {:journals "…"}` names, and its Journals view shows the journal ready to write in. The Journals view in Neovim (`\ja`, `:Lsg journals`) shows such a journal as one empty `-`, and `:w` saves only what the person typed, without the template. `\jj` already opens today's journal with the template, so the two ways to reach today's journal disagree. [Issue #2085 · Give today's journal its template in the Journals view, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2085) tracks the gap.

## What Changes

- `lsg.recentJournals` sends a `template` for today's journal when it has no file or only white space and the setting names a template: the template's name and the text `/Template` writes for it, from the same code `lsg.openJournal` uses.
- The Journals view shows that text as today's lines, and `:w` saves it to today's file, with any edits made to it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds a requirement that `lsg.recentJournals` sends today's journal template.
- `neovim-plugin`: the Journals view shows today's template and saves it on `:w`.

## Impact

- `crates/logseq-gardener-sdk/src/index/templates.rs`: one check, shared by `lsg.openJournal` and `lsg.recentJournals`, of whether a journal gets the template.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: `recent_journals` and `write_journal_template`.
- `lua/lsg/journals.lua`: drawing and saving the view.
- The Journals page of the Logseq Desktop in Neovim audit, and the book lesson on the Journals view.

## References

- [`create-today-journal!` in Logseq 0.10.15's `page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L823-L850)
- [`:journal/insert-template` in `events.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L723-L731)
