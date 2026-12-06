## Why

A Logseq garden can name a template in `logseq/config.edn` with `:default-templates {:journals "Daily"}`, and Logseq writes that template's blocks into today's journal when it creates the journal. In Neovim, `:LsgJournal` opens today's journal empty, so a person coming from Logseq copies the template by hand each morning, or types `/Template` since [PR #972 — insert a template with Logseq's /Template command](https://github.com/codekiln/logseq-gardener/pull/972). [Issue #976 — Fill a new journal with the default journal template in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/976) scopes this change.

## What Changes

- `lsg.openJournal` on today, when today's journal has no file or holds only white space, asks the client with `workspace/applyEdit` to write the default journal template's blocks into the journal, before it asks the client to show the journal.
- The blocks are the ones `/Template` writes, with `<% current page %>` naming the journal. The answer names the template in a new `template` field, `null` when none was written.
- Another day's journal, a journal with text, and a garden without the setting or whose setting names no template get no edit.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text describe the template.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the journal command writes the default journal template into today's new journal.

## Impact

- `crates/logseq-gardener-sdk/src/garden_settings.rs`: reading `:default-templates {:journals …}`.
- `crates/logseq-gardener-sdk/src/index/templates.rs`: the lines the journal template writes.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: the edit `lsg.openJournal` sends.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`get-default-journal-template` in Logseq 0.10.15's `state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L427-L431)
- [`create-today-journal!` in Logseq 0.10.15's `page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L825-L851)
- [`:journal/insert-template` in Logseq 0.10.15's `events.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L723-L731)
- [`get-template-by-name` in Logseq 0.10.15's `model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1445-L1458)
