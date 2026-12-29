## Why

In Logseq, a link in the Journals view acts as it does on a page: hovering it shows the page, and clicking it opens the page. In Neovim, the Journals view is one buffer with no file, and `lsg lsp` answered only completion there. `K` showed nothing, and the view had to keep `gd` for itself, so `gd` opened the line's journal instead of the link under the cursor. The server looked each request's document up by its file, and a buffer that shows several pages, or any buffer outside the graph's files, has none. Completion already reads an open buffer's text; hover, definition, references and highlights should read it the same way, without adding that text to the graph, as the view already promises.

## What Changes

- `lsg lsp` answers hover, go to definition, find references and document highlights in an open buffer the graph holds no file for, from the buffer's text, as completion already does. The text adds no page, link or reference to the graph.
- In such a buffer, find references in plain text answers nothing, because the buffer is no page.
- The Journals view stops mapping `gd` over LazyVim's: `gd` follows the link under the cursor, as in a page. `<CR>` still opens the line's journal or page.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a new requirement for answering a buffer the graph holds no file for.
- `neovim-plugin`: the Journals view requirement lets `K`, `gd` and `gr` act as in a page, and keeps `<CR>` for opening the line's journal or page.

## Impact

- `crates/logseq-gardener-sdk/src/index`: a way to parse a text as a document without adding it to the index, and lookups that take a document instead of a path.
- `crates/logseq-gardener-lsp/src/features`: hover, definition, references and highlights.
- `lua/lsg/journals.lua`: the view's own `gd` goes.
- The user guide: the `\ja` keymap page, the How-To and the Journals page of the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
