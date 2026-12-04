## Why

In Neovim, a task's `:LOGBOOK:` drawer looks like the text of the block: `:LOGBOOK:`, each `CLOCK:` line and `:END:` have the same colour as the words above them, so a task that ran many times shows more clock lines than content. Logseq shows a drawer folded and at half opacity, and hides a logbook whole unless time tracking is on and the block has a `SCHEDULED:` or `DEADLINE:` date. [Issue #869 — Dim Logseq drawers such as :LOGBOOK: in Neovim](https://github.com/codekiln/logseq-gardener/issues/869) scopes this change.

## What Changes

- The SDK records the span of each drawer the parser reads, from its `:NAME:` line through `:END:`.
- `IndexedDocument::syntax_tokens` adds one `Drawer` token for each line of a drawer, in place of the tokens inside that line.
- `lsg lsp` sends each `Drawer` token as a `comment`, the type a hidden property line already has, so the legend stays as it is.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the colour.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: drawer lines among the syntax tokens.
- `language-server`: drawer lines in the semantic tokens.

## Impact

- `crates/logseq-gardener-sdk/src/index/occurrences.rs` and `mod.rs` keep each document's drawers.
- `crates/logseq-gardener-sdk/src/index/tokens.rs` gets a `Drawer` kind.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` maps that kind to `comment`.
- No new dependencies. codekiln's Neovim needs no change to see the colour.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [Drawer rendering in Logseq 0.10.15's `markup-element-cp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L3189-L3210)
- [The editor's `drawer/remove-logbook` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2206)
- [LSP 3.17 — Semantic Tokens](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_semanticTokens)
