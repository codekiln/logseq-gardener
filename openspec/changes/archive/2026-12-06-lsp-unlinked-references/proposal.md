## Why

Logseq lists, under every page, the blocks on other pages that write the page's name as plain text. A writer uses that list to find notes that should link the page. The published site already shows it, but in Neovim a writer has only `grep`, which ignores aliases and Logseq's word boundaries. The server holds every page in memory and knows each page's title and aliases, so it can answer the question with Logseq's rules in under 100 ms on codekiln's largest garden. A command fits better than find references, which Logseq keeps for linked places. The design's Context compares the options. [Issue #991 — List a page's unlinked references from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/991) scopes this change.

## What Changes

- `lsg lsp` lists a new command, `lsg.unlinkedReferences`. Given a page's URI, it answers with the location of the first mention in each block of another page or journal that writes the page's title or an alias as plain text.
- A mention follows the published site's boundary rule: no letter, digit, `#` or `[[` before the name, and no letter or digit after it. Text inside a `:LOGBOOK:` drawer does not count, and the page's own blocks are left out, as in Logseq.
- `lsg/How To/Edit a Garden in Neovim` adds a `:LsgUnlinked` command that puts the list in the quickfix list, and `mise run lsp:nvim-check` runs it.
- `lsg/Ref/Command Line` and the `lsg lsp` help text describe the command.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a command lists a page's unlinked references, and the Neovim guide shows them in the quickfix list.

## Impact

- `crates/logseq-gardener-sdk/src/index/unlinked.rs`: `GardenIndex::unlinked_references` finds the mentions. `references::is_mention` becomes visible to the index so both use one boundary rule.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: the new command.
- `.mise/tasks/lsp/nvim-check`, the Neovim guide, the command line reference and `src/help.rs`.
- No new dependencies. codekiln's dotfiles get `:LsgUnlinked` in a separate change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [`get-page-unlinked-references` in Logseq 0.10.15's `frontend/db/model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1325-L1350)
