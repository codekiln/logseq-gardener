## Context

`lsg lsp` answers `textDocument/semanticTokens/full` with the tokens `IndexedDocument::syntax_tokens` lists: links, tags, block references, property keys, planning dates, task markers, priorities, highlights, macro delimiters, block delimiters, hidden property lines, and the text of a finished task's first line, in source order with no two overlapping. A drawer such as `:LOGBOOK:` … `:END:` has no token of its own, and Tree-sitter's Markdown grammar reads its lines as a paragraph.

Logseq 0.10.15 [draws each drawer](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L3189-L3210) as a foldable `:NAME:` title, folded by default, at `opacity-50`, and a logbook as a table of its `CLOCK:` lines. It draws a logbook only while time tracking is on and, unless `:logbook/settings` sets `:enabled-in-all-blocks`, only in a block with a `SCHEDULED:` or `DEADLINE:` date. Its editor [removes the logbook](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2206) from the text it puts in the edit box, so a person editing a block in Logseq never sees the drawer's lines.

lsdoc, the parser `lsg` uses, gives a drawer as `Drawer` with its lower-cased name and a span from the `:NAME:` line through the end of the `:END:` line. A `:PROPERTIES:` drawer whose every line is a `:key: value` property is `Properties` instead, which this change leaves alone. A `:NAME:` line with no `:END:` after it is no drawer.

## Goals / Non-Goals

**Goals:**

- In a garden page in Neovim, every line of a drawer has the colour scheme's comment colour, with no change to the Neovim configuration.

**Non-Goals:**

- Folding a drawer. Folding ranges come from blocks, and a drawer sits inside its block's fold.
- Telling a drawer Logseq shows apart from a logbook Logseq hides. Both are dimmed.

## Decisions

### Read the drawers from the parse

The reader that collects links already walks every block, so it records each drawer's span in the same pass. Semantic tokens cannot span lines unless the client says it can show them, so `syntax_tokens` splits a drawer into one token per line, from the line's first character that is not white space to its last, and skips a blank line. A drawer line takes the place of the tokens inside it, as a hidden property line does, so a link inside a drawer is dimmed with the rest of the line.

### Send a drawer line as `comment`

`comment` is a standard type, so Neovim links `@lsp.type.comment` to `@comment` and every colour scheme dims it, which is the nearest a colour scheme comes to Logseq's half opacity. It already marks hidden property lines and the text of a finished task, so the legend stays as it is.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Notes.md` holds `- TODO Pick [[Pear]]` with a `SCHEDULED:` date and a `:LOGBOOK:` drawer holding one finished `CLOCK:` line, then `- Wash [[Pear]]` with a nested block holding a `:notes:` drawer around `see [[Pear]]`:

- `vim.inspect_pos` drew `:LOGBOOK:`, the `CLOCK:` line, `:END:`, `:notes:`, `see [[Pear]]` and the nested `:END:` with `@lsp.type.comment.markdown`, which links to `Comment`.
- `TODO` kept `@lsp.type.keyword.markdown`, and both `[[Pear]]` links outside the drawers kept `@lsp.type.class.markdown`.
- The installed v0.0.83 drew nothing on any line of either drawer, `[[Pear]]` inside the drawer included.

On the encode garden, `Person/codekiln/GitHub/alits`, the largest page with a logbook, holds 14 logbooks and now answers with 280 tokens in place of 238. 50 requests took 0.15 ms at the median and 0.17 ms at the 95th percentile, against 0.14 ms and 0.17 ms for the v0.0.90 release. The largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton`, holds no drawer: 1.01 ms at the median and 1.08 ms at the 95th percentile with 2,214 tokens, against 0.99 ms and 1.21 ms for v0.0.90.

## Risks / Trade-offs

- [A link inside a drawer is dimmed with its line] → The parser reads a drawer's text as opaque and finds no link there, so the link had no colour before this change either.

## Resolved Questions

### 1 - Does a logbook Logseq hides get a different token from one Logseq shows?

No. Both are dimmed. A logbook Logseq hides still holds the time Logseq adds up beside the task, and dimming keeps the lines readable for a person who edits them by hand.

## Open Questions

None.
