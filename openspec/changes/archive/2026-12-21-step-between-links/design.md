## Context

`ar` and `ir` find the link under the cursor by asking the server for `textDocument/documentHighlight` and taking the shortest range that holds the cursor (`lua/lsg/link.lua`). That request answers for one position, so it cannot list every link in a buffer. Stepping between links needs that list, and the list has to agree with what `ar` selects.

## Goals / Non-Goals

**Goals:**

- One key steps forward and one steps back, from normal or visual mode, and each lands with the whole link selected.
- The links visited are the links `ar` selects, each visible link once.
- Predictable behavior at the first and last link and in a buffer with no link.

**Non-Goals:**

- Opening, following or editing the link. Moving never changes the buffer or opens a page; `gd`, `<localleader>l` and the operators stay as they are.
- Taking over heading navigation or the namespace navigation in #1374.

## Decisions

### Keys: `]r` and `[r`

The issue suggests obsidian.nvim's `]l` and `[l`. Neovim 0.11 and later map `]l` and `[l` to `:lnext` and `:lprevious` by default, and LazyVim keeps them, so lsg would take away the location list. `]r` and `[r` are unmapped in Neovim 0.12.6, LazyVim and every LazyVim extra (checked in LazyVim's source). `r` is the letter of `ir` and `ar`, so the mnemonic is "next reference", and `]r` then `var` reads as one family. LazyVim's `]]` and `[[` step between places that name the same thing (Snacks words), which is a different action, so lsg leaves them alone.

The keys are buffer-local in a Logseq graph buffer, set in normal and visual mode, configurable as `keys.link_next` and `keys.link_previous`, and named "Next Logseq link" and "Previous Logseq link" for which-key. A count steps that many links.

### Which links

The visited links are the links a reader sees: a page reference `[[Page]]`, a tag `#tag` or `#[[Page]]`, a block reference `((id))`, a page that a property value names, the reference inside `{{embed …}}`, and the reference inside `[label]([[Page]])` or `[label](((id)))`. A nested reference such as `[[Fruit [[Apple]]]]` is visited once, at the outer link; `ar` on `Apple` still selects `[[Apple]]`.

A block's own `id::` value, a property key and a planning date are not visited. `ar` selects them because a person may want to copy them, but they are not links on the page in Logseq, and visiting them would stop on every property line.

### The list comes from the server

A new `workspace/executeCommand` command, `lsg.links`, takes the document URI and returns the range of each link in document order. It uses the same reference occurrences that answer `documentHighlight`, so links in code blocks and inline code are already left out. Finding links with Lua patterns would duplicate the parser and disagree with `ar` on code and nesting.

### Selection and stepping

Landing on a link selects it in characterwise visual mode, exactly as `var` does, through the same selection code. In visual mode, `]r` starts from the start of the selection, so pressing it again moves to the following link with no Escape. In normal mode it starts from the cursor. Next is the first link that starts after the starting column; previous is the last link that starts before it.

At the last link, `]r` follows `'wrapscan'`, as `n` does: it wraps to the first link and says so, or with `'nowrapscan'` it stays and says there is no next link. `[r` behaves the same at the first link. In a buffer with no link, both keys say that the buffer has no Logseq link and leave the mode and selection as they were.

## Risks / Trade-offs

- [Each step asks the server and waits] → The plugin asks once per key press with the same timeout `ar` uses; the list for one page is small.
- [A learner may expect `]r` to leave normal mode alone] → The issue asks to land with the link selected; Escape returns to normal mode with the cursor on the link, and the book lesson says so.
