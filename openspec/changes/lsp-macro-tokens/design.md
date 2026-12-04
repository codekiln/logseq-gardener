## Context

`lsg lsp` answers `textDocument/semanticTokens/full` with the tokens `IndexedDocument::syntax_tokens` lists: links, tags, block references, property keys, planning dates, task markers, priorities, highlights, and the text of a finished task's first line, in source order with no two overlapping. An embed is one `Page` or `Block` token from `{{` to `}}`. No other macro has a token.

Logseq 0.10.15 parses Markdown with mldoc 1.5.7, whose [`macro`](https://github.com/logseq/mldoc/blob/b5a37f4adda2c9a12d810b382fac75dc0dae2b55/lib/syntax/inline.ml#L977-L1020) reads `{{name arguments}}` and `{{{name arguments}}}` on one line as a macro, with the name running from the braces to the first space, `(` or `}`. mldoc has no `v1.5.7` tag, so the link cites `b5a37f4`, the one commit between the `v1.5.6` and `v1.5.8` version commits. The parser `lsg` uses, lsdoc, reads the same forms as `Inline::Macro` with a name, its arguments and a source span, and leaves a macro inside inline code or a code block as code.

## Goals / Non-Goals

**Goals:**

- In a garden page in Neovim, a macro's `{{name` and `}}` have a colour of their own, with no change to the Neovim configuration.
- The page or block inside `{{embed …}}` keeps its link colour.

**Non-Goals:**

- Colouring a macro's arguments. A query's arguments are Logseq's query language, and a page link inside them is no link to `lsg lsp`.
- Showing what a macro renders, such as the result of a query. References on a `{{query …}}` already list its matches.

## Decisions

### Read macros from the parse

The reader that collects links already walks every inline node, so it records each `Macro` node's delimiters in the same pass. It keeps them only when the source at the node's span starts with `{{` or `{{{` followed by the node's name and ends with as many closing braces, as it checks the text of a link.

### Mark the braces and name, and leave the arguments

One token over the whole macro would colour a long query in one colour and hide the page link inside an embed. Tokens on `{{name` and `}}` show where a macro starts and ends, and the arguments keep whatever tokens they have. An embed's `Page` or `Block` token now covers only the link between the braces, from the first `[[` or `((` to the last `]]` or `))`, so it no longer overlaps `{{embed`. Definition, references and rename still use the occurrence's whole range.

### Send a macro as `function`

A macro calls something that Logseq renders in its place, and `function` is a standard type, so Neovim links `@lsp.type.function` to `@function` and every colour scheme colours it. The type `macro` would fit the name, but it already marks block references, and a second meaning would give `{{query` the colour of `((uuid))`.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Notes.md` writes `- Today {{query (task TODO)}} and more`, `- {{embed [[Pear]]}}`, ``- {{{renderer :todo}}} `{{video x}}` `` and `- DONE {{cloze ripe}}`:

- The client had the legend `class`, `decorator`, `macro`, `property`, `number`, `keyword`, `enumMember`, `comment`, `string`, `function`.
- `vim.inspect_pos` drew `{{query`, its `}}`, `{{embed`, its `}}` and `{{{renderer` with `@lsp.type.function.markdown`, and `[[Pear]]` inside the embed with `@lsp.type.class.markdown`.
- The query's arguments and the macro inside inline code had no semantic token.
- `{{cloze` on the finished task had `@lsp.type.function.markdown` and `@lsp.mod.deprecated.markdown`.
- `@lsp.type.function` linked to `Function`.

On the encode garden, 50 requests for its largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton`, which writes 846 `{{youtube-timestamp …}}` macros, answered in 0.95 ms at the median and 1.13 ms at the 95th percentile with 2,219 tokens. The installed v0.0.83 release answered the same page in 0.44 ms and 0.55 ms with 518 tokens.

## Risks / Trade-offs

- [A page of many timestamp macros gets several times the tokens it had] → The request still answers in about a millisecond on the largest page of the encode garden.
- [A colour scheme whose function colour is loud] → The How To page names the group, so a reader can link `@lsp.type.function.markdown` to another group.

## Resolved Questions

### 1 - Does Logseq read three braces as a macro too?

Yes. mldoc's `macro` tries `{{{` before `{{`, and lsdoc gives the node a span from the first brace to the last.

## Open Questions

None.
