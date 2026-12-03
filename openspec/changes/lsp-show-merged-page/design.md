## Context

A rename in `lsg lsp` whose new name is the title of another page answers with one `WorkspaceEdit`: text edits that rewrite the references and add the renamed page's blocks to the other page, and a `DeleteFile` operation for the renamed page's file. Neovim applies the edit, deletes the file and closes its buffer, and the window then shows the buffer that was open before.

Logseq shows the page that received the blocks. [`merge-pages!` in `src/main/frontend/handler/page.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L568) ends with `route-handler/redirect!` to the page that has the new name. In Logseq a rename starts from the page's own title, so the person is looking at the renamed page when it goes away.

The server already asks the editor to show a document: `lsg.openJournal` sends `window/showDocument` with `takeFocus`.

## Goals / Non-Goals

**Goals:**

- After a merge started in the renamed page, the window shows the page that received the blocks.
- A merge started from a link in another page leaves that page in the window.

**Non-Goals:**

- Place the cursor on the first block that arrived. Logseq opens the page at its top.
- Show a page after a rename that merges nothing. Neovim keeps the buffer under its new file name.

## Decisions

### The server sends `window/showDocument` after the editor has applied the edit

The answer to `textDocument/rename` is the edit alone, and the server learns that the editor applied it from what the editor sends next. The server remembers the merge it answered with: the file the edit deletes and the file that receives the blocks. It sends `window/showDocument` when the deleted file no longer exists and the editor either closes that file's document with `textDocument/didClose` or reports the file as deleted, through `workspace/didChangeWatchedFiles` or the server's own watcher. Neovim deletes the file and then closes the buffer, so `didClose` is the message that arrives. An editor that closes the document first is covered by the report of the deleted file.

A request sent together with the answer would reach Neovim before it has applied the edit, and Neovim would then close the buffer and show another one afterwards.

### Only a merge asked for from the renamed page's document shows a page

The server remembers a merge only when the rename request names the document whose file the edit deletes. A rename from a link in `pages/Recipes.md` merges the same two pages and leaves `pages/Recipes.md` in the window, since the person was reading that page.

### The server remembers one merge for 60 seconds

Each rename request replaces the remembered merge, and a rename that merges nothing clears it. A merge that the editor never applied is dropped 60 seconds after the answer, so a file deleted by hand later shows no page. Neovim applies the edit within milliseconds; the time allows for an editor that asks the person before it applies an edit.

### `lsg.openJournal` and the merge share one function

`commands::show_document` checks `window.showDocument.support` and sends the request for a path of the garden. An editor without that support gets no request, as for `lsg.openJournal`.

## Risks / Trade-offs

- [The editor applies the edit and never closes the document or reports the deleted file] → The server shows nothing, which is today's behaviour.
- [The other page's buffer holds the unsaved blocks when it is shown] → The how-to already says to run `:wall` after a merge.

## Resolved Questions

### 1 - Which message tells the server that the editor applied the merge?

`textDocument/didClose` for the renamed page's document, or the report of its deleted file, whichever arrives while the file no longer exists.

### 2 - Does a merge asked for from another page show the merged page?

It leaves the window as it is.

### 3 - What does Neovim show with codekiln's configuration?

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build, `vim.lsp.buf.rename("fruitcake")` in `pages/Fruit.md` of the rename fixture garden, with `pages/Recipes.md` as the buffer open before it, deleted the file 68 ms later, and the window showed `pages/Fruitcake.md` with the unsaved blocks by the next check 5 ms after that. With `lsg` v0.0.64 the window showed `pages/Recipes.md`. The same merge started from the tag `#Fruit/Apple` in `pages/Recipes.md` left `pages/Recipes.md` in the window. The dotfiles need no change.

## Open Questions

None.
