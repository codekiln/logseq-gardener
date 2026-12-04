## Context

Each `IndexedDocument` already lists its occurrences (links, tags, embeds, block references, property keys, property value names and block ids) and its planning dates, with their source ranges, for find references and document highlights. Neovim asks a server for `textDocument/semanticTokens/full` when it offers `semanticTokensProvider`, and draws each token with the highlight group `@lsp.type.<type>.<filetype>` above Tree-sitter's colours ([`:help lsp-semantic-highlight`](https://neovim.io/doc/user/lsp.html#lsp-semantic-highlight)). `lsg lsp` offers no tokens, and Tree-sitter's Markdown grammar colours none of the Logseq syntax except `[[Page]]`, which it reads as a Markdown link label.

## Goals / Non-Goals

**Goals:**

- In a garden page, links, tags, block references, embeds, `id::` values, property keys and planning dates get colours from the colour scheme in use, with no change to the Neovim configuration.

**Non-Goals:**

- Task markers such as `TODO` and `DONE`, and priorities such as `[#A]`. They are a candidate for a later change.
- A different colour for a link to a page without a file. Logseq shows both alike.
- `range` and `delta` requests. A whole page answers in well under a millisecond.

## Decisions

### Standard token types

The legend uses `class` for a page, `decorator` for a tag, `macro` for a block, `property` for a property key and `number` for a planning date. Neovim links each `@lsp.type.<type>` group of a standard type to a Tree-sitter group that colour schemes define, such as `@type` or `@attribute`, so the tokens have colours without configuration. Token types of our own, such as `pageReference`, would get no colour until each reader linked their groups. The names are borrowed for their colours, not their meaning; the How To page lists which group colours which syntax and how to relink one.

A tag gets a type of its own, apart from page links, because Logseq draws tags apart from links.

### One token per occurrence, without overlaps

`syntax_tokens` maps each occurrence and planning date to a kind and sorts them. The protocol does not allow overlapping tokens, so a token that starts inside the one before it is left out; the index keeps no link inside a macro, so in practice nothing is left out. A token that spans lines is left out by the server, since Neovim does not announce `multilineTokenSupport`.

### No modifiers

The `declaration` modifier could mark a page's own `alias::` names, as document highlights do. Neovim draws a modifier with a separate group that most colour schemes leave without a colour, so it would change nothing a reader sees.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Notes.md` writes `type:: note`, `[[Pear]] and #fruit and ((id))` and `SCHEDULED: <2026-12-04 Fri>`:

- The client had the legend `class`, `decorator`, `macro`, `property`, `number`.
- `vim.lsp.semantic_tokens.get_at_pos` gave `property` on `type`, `class` on `[[Pear]]`, `decorator` on `#fruit`, `macro` on the reference and `number` on the date, and nothing in plain text. `vim.inspect_pos` drew them with `@lsp.type.<type>.markdown`, each in its own colour of the colour scheme.
- After a script wrote `#new [[Quince]]` into a block, the new tag and link had their tokens two seconds later.

The dotfiles need no change.

On the encode garden, 50 requests for the largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton` (284 KB, 517 tokens), answered in 0.18 ms at the median and 0.41 ms at the 95th percentile.

## Risks / Trade-offs

- [The tokens take the place of Tree-sitter's colour for `[[Page]]`] → A reader who prefers Tree-sitter's colour can link `@lsp.type.class.markdown` to `@markup.link.label`.

## Resolved Questions

### 1 - Should a tag share the type of a page link?

No. Logseq draws a tag apart from a link, and a separate type lets a colour scheme do the same.

## Open Questions

None.
