## Why

In Neovim with LazyVim, the cursor resting on a symbol highlights the other places in the buffer that name it, and `]]` and `[[` jump between them, when the language server answers `textDocument/documentHighlight`. `lsg lsp` does not offer that request, so the cursor on `[[Fruit/Pear]]` lights up nothing else in the page, even though `gr` there lists every place that names the page. [Issue #814 — Highlight the other places in a page that name the link under the cursor in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/814) scopes this change.

## What Changes

- `GardenIndex::highlights` returns the places in one document that name the page, block or property key at an offset, or the journal of a planning date there, and marks the places that give the subject its name.
- `GardenIndex::named_subject_at` returns what the offset names, without the page fallback of `subject_at`; `subject_at` uses it.
- `lsg lsp` advertises `documentHighlightProvider` and answers `textDocument/documentHighlight` with those places, as `Read` or `Write`.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the new answer.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the places in one document that name a subject.
- `language-server`: document highlights.

## Impact

- `crates/logseq-gardener-sdk/src/index/highlights.rs` is new; `references.rs` shares `in_own_alias` with it.
- `crates/logseq-gardener-lsp/src/features/highlights.rs` is new, with one line each in `dispatch.rs` and `capabilities.rs`.
- `tests/lsp_navigation.rs` checks the answer end to end.
- No new dependencies. codekiln's Neovim needs no change: LazyVim's Snacks words asks for highlights and maps `]]` and `[[` in a buffer whose server offers them.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [LSP 3.17 — Document Highlights Request](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_documentHighlight)
