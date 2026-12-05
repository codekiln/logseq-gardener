## Why

Logseq 0.10.15 lists block commands after `<`: `<query` writes an empty `#+BEGIN_QUERY` … `#+END_QUERY` block with the cursor inside, `<src` writes a code fence, and `<quote`, `<note`, `<warning` and the rest write their own blocks. In Neovim nothing appears after `<`, so each block is typed by hand, its `#+END_` line included. [Issue #916 — Complete Logseq's < block commands, such as <query and <src, in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/916) scopes this change.

## What Changes

- `textDocument/completion` after a `<` that starts the text of a line, after its indent and any `- `, offers Logseq's block commands, filtered by the letters typed after the `<` as Logseq's search filters them.
- A chosen command replaces the `<` and the typed letters with the block: `#+BEGIN_<TYPE>`, an empty line and `#+END_<TYPE>`, or a code fence for `Src`, with each line after the first at the indent of the block's text.
- A client that takes snippets gets the cursor on the empty line, or after the opening backticks of a code fence, where Logseq puts it. Other clients get the block as plain text.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention block commands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion of block commands after `<`.

## Impact

- `crates/logseq-gardener-sdk/src/index/completion.rs`: `CompletionKind::BlockCommand`, read by `completion_context`, and `Candidate::cursor`.
- `crates/logseq-gardener-sdk/src/index/block_commands.rs`: the commands and the blocks they write.
- `crates/logseq-gardener-lsp/src/features/completion.rs`: snippet items when the client takes snippets.
- No new dependencies, and no change in codekiln's Neovim configuration: `<` is already a trigger character.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`block-commands-map` and `->block` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L155-L216)
- [The `<` trigger in Logseq 0.10.15's `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1901-L1905)
- [`fuzzy-search` in Logseq 0.10.15's `search.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L79-L89)
