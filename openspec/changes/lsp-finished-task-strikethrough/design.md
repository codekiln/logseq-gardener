## Context

`lsg lsp` answers `textDocument/semanticTokens/full` with a token for each link, tag, block reference, property key, planning date, task marker and priority of a page, which `IndexedDocument::syntax_tokens` lists in source order with no two tokens overlapping. Logseq 0.10.15 gives a block's title element the lower-cased marker as its class in `build-block-title` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1930-L1969)). The element holds the marker, the priority and the first line's text, and [`common.css`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L216-L220) draws `.done`, `.canceled` and `.cancelled` with a line through the text at 0.6 opacity.

## Goals / Non-Goals

**Goals:**

- In a garden page, the first line of a `DONE`, `CANCELED` or `CANCELLED` block is struck through, with no change to the Neovim configuration.

**Non-Goals:**

- Striking through the lines below a finished task's first line, such as its `SCHEDULED:` line or its nested blocks. Logseq strikes through only the title element.
- Matching Logseq's 0.6 opacity exactly. Neovim has no opacity for text.

## Decisions

### The `deprecated` modifier draws the line

LSP lists `deprecated` among the standard token modifiers, and Neovim links `@lsp.mod.deprecated` to `DiagnosticDeprecated`, which draws text struck through. A token keeps its own type and gains the modifier, so a link on a finished line keeps its link colour, as it does in Logseq.

### `comment` tokens cover the text between the other tokens

A modifier only applies to a token, and plain text has none. The SDK adds a `Text` token for each stretch between the other tokens of a finished line, which the server sends as `comment`. Neovim links `@lsp.type.comment` to `Comment`, which colour schemes draw faded, close to Logseq's opacity. The stretches include the spaces between words, so the line runs unbroken, and stop at the line's last character that is not white space.

### Mark the line after leaving out overlapping tokens

`syntax_tokens` drops a token that starts inside the one before it, then marks the finished lines in one pass over the sorted tokens. The `Text` tokens then fill gaps between tokens that are sent, and none overlaps another.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and the catppuccin colour scheme, and a release build of this branch, on a scratch garden where `pages/Notes.md` writes `- DONE [#A] Pick [[Pear]] and #fruit` with a `SCHEDULED:` line below it, `- CANCELED Wash` and `- TODO Eat [[Pear]]`:

- The client had the legend `class`, `decorator`, `macro`, `property`, `number`, `keyword`, `enumMember`, `comment` and the modifier `deprecated`.
- `vim.inspect_pos` drew `DONE`, `[#A]`, `Pick`, `[[Pear]]`, `#fruit` and `Wash` with `@lsp.mod.deprecated.markdown` beside their type's group, and `Pick` and `Wash` with `@lsp.type.comment.markdown`. `@lsp.mod.deprecated` linked to `DiagnosticDeprecated`, which the colour scheme draws struck through.
- The date, `TODO` and `Eat` had no modifier.

The dotfiles need no change.

On the encode garden, 50 requests for the largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton` (523 tokens), answered in 0.41 ms at the median and 0.48 ms at the 95th percentile. 50 requests for `VSCode/Proj/24t3/LearnVSCode`, whose 52 finished tasks are the most of any page, answered in 0.13 ms at the median and 0.18 ms at the 95th percentile.

## Risks / Trade-offs

- [A colour scheme that leaves `DiagnosticDeprecated` without a strikethrough] → The How To page names `@lsp.mod.deprecated`, so a reader can link it to a group that has one.
- [Neovim's `vim.lsp.semantic_tokens.get_at_pos` counts a token's end column as inside it] → It reports the `comment` before `[#A]` at the `[`; the drawn highlight starts at the right column.

## Resolved Questions

### 1 - Which markers count as finished?

`DONE`, `CANCELED` and `CANCELLED`. Logseq's stylesheet strikes through `.done`, `.canceled` and `.cancelled`, and the class is the lower-cased marker.

## Open Questions

None.
