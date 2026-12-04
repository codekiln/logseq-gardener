## Context

`lsg lsp` answers `textDocument/semanticTokens/full` with the tokens `IndexedDocument::syntax_tokens` lists: links, tags, block references, property keys, planning dates, task markers, priorities, highlights, macro delimiters, hidden property lines, and the text of a finished task's first line, in source order with no two overlapping. The opening and closing lines of a block such as `#+BEGIN_QUERY` … `#+END_QUERY` have no token, and Tree-sitter's Markdown grammar reads them as a paragraph.

Logseq 0.10.15 parses Markdown with mldoc, whose [`block_parse`](https://github.com/logseq/mldoc/blob/b5a37f4/lib/syntax/block0.ml#L79-L141) opens a block on a line that starts with `#+begin_` in any case, takes the name up to the first space and the rest of the line as options, and closes the block at the first line whose trimmed text starts with `#+end_` and the name. mldoc has no `v1.5.7` tag, so the link cites `b5a37f4`, the one commit between the `v1.5.6` and `v1.5.8` version commits. Logseq [draws each block in place of those lines](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L3251-L3307): a query's results, an admonition box for `NOTE`, `TIP`, `IMPORTANT`, `CAUTION`, `WARNING` and `PINNED`, a `<pre>` for `EXAMPLE`, a `<blockquote>` for `QUOTE`, and a `<div>` named after any other block.

lsdoc, the parser `lsg` uses, gives each such block as `Src`, `Example`, `Quote`, `Export`, `CommentBlock` or `Custom`, with a span from `#+BEGIN_` to the end of the closing line. It gives a Markdown quote, `> text`, as `Quote` too, and reads a `#+BEGIN_NOTE` that is never closed as the tag `#+BEGIN_NOTE`.

## Goals / Non-Goals

**Goals:**

- In a garden page in Neovim, `#+BEGIN_NAME` and `#+END_NAME` have a colour of their own, with no change to the Neovim configuration.

**Non-Goals:**

- Colouring the lines inside a block, such as the Datalog of a query or the code of a `SRC` block.
- Showing what a block renders. References on a `#+BEGIN_QUERY` block already list its matches.

## Decisions

### Read the delimiters from the parse

The reader that collects links already walks every block, so it records each block's delimiters in the same pass. It keeps a block only when the source at the block's span starts with `#+BEGIN_` in any case after spaces and tabs, which leaves out a Markdown quote. A block that follows property lines, as a query under `query-table:: false` does, has a span that starts at the line's indent. The opening token runs from `#+` to the first white space after the name, and the closing token from `#+` on the span's last line to the first white space after its name. The options after the opening name, such as `python` in `#+BEGIN_SRC python`, and any text after the closing name keep whatever tokens they have.

### Send a delimiter as `keyword`

`keyword` is a standard type, so Neovim links `@lsp.type.keyword` to `@keyword` and every colour scheme colours it, and it already marks task markers, which are also words Logseq reads as structure. Sharing the type keeps the legend as it is, so a client that cached the legend needs nothing new. The `comment` type would dim the lines, as Logseq hides them, but the delimiters are the only mark in the text of where a block starts and ends.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Notes.md` holds a nested `#+BEGIN_QUERY` block, a `#+BEGIN_SRC python` block, a `#+begin_note` block, `- TODO Pick` and a query under `query-table:: false`:

- `vim.inspect_pos` drew `#+BEGIN_QUERY`, `#+END_QUERY`, `#+BEGIN_SRC`, `#+END_SRC`, `#+begin_note`, `#+end_note` and both delimiters of the query after the property line with `@lsp.type.keyword.markdown`, as it drew `TODO`.
- `[[Pear]]` inside the query kept `@lsp.type.class.markdown`, `query-table:: false` kept `@lsp.type.comment.markdown`, and `python` and `x = 1` had no semantic token.
- `@lsp.type.keyword` linked to `@keyword`.
- The installed v0.0.83 drew nothing on `#+BEGIN_QUERY`.

The encode garden writes one such block, the query on `GitP/A`, which now answers with 8 tokens in place of 6. Its largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton`, holds none: 50 requests took 1.01 ms at the median and 1.07 ms at the 95th percentile with 2,214 tokens, against 0.97 ms and 1.04 ms for the v0.0.89 release.

## Risks / Trade-offs

- [A task marker and a block delimiter share one colour] → They sit in different places, at the start of a block's first line and on a line of their own, and a configuration can tell them apart only through the token's text.

## Resolved Questions

### 1 - Does a closing line need the same case as the opening line?

No. lsdoc closes `#+BEGIN_Note` at `#+END_NOTE`, and the token takes the closing line as written.

### 2 - What does an unclosed block get?

No block delimiter token. lsdoc reads `#+BEGIN_NOTE` with no closing line as a tag, and the tag keeps its `decorator` token.

## Open Questions

None.
