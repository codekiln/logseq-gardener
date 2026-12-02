## Context

The index already knows, for every page link, tag, page embed and page name in a property value, whether a file answers to the name, and `GardenIndex::new_page_path` gives the file Logseq would create for a name without one. Go to definition uses that path to open a new buffer. Rename already sends a workspace edit with file operations, for an editor that lists them in `workspace.workspaceEdit.resourceOperations`.

These facts shape the design:

- Logseq reads no page from an empty file: [Issue #468 — Read no page from an empty page file, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/468). The index holds no document for an empty file or an empty buffer.
- Logseq saves an empty block as a line that holds `-`.
- The Language Server Protocol's [`CreateFile`](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#resourceChanges) operation takes `overwrite` and `ignoreIfExists`. Neovim 0.12 empties a file that exists when the operation carries neither. With `ignoreIfExists` it writes nothing to disk and adds a buffer for the file: [`create_file` in `runtime/lua/vim/lsp/util.lua`, Neovim 0.12](https://github.com/neovim/neovim/blob/release-0.12/runtime/lua/vim/lsp/util.lua).
- Neovim applies a text edit to a file that is not open by loading a buffer for it and leaving the buffer unsaved.

## Goals / Non-Goals

**Goals:**

- Create the file of a linked page from the page that holds the link, with the path Logseq would create and text Logseq reads a page from.
- Leave every file that already holds text as it is.

**Non-Goals:**

- Extract a block and its children to a new page. The epic lists it as the next code action.
- Fill a new journal from the template that `:default-templates` names in `logseq/config.edn`.

## Decisions

### The index lists the pages, and the server builds the edit

`GardenIndex::new_pages` takes a document and a range and gives each page without a file that the range names: the name, the path and whether it is a journal. A page link, tag, page embed or page name in a property value counts when it touches the range, also at the range's ends, so a cursor right after `]]` finds the link, as go to definition does. A page named several times, also in different letter case, is listed once under the name written first. The server turns each entry into a code action.

### The action carries its edit

Each action holds a `WorkspaceEdit` with two `documentChanges`: a `create` of the file and a text edit that inserts `-` at the start of the file, with a null version. The editor applies the edit when the person chooses the action, and the server writes no file. A `codeAction/resolve` step would save work only when building the edit is slow, and building it takes two short structures.

### The create operation carries `ignoreIfExists`

With `ignoreIfExists`, no editor empties a file that appeared after the server answered. In Neovim the file then reaches the disk when the person writes the new buffer, as the buffers a rename changes do.

### A path that holds text gets no action

The index skips a page when it holds a document at the path Logseq would create. That covers a file whose `title::` gives it another name. The server also skips a page when a file with text is at that path on disk and the index has not read it, such as a symlink or a file another program wrote a moment ago. An empty file and an empty unsaved buffer keep the action, and the edit writes the bullet into them.

### The kind is `refactor`

A link to a page without a file is normal in Logseq and gets no diagnostic, so `quickfix` would describe it as a problem. The next code action, extracting a block to a page, is `refactor.extract`, and both then answer a request for `refactor` actions. The server answers a request whose `only` list leaves out `refactor` with no action.

### An editor that cannot create files gets no action

The server offers the action only to an editor that lists `create` in `workspace.workspaceEdit.resourceOperations`. Go to definition still opens the new buffer in any editor.

## Risks / Trade-offs

- [The person chooses the action and never writes the new buffer, so no file appears] → The how-to says to run `:wall`, as it does for rename and for a block id written in another file. Neovim asks about the unsaved buffer on exit.
- [A selection over a long page names many pages without a file and the menu grows long] → Each action names its page, and the encode garden's largest pages gave at most 51 actions for the whole page.

## Resolved Questions

### 1 - What does the new file hold?

One empty bullet, `-`. Logseq reads no page from an empty file, and `-` is what Logseq saves for an empty block.

### 2 - Does the action open the new file?

No. The cursor stays on the page that holds the link. Go to definition opens the file.

### 3 - How long does the request take on the encode garden?

With a release build on the encode garden's 10,722 pages and journals, 300 requests with the cursor on random page links took 0.04 ms at the median and 0.07 ms at the 95th percentile. A request for the whole of each of the 20 largest pages took at most 3.0 ms. The epic's target is 100 ms.

## Open Questions

None.
