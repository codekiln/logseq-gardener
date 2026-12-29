## Context

`lsg lsp` keeps a `GardenIndex` of the graph's files, and an open buffer of one of those files replaces the file's text in the index. Hover, definition, references and highlights each looked the request's document up in the index by its path, so a buffer with no file of the graph got no answer. Completion already worked there, because it reads the open buffer's text directly. The Journals view (`lua/lsg/journals.lua`), added in [PR #1754](https://github.com/codekiln/logseq-gardener/pull/1754), is such a buffer, named `lsg://journals<root>`. Because `gd` found nothing there, the view mapped `gd` to its own "open this line's journal" again after LazyVim's LSP keys arrived.

## Goals / Non-Goals

**Goals:**

- Answer hover, definition, references and highlights in every open buffer the index holds no document for, not only in the Journals view.
- Keep the view's text out of the graph, as completion and the view's requirement already do.

**Non-Goals:**

- Count the Journals view's edits as edits of each journal before `:w`, so references elsewhere see unsaved text. That needs the view to map its lines back to files inside the server; the view already saves each journal through its own buffer.

## Decisions

- **Parse the buffer when it changes, and keep it out of the index.** `GardenIndex::detached` builds an `IndexedDocument` from a path and a text with the same parse `insert` uses, and `insert` now calls it. The server keeps one for each open buffer the index holds no document for, parses it again when the buffer changes or the settings reload, and drops it when the buffer closes. Adding the buffer to the index under a made-up path was the alternative; it would make the view's copy of each journal a second page with the same blocks and links, which the view's requirement forbids.
- **Lookups take a document.** Each path-based lookup used by these requests (`summary_at`, `definition_at`, `planning_date_definition`, `namespace_at`, `named_subject_at`, `highlights`, `query_matches`) gets an `_in` form that takes an `&IndexedDocument`, and the path form calls it. Requests read the indexed document of a file of the graph, or else the kept parse of the buffer.
- **Plain text belongs to no page.** In a garden file, references in plain text list the references of the file's page. A detached document has no page, so the server answers with `named_subject_in` and returns null in plain text.
- **The view gives `gd` back to LazyVim.** `<CR>` keeps opening the line's journal or page; `gd` now follows the link, as on any page, following [LazyVim's conventions](https://www.lazyvim.org/keymaps#lsp).

## Risks / Trade-offs

- [Each change to the view parses all of it again, and the view grows as more journals load] → This is the same work the index does on each change to a page buffer. Requests, which come as the cursor moves, read the kept parse.
- [A query in the view leaves out its own block by the view's path and offset, which match no file] → The query's block can list itself. Queries in the view are rare, and `gr` on a query still lists the right matches otherwise.
