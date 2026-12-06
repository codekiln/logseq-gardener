## Context

Since [PR #921 — complete Logseq's / commands, such as /Today and /Underline](https://github.com/codekiln/logseq-gardener/pull/921), `lsg lsp` answers completion after a `/` with Logseq's commands. The commands that change the block, such as `/TODO` and `/Number children`, remove the typed command and send the other changes as `additionalTextEdits`.

In Logseq 0.10.15, `/Template` sits after `Underline` and opens a search of the garden's templates ([`commands-map`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L218-L240)). A template is a block that writes `template:: name`. Choosing one runs [`insert-template!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2125-L2195), which copies the block and its children, drops the block itself when it writes `template-including-parent:: false`, leaves out the `id`, `template` and `template-including-parent` properties, and replaces the dynamic variables with [`resolve-dynamic-template!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/template.cljs#L25-L46). The blocks replace an empty block, become the first children of a block with children, and follow the block otherwise.

## Goals / Non-Goals

**Goals:**

- `/` and part of a template's name in Neovim write the blocks Logseq writes, with no change to codekiln's configuration.

**Non-Goals:**

- Dates in words, such as `<% next friday %>`, which Logseq reads with a natural-language date parser.
- Templates in the page properties before a page's first bullet.
- `:default-templates` in `logseq/config.edn`, which Logseq applies to a new journal.

## Decisions

### Offer each template as an item of its own

A completion menu has no second step in which to search the templates, so each template is one item, `Template: <name>`, at Logseq's place for `Template`. Typing part of the name, or `temp`, finds it with the fuzzy search the other commands use. Two templates with one name in different cases give one item, from the first file by path.

### Copy the template's lines and indent them for the target

The template's lines are copied as the page writes them, from its bullet's indent. A line of a left-out property is dropped; when that line holds the bullet, the block's next line that stays takes the bullet, or the bullet stays empty. The lines then take the indent of the block that holds the command, and one tab more when they go among its children, as Logseq writes nested blocks by default.

### Leave a variable the server cannot read as written

Logseq writes the text of a variable its date parser cannot read. Writing the text of `<% next friday %>` would lose the variable without the date, so the server leaves the variable for the person to replace. A day or time variable without the local time also stays as written.

### Read the templates for each request

The server finds the templates from the property lines it already indexes, and parses the block tree only of the files that hold one. On the encode garden, which holds no template, a request after `/week` with one template in an unsaved buffer took 0.25 ms at the median and 0.51 ms at the 95th percentile on a one-line page, and 3.65 ms and 4.35 ms at the end of the garden's largest page, where [PR #947 — complete Logseq's /Number children command](https://github.com/codekiln/logseq-gardener/pull/947) measured 3.00 ms at the median.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, in the encode garden on 2026-12-06, with an unsaved page holding the template `Weekly` (with an `id::` line, `<% today %>`, `<% time %>` and `<% current page %>`) and an unsaved page `Zz Draft` holding `- pears` and `\t- pips`:

- After `- pears /week` the menu listed `Template: Weekly` first.
- Accepting it left `- pears `, then `\t- Weekly review`, `\t\t- Wins on [[2026-12-06 Sun]] at 12:23`, `\t\t- Notes for [[Zz Draft]]` and `\t- pips`, still in insert mode. The `template::` and `id::` lines were gone.
- No file was written.

## Risks / Trade-offs

- [A garden that indents with spaces gets a tab for the template's nested level under a block with children] → Logseq writes tabs unless `:export/bullet-indentation` says otherwise, and the copied lines keep their own indent below that level.
- [The space before the typed command stays at the end of the block's line] → Logseq keeps it too, and Markdown ignores it.

## Resolved Questions

### 1 - Should an empty block that has children take the template's place?

No. The template's blocks go first among its children, as they do under any block with children, and the children stay where they are.

## Open Questions

None.
