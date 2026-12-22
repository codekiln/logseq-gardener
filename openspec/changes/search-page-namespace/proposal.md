## Why

codekiln asked on 2026-12-21 for "some way to easily search within a Logseq namespace" from LazyVim ([Issue #1434](https://github.com/codekiln/logseq-gardener/issues/1434)). A namespace such as `tuicr` groups a topic's pages, and a reader often wants a word in that topic alone. Logseq 0.10.15's search cannot be limited to a namespace, so this is a LazyVim addition. Today the reader can grep with a file glob, but must know how Logseq turns page names into file names, and the glob still misses the namespace's own page and pages whose file name differs from their title. Only `lsg` knows which files belong to a namespace, so `lsg` should hand the exact list to LazyVim's grep picker. The design's Context compares the options weighed.

## What Changes

- `lsg lsp` gains `lsg.namespaceFiles`, which answers with the files of a page and of every page under it, from a page name or a document.
- `\/` and `:Lsg search` open the snacks.nvim grep picker on those files, for the current page or for a page named with completion. Without snacks.nvim, the search goes to the quickfix list.
- The Neovim Cheat Sheet lists the key, and a new Search page of the Logseq Desktop in Neovim audit records it as a LazyVim addition.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the `lsg.namespaceFiles` command.
- `neovim-plugin`: adds the `\/` key and the `:Lsg search` subcommand.

## Impact

- `crates/logseq-gardener-lsp/src/features/commands.rs` and `crates/logseq-gardener-sdk/src/index/` for the command.
- `lua/lsg/commands.lua`, `lua/lsg/keys.lua`, `lua/lsg/init.lua` and the `:Lsg` command's completion.
- No new dependency: snacks.nvim is already in LazyVim, and the plugin works without it.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
