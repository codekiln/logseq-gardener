## Why

`mise run parity:pages` ([Issue #1013](https://github.com/codekiln/logseq-gardener/issues/1013)) found that `[[` completion leaves out pages that Logseq 0.10.15's export of the encode garden has, one for each property key such as `rating::`. They are the largest group of missed pages a person would type. Logseq makes a page for every property key except its built-in keys and the keys `:property-pages/excludelist` names, unless `:property-pages/enabled?` is false. Definition and hover on a property key already lead to that page; completion does not offer it ([Issue #1024](https://github.com/codekiln/logseq-gardener/issues/1024)).

## What Changes

- The garden index lists the pages Logseq makes for property keys that no file, alias or link answers to, and the settings read `:property-pages/excludelist`.
- `[[`, `#` and `tags::` completion offer those pages, with the `detail` `property, no file yet`.
- `lsg lsp --help`, `lsg/Ref/Command Line` and `lsg/How To/Edit a Garden in Neovim` describe them.
- `mise run parity:pages` lists pages named by a block id, which codekiln decided to leave out because a UUID helps no one typing a link, and pages for flashcard properties, which only the export makes, as expected differences instead of misses.
- Publishing these pages is [Issue #1025](https://github.com/codekiln/logseq-gardener/issues/1025), a change of its own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: lists the pages Logseq makes for property keys.
- `language-server`: completion offers them.
- `parity-comparison-harness`: the completion page check counts block-id pages as an expected difference.

## Impact

- `crates/logseq-gardener-sdk`: `GardenSettings`, `GardenIndex::property_key_pages`, `CandidateKind::PropertyPage`.
- `crates/logseq-gardener-lsp`: the completion item's kind and detail.
- `scripts/parity/lsp_pages.py`.
- Docs pages and the docs journal.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
