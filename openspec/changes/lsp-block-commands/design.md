## Context

`completion_context` in the SDK reads the cursor's line as text and reports what is being typed: a page link, a tag, a block reference, a property, an asset file or a planning date. `<` is already a trigger character, for the date after `SCHEDULED: <` and `DEADLINE: <`. Every candidate so far inserts text with the cursor at its end, and every item is plain text.

Logseq 0.10.15 opens its block commands on any `<` typed in a block ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1901-L1905)), filters them with its fuzzy search as letters follow, and writes the chosen one with [`->block`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L155-L181): `#+BEGIN_<TYPE>`, an optional word such as `latex`, an empty line and `#+END_<TYPE>`, or a code fence for `src` in a Markdown block. The cursor goes on the empty line, or after the opening backticks.

## Goals / Non-Goals

**Goals:**

- `<que` in Neovim offers `Query`, and accepting it writes the block with the cursor inside, at the right indent, with no change to codekiln's configuration.

**Non-Goals:**

- Logseq's `/` commands. Many of them insert text that the existing completions already offer, such as `[[` and `((`, and the rest need a design of their own.
- Commands a garden adds with `:commands` in `logseq/config.edn`.
- Org-mode's `Properties` command, which Logseq offers only for Org blocks.

## Decisions

### Offer the commands only where a line's text starts

Logseq offers them after any `<`, but in Neovim a menu after every `<` in prose, such as `a <b`, would get in the way, and a `#+BEGIN_` block written in the middle of a line is not a block to Logseq's parser. The context needs the `<` right after the line's indent and any `- `, and nothing but letters after the cursor on the line, so a chosen block never swallows text.

### Write each line after the first at the indent of the block's text

A block's later lines in a Logseq file start with the bullet's indent and two spaces. The context records that indent: the line's indent plus two spaces after a bullet, the line's own indent on a later line of a block. A plain text item writes that whole indent and sets `insertTextMode` to `asIs`.

A snippet item leaves the line's own indent out of its later lines and sets `insertTextMode` to `adjustIndentation`, because Neovim's `vim.snippet`, which `blink.cmp` uses, adds the line's indent to each later line of a snippet whatever the mode says. The first check in headless Neovim, with the whole indent in the snippet, wrote `\t\t  #+END_QUERY` under `\t- #+BEGIN_QUERY`.

### Put the cursor in place with a snippet when the client takes snippets

`Candidate::cursor` holds the cursor's offset in the inserted text. When the client's `completionItem.snippetSupport` is true, the item is a snippet with `$0` at that offset and the text around it escaped. Otherwise the item is plain text and the cursor ends after `#+END_<TYPE>`, which is still a correct block.

### Match the filter text against the `<`

The replaced range starts at the `<`, and a client matches `filterText` against the text in that range, so each item's filter text is the name after a `<`, such as `<Query`.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, on an unsaved page of the encode garden:

- After `- Notes` and `\t- <que`, the menu listed `Query` and `Quote` from `lsg lsp` ahead of `blink.cmp`'s own snippets. Accepting `Query` gave the lines `\t- #+BEGIN_QUERY`, `\t  ` and `\t  #+END_QUERY`, with the cursor at the end of the empty line in insert mode.
- After `- Block` and `  <sr`, accepting `Src` gave `  ```, an empty line of two spaces and `  ```, with the cursor after the opening backticks.
- The v0.0.99 release offered only `blink.cmp`'s snippets, and the line became `\t- <> ` after the same keys.
- No file was written.

On the encode garden, 50 completion requests after `\t- <que` took 0.06 ms at the median and 0.11 ms at the 95th percentile.

## Risks / Trade-offs

- [A line that starts with `<` for another reason, such as an HTML tag, shows the menu] → The menu closes as soon as a character other than a letter is typed, and `<ins>` matches no command.

## Resolved Questions

### 1 - Should the commands appear after any `<`, as in Logseq?

No. A block command written inside a line makes no block, and a menu after each `<` in prose would get in the way.

## Open Questions

None.
