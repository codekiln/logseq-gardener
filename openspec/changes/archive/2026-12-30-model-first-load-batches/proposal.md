## Why

The Logseq 0.10.15 app spells a page that no file holds by how it first loads the garden, in batches of 100 files, and `lsg` followed Logseq's export, which saves one file at a time. Checked in the app, a garden where two files in one batch spell a page differently shows the later file's spelling, so completion, the `{{namespace}}` hover, advanced queries and the publisher showed a spelling the app doesn't ([Issue #2038 · Logseq's first load spells a page without a file by 100-file batches](https://github.com/codekiln/logseq-gardener/issues/2038)). `.claude/rules/logseq-parity.md` asks `lsg` to follow the app when the app and the export disagree.

## What Changes

- `lsg` lists the files the Logseq app reads on its first load and gives each its batch. Of the files that refer to a page without a file, the one in the earliest batch spells it, and within that batch the last one read.
- The language server's index, completion, the `{{namespace}}` hover, advanced queries, the publisher's reference-only pages and its generated namespace pages use that rule.
- `mise run parity:pages` and `mise run parity:logseq-export` build Logseq's export from the database the app makes on its first load, so they measure what the app shows.
- Logseq's read order puts files whose path holds `.edn` or `custom.css` with the built-in files, as `filter-files` does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: pages that only references create, and namespace parents of titles, take the spelling of the app's first load.
- `reference-only-pages`: a reference-only page takes the spelling of the app's first load.
- `published-namespace-hierarchy`: a generated namespace page takes the spelling of the app's first load.
- `markdown-page-titles` and `markdown-garden-loading`: Logseq's read order puts paths holding `.edn` or `custom.css` with the built-in files.
- `parity-comparison-harness`: Logseq's export is built from the app's first load.

## Impact

- `crates/logseq-gardener-sdk/src/first_load.rs` (new), `block_ids.rs`, `garden.rs`, `reference_only.rs`, `publication.rs`, `index/written_names.rs`, `index/mod.rs`, and their tests.
- `.mise/tasks/parity/logseq-export.py` and the new `.mise/tasks/parity/logseq-export/src/lsg/first_load.cljs`.
- A page with a file, and an alias, follow the same batches in the app; [Issue #2062 · Logseq's first load spells a page with a file by 100-file batches](https://github.com/codekiln/logseq-gardener/issues/2062) tracks them.
