## Context

`lsg lsp` answers `textDocument/semanticTokens/full` with the tokens `IndexedDocument::syntax_tokens` lists. Each `key:: value` line gives a `PropertyKey` token for its key and, where the value names pages or a block, `Page` or `Block` tokens for them, so an `id::` line has a key token and a block token.

Logseq 0.10.15 leaves some properties out of the block view. [`hidden-built-in-properties`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/property.cljs#L68-L79) lists the keys "that user can't edit or see", and the frontend's [`hidden-properties`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L18-L24) adds the keys of a garden's `:block-hidden-properties`. The encode garden writes hundreds of `id::` lines and hundreds of `collapsed::` lines.

## Goals / Non-Goals

**Goals:**

- In a garden page in Neovim, a line Logseq hides is dimmed, with no change to the Neovim configuration.
- Every other property line keeps its colours.

**Non-Goals:**

- Hiding the lines. Neovim's conceal works on Tree-sitter captures and extmarks, not on semantic tokens, and a hidden `id::` line still has to be editable.
- The keys Logseq hides from the view but lets a reader edit: `title::`, `filters::` and `icon::` among a page's properties, and the query table keys among a block's, in [`get-visible-ordered-properties`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L419-L464). Those carry what the reader set on purpose.
- The keys a garden adds with `:block-hidden-properties`. The index does not read that setting, and `syntax_tokens` has no garden settings; a later change can add them.
- Changing definition, references, rename or diagnostics on an `id::` line. None of them reads semantic tokens.

## Decisions

### Copy Logseq's list of hidden keys

`tokens.rs` holds the keys of `hidden-built-in-properties` as written in Logseq 0.10.15, including `id`, `collapsed`, `heading`, the `hl-*` keys of PDF highlights, and the task timestamps `todo::` through `done::`. A key matches in lower case, as the index stores it. `@built-in-extended-properties` is empty unless a plugin adds to it, so the list leaves it out.

### One token for the whole line

The token runs from the key to the end of the value, or to the end of `::` when the value is empty, and replaces the tokens inside it. A `comment` over the key alone would leave a page link or block id in its own colour, and the line would still stand out.

### Send it as `comment`

Colour schemes dim `comment`, and Neovim links `@lsp.type.comment` to `Comment`. `lsg lsp` already sends a finished task's text as `comment`, so the legend does not change. A modifier on the existing tokens would need a highlight group for it in the configuration, which the goal rules out.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Notes.md` writes `- Pick [[Pear]]` with `collapsed:: true`, `colour:: [[red]]` and an `id::` line under it, then `- DONE Wash` with `heading:: 2`:

- `vim.inspect_pos` drew the `collapsed::` key and value, the `id::` value and the `heading::` line with `@lsp.type.comment.markdown`.
- `colour` had `@lsp.type.property.markdown`, and `[[red]]` and `[[Pear]]` had `@lsp.type.class.markdown`.
- `@lsp.type.comment` linked to `Comment`.

On the encode garden, 50 requests for its largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton`, answered in 0.99 ms at the median and 1.09 ms at the 95th percentile with 2,214 tokens. v0.0.86 answered the same page in 0.95 ms with 2,219 tokens, by the loop's log.

## Risks / Trade-offs

- [A reader who wants to see block ids] → The How To page names `@lsp.type.comment.markdown`, but that group also colours a finished task's text. The ids are still in the buffer, and `gd` on one still works.
- [A colour scheme whose comment colour is hard to read] → The lines are ones Logseq never shows, so a faint colour does no harm.

## Resolved Questions

### 1 - Does Logseq hide a property line on a page's first block too?

Yes. [`get-visible-ordered-properties`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L447-L464), which lists the properties `properties-cp` draws, removes the hidden keys from a page's properties and a block's alike, so the token applies to both.

## Open Questions

None.
