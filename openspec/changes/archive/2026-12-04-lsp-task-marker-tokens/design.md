## Context

`lsg lsp` answers `textDocument/semanticTokens/full` with a token for each link, tag, block reference, property key and planning date of a page, which `IndexedDocument::syntax_tokens` lists. The SDK already reads a block's task marker and priority where Logseq's parser reads them: `title_of` finds the first line's text after the bullet and a heading's `#` marks, `marker_of` reads one of the ten markers Logseq knows, and the priority follows the marker, as `set_priority` writes it. Logseq 0.10.15 draws the marker with `marker-switch` and the priority with `priority-cp` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1861-L1910)), from the block's `:block/marker` and `:block/priority`, which its parser takes from the start of the first line only.

## Goals / Non-Goals

**Goals:**

- In a garden page, each block's task marker and priority get colours from the colour scheme in use, with no change to the Neovim configuration.

**Non-Goals:**

- A colour for `DONE` and `CANCELED` apart from the other markers, as Logseq strikes the text of a finished task through. A token modifier could carry it; colour schemes give modifiers no colour by default.
- `[#A]` in the middle of a block's text. Logseq's parser reads no priority there.

## Decisions

### `keyword` for a marker, `enumMember` for a priority

Neovim links `@lsp.type.keyword` to `@keyword` and `@lsp.type.enumMember` to `@constant`, which colour schemes define, so both tokens have colours without configuration and look apart from the five types already in the legend. The two types go at the end of the legend, so the indexes of the five types already there stay the same.

### Reuse the SDK's reading of a first line

`syntax_tokens` reads the first line of each block with `title_at`, `marker_of` and `priority_of`, the helpers that plan "Toggle TODO" and "Set priority". A token then marks the same marker and priority that those edits read and write, and a block whose first line is a property, a code fence or a quote gets none.

### Start from the bullets the index keeps

Each `IndexedDocument` keeps the start of every bullet's line, so `syntax_tokens` reads each first line from there without parsing the page again. A first version built a block tree with `block_tree` on each request and took 3.28 ms at the median on the largest page of the encode garden; reading from the kept bullets took 0.44 ms.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Notes.md` writes `- TODO [#A] Pick [[Pear]]`, `- ## DONE Wash`, `- [#C] Dry` and `- Pick TODO now`:

- The client had the legend `class`, `decorator`, `macro`, `property`, `number`, `keyword`, `enumMember`.
- `vim.lsp.semantic_tokens.get_at_pos` gave `keyword` on `TODO` and `DONE` and `enumMember` on `[#A]` and `[#C]`, and nothing on `Pick` or on the `TODO` in the middle of the last block. `vim.inspect_pos` drew them with `@lsp.type.keyword.markdown` and `@lsp.type.enumMember.markdown`, which the colour scheme draws in two colours of their own.

The dotfiles need no change.

On the encode garden, 50 requests for the largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton` (284 KB, 518 tokens), answered in 0.44 ms at the median and 0.51 ms at the 95th percentile. 50 requests for `Person/Kasper Zutterman/GitHub/Second-Brain`, whose 188 tasks are the most of any page, answered in 0.21 ms at the median and 0.24 ms at the 95th percentile.

## Risks / Trade-offs

- [A colour scheme that gives `@keyword` and `@constant` the same colour] → The How To page names the two groups, so a reader can relink one.

## Resolved Questions

### 1 - Should a priority in the middle of a block get a token?

No. Logseq reads a block's priority only after its marker at the start of the first line, and `[#A]` elsewhere renders as text.

## Open Questions

None.
