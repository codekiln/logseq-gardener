## Context

`lsg lsp` answers `textDocument/semanticTokens/full` with the tokens `IndexedDocument::syntax_tokens` lists: links, tags, block references, property keys, planning dates, task markers, priorities, and the text of a finished task's first line, in source order with no two overlapping. Logseq 0.10.15 parses Markdown with mldoc 1.5.7, whose [`markdown_emphasis`](https://github.com/logseq/mldoc/blob/b5a37f4adda2c9a12d810b382fac75dc0dae2b55/lib/syntax/inline.ml#L406-L427) reads both `^^text^^` and `==text==` as `Highlight`. [`md_em_parser`](https://github.com/logseq/mldoc/blob/b5a37f4adda2c9a12d810b382fac75dc0dae2b55/lib/syntax/inline.ml#L295-L372) requires a character other than white space after the opening delimiter and before the closing one. mldoc has no `v1.5.7` tag, so the links cite `b5a37f4`, the one commit between the `v1.5.6` and `v1.5.8` version commits.

The parser `lsg` uses, lsdoc, reads both forms as `Emphasis { emph: "Highlight" }` with a source span, and leaves a form inside inline code or a code block as code.

## Goals / Non-Goals

**Goals:**

- In a garden page in Neovim, `^^text^^` and `==text==` have a colour of their own, with no change to the Neovim configuration.
- A link inside a highlight keeps its link colour.

**Non-Goals:**

- Hiding the delimiters, as Logseq does. Neovim's concealing is a configuration choice, and the token marks the whole span.
- A highlight that spans lines. The server already leaves out a token that spans lines, and a highlight in Logseq rarely does.
- Org-mode highlights. The garden index reads Markdown files only.

## Decisions

### Read highlights from the parse

The reader that collects links already walks every inline node, so it records each `Highlight` node's span in the same pass. It keeps a span only when the source there opens and closes with the same `^^` or `==`, as it checks the text of a link. A separate scan of the text would repeat the parser's rules about code, escapes and white space.

### Split a highlight around the tokens inside it

A highlight may hold a link. One token for the whole highlight would overlap the link's token, and `syntax_tokens` drops a token that starts inside another. The SDK adds `Highlight` tokens for the stretches between the other tokens inside each highlight, as it adds `Text` tokens on a finished line. One helper, `gaps`, now finds those stretches for both. A highlight inside another merges into one span first.

### Send a highlight as `string`

LSP has no standard token type for highlighted text. `string` is a standard type, so Neovim links `@lsp.type.string` to `@string` and every colour scheme colours it, and in a Markdown buffer only this server sends it. A custom type such as `highlight` would have no colour until a configuration linked it. A reader who wants Logseq's yellow background links `@lsp.type.string.markdown` to `Search`; the How To page says so.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Notes.md` writes `- Eat ^^ripe [[Pear]] now^^ and ==soon==`, `- DONE ^^Pick^^ it` and ``- `^^code^^` stays``:

- The client had the legend `class`, `decorator`, `macro`, `property`, `number`, `keyword`, `enumMember`, `comment`, `string`.
- `vim.inspect_pos` drew `^^ripe` and `==soon==` with `@lsp.type.string.markdown`, and `[[Pear]]` inside the highlight with `@lsp.type.class.markdown` alone.
- `^^Pick^^` had `@lsp.type.string.markdown` and `@lsp.mod.deprecated.markdown`.
- ` and ` between the two highlights and `` `^^code^^` `` had no semantic token.
- `@lsp.type.string` linked to `@string`.

On the encode garden, 50 requests for its largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton` (523 tokens), answered in 0.45 ms at the median and 0.55 ms at the 95th percentile, against 0.41 ms and 0.48 ms before this change. The journal `2026_09_29`, which writes the most highlights of the garden, answered in 0.07 ms at the median.

## Risks / Trade-offs

- [lsdoc reads no tag inside a highlight: `^^and #red^^` holds plain text] → The highlight token covers the tag's text, so it is coloured as a highlight.
- [A colour scheme whose string colour is close to its text colour] → The How To page names the group, so a reader can link it to `Search`.

## Resolved Questions

### 1 - Does Logseq read `==text==` as well as `^^text^^`?

Yes. mldoc 1.5.7's Markdown parser reads both as `Highlight`; only its Org parser reads `^^` alone.

## Open Questions

None.
