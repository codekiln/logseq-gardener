## Why

A person who reads their journals in Logseq walks from day to day with `g n` and `g p`, and jumps to tomorrow with `g t` ([config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L460-L467)). Neovim already does this with `lsg.openJournal` ([Issue #986 · Open the next or previous day's journal from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/986)), but the live view has no key for it, so a Logseq habit fails in the browser ([Issue #2491 · Go to the next or previous journal with g n and g p, and to tomorrow with g t, in the live view](https://github.com/codekiln/logseq-gardener/issues/2491)). The view also can't show a journal that has no file yet, which is most of the days a person walks to.

## What Changes

- In the live view, `g n` opens the journal of the day after the journal on screen, `g p` the day before, and `g t` tomorrow's journal. On a page that is not a journal, `g n` and `g p` count from today.
- While following is on, Neovim opens the same journal through `lsg.openJournal`, which writes the journal template into a new journal of today or a later day, as the command does from Neovim.
- A journal with no file opens too: the view draws it as an empty journal page until the person saves it in Neovim.
- The keys do nothing in a garden that turns journals off.
- The view's palette and the site search's commands list the keys beside `g j`. The published site keeps its keys.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: the journal keys, and a journal with no file drawn as an empty page.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: a `POST /_lsg/live/journal` route, the main loop's journal step, and the site thread's empty journal page.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: `lsg.openJournal`'s date and opening logic, shared with the view.
- `crates/logseq-gardener-sdk/src/site/`: render the empty page of a journal with no file, and find a page with no file by its title; the shell and search list the keys in the live view.
- `crates/logseq-gardener-lsp/src/features/live/live.js`: the keys and the palette's entries.
- The live view's How-To and the audit's journals page.
