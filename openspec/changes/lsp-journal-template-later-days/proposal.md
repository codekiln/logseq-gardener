## Why

Logseq 0.10.15 writes the default journal template into an empty journal of today or a later day when it shows the journal. `lsg lsp` writes it only into today's journal from `lsg.openJournal`, and the code action `Create the journal …` writes one empty bullet, so a person who plans tomorrow in Neovim copies the template by hand. [Issue #981 — Fill new journals of today and later days with the default journal template in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/981) scopes this change.

## What Changes

- `lsg.openJournal` writes the default journal template into a journal of today or a later day that has no file or holds only white space. [PR #977 — fill today's new journal with the default journal template](https://github.com/codekiln/logseq-gardener/pull/977) wrote it into today's journal only.
- The code action `Create the journal <title>`, for a journal of today or a later day, writes the template's blocks into the new file in place of `-`, with `<% current page %>` naming that journal.
- A journal of an earlier day, and a garden without the setting or whose setting names no template, behave as before.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text say which days get the template.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the journal command and the code action that creates a journal write the default journal template into a journal of today or a later day.

## Impact

- `crates/logseq-gardener-sdk/src/index/new_pages.rs`: a new journal's entry carries its date.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: which days `lsg.openJournal` fills.
- `crates/logseq-gardener-lsp/src/features/code_actions.rs`: the text the code action writes.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`page-blocks-cp` in Logseq 0.10.15's `page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L167-L175)
- [`:journal/insert-template` in Logseq 0.10.15's `events.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L723-L731)
