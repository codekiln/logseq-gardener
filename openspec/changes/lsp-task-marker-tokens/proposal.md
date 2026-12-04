## Why

In a garden page in Neovim, a task marker such as `TODO` or `DONE` and a priority such as `[#A]` look like the rest of the block's text. Logseq draws both apart from the text, so a reader there sees at a glance which blocks are tasks and which matter most. [Issue #824 — Colour task markers and priorities in Neovim with semantic tokens from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/824) scopes this change.

## What Changes

- `IndexedDocument::syntax_tokens` also returns the task marker and the priority of each block's first line.
- `lsg lsp` adds `keyword` and `enumMember` to its semantic token legend and marks each task marker as `keyword` and each priority as `enumMember`.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the new tokens.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: task markers and priorities among the syntax tokens.
- `language-server`: semantic tokens.

## Impact

- `crates/logseq-gardener-sdk/src/index/tokens.rs` reads each block's first line with the helpers that set a task state and a priority.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` gets two more legend entries.
- `tests/lsp_semantic_tokens.rs` checks the new tokens end to end.
- No new dependencies. codekiln's Neovim needs no change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [`marker-switch` and `priority-cp` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1861-L1910)
- [LSP 3.17 — Semantic Tokens](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_semanticTokens)
