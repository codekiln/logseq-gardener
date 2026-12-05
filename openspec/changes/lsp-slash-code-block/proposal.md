## Why

In Logseq, `/Code block` writes an empty code fence and `/Calculator` writes an empty `calc` code block, each on a line of its own with the cursor inside. codekiln's encode garden holds code fences on many pages. In Neovim, `lsg lsp` completes Logseq's other `/` commands that write text, such as `/Query`, but leaves these two out, so a person coming from Logseq types the fence and its indented closing line by hand. [Issue #941 — Complete Logseq's /Code block and /Calculator commands in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/941) scopes this change.

## What Changes

- `textDocument/completion` after a `/` also offers `Calculator`, after `Query function`, and `Code block` last, in Logseq's order.
- A chosen command removes the typed `/…` and writes the block's lines at the block's indent, two spaces past the bullet. `Code block` puts the cursor after the opening backticks, and `Calculator` on the empty line inside.
- When text comes before the `/` on its line, the block starts on the next line. When text follows the typed command on its line, that text moves to the line after the block.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention the commands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion of `/Code block` and `/Calculator`.

## Impact

- `crates/logseq-gardener-sdk/src/index/slash_commands.rs`: the new commands and the text they write.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`commands-map` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L280-L306)
- [`handle-step :editor/input` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L502-L513)
