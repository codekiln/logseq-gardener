## Context

`lsg lsp` answers definition, references, hover, completion, rename and diagnostics. The SDK's `outline::Outline` already reads a page's bullets with their depth, parent, heading level, `collapsed::` flag and the byte offset of each bullet; hover uses it to find where a block ends. `index::completion` already ranks page names with `search::fuzzy_score` in three groups: exact, prefix, other.

These facts shape the design:

- codekiln's LazyVim folds Markdown with Tree-sitter, which folds headings and list items but reads Logseq's tab-indented outline and its fenced code blocks poorly. Neovim 0.11 and later fold from a server with `vim.lsp.foldexpr()` and show `collapsedText` with `vim.lsp.foldtext()`.
- Neovim's `vim.lsp.foldclose(kind)` closes every range of one kind. The `lsp-types` crate offers the kinds `comment`, `imports` and `region` only.
- The encode garden holds about 9,300 pages and 525 journals.

## Goals / Non-Goals

**Goals:**

- Fold a block with its children from the server, matching Logseq's outline.
- Close the blocks Logseq shows collapsed when a page opens in Neovim.
- List a page's blocks as a symbol tree, so a symbol picker or breadcrumb shows the outline.
- Find any page or journal by a fuzzy name, aliases included, from a workspace symbol picker.

**Non-Goals:**

- Writing `collapsed:: true` back when a person closes a fold in Neovim, so Logseq opens the page the same way. It needs the server to learn about folds, which LSP does not report.

## Decisions

### The block tree comes from the outline the publisher uses

`GardenIndex::block_tree(path)` builds on `outline::Outline::from_blocks` and the parser's bullet offsets, so the server folds exactly the blocks the published site shows. A block's range ends where the next bullet at the same or a lower depth starts, with trailing blank lines dropped. A line such as `- not a block` inside a fenced code block is never a bullet to the parser, so it stays inside its block. A text scan of indentation was the alternative; it would need its own rules for code blocks, quotes and multi-line properties, which the parser already has.

### Collapsed blocks use the kind `region`

LSP has no field that tells a client to close a range when a document opens, and `lsp-types` cannot send a custom kind. The server gives the kind `region` to the ranges of blocks that write `collapsed:: true` and no kind to the rest. The Neovim setup calls `vim.lsp.foldclose("region")` when a garden page opens, which closes exactly the blocks Logseq shows collapsed. A server-specific request was the alternative; it would need Lua code in every client.

### Symbols name a block by its first line

A symbol's name is the block's first line without its dash, with a heading's `#` marks removed, and with task markers, tags and links kept as written, so the picker shows what the page shows. Hidden properties such as `id::` sit on later lines and never name a block. A block with no text is named `(empty block)` because LSP rejects an empty name. Headings get the kind `Namespace` and other blocks `String`, which keeps headings apart in pickers that color by kind.

### Page search reuses the completion ranking

`GardenIndex::search_pages(query, limit)` ranks titles and aliases with the same exact, prefix, then fuzzy grouping as page name completion, so the picker and `[[` completion order pages the same way. It offers only documents that have a file, because a workspace symbol needs a location. Namespace parents without a file and journals without a file are left out.

## Risks / Trade-offs

- [A client that ignores `region` folds nothing at open] → Folding still works by hand; only the Logseq collapsed state is lost.
- [Workspace symbol on an empty query lists many pages] → The answer stops at 100 symbols, and Neovim pickers send the query as the person types.

## Resolved Questions

### 1 - Should the server mint ids or navigate the outline first?

Navigate the outline first. It edits no files, and Neovim gains folding the day it ships. Minting block ids stays the next item of Issue #638.

## Open Questions

None.
