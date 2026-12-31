## Context

The live view draws a page from a Neovim buffer and sends each browser edit back as one `workspace/applyEdit`, which Neovim records as one undo step ([Issue #2242](https://github.com/codekiln/logseq-gardener/issues/2242)). The browser has no undo beyond the block editor's text field, which knows nothing of the outline keys or of text typed in Neovim. LSP has no request that asks an editor to undo.

Two places could hold the history:

- **The browser** could remember each edit it sent and send the reverse. It would miss every change typed in Neovim, and its reverse edit would be a new change in Neovim, so `u` in Neovim and `Mod+Z` in the browser would disagree about what comes next.
- **Neovim** already holds the page's whole history, from both sides. Asking it to undo keeps one history, which is what the issue asks for. The cost is a request of `lsg`'s own that only an editor with lsg's plugin answers.

This design takes Neovim's history.

## Goals / Non-Goals

**Goals:**

- `Mod+Z`, `Mod+Shift+Z` and `Mod+Y` in the live view undo and redo through the history of the editor that made the shown version.
- A person whose editor can't undo learns why from the browser.

**Non-Goals:**

- Reopening the block editor where it was before the undo, as Logseq's `restore-cursor!` does. Neovim's undo moves Neovim's cursor to the change, and with following on, the browser marks that block, which covers most of the need; reopening the editor waits for a person to ask.

## Decisions

### A server request `lsg/undo`, answered by the plugin

`lsg lsp` sends `lsg/undo` with `{ textDocument: { uri }, redo }` to the session behind the page version the browser names, the same session a browser edit goes to. The plugin runs `:undo` or `:redo` inside the buffer with `nvim_buf_call` and answers `{ applied }` from whether `changedtick` moved. A request, not a notification, so the server learns when there was nothing to undo and when the editor doesn't know the method.

Alternative: a `workspace/executeCommand` on the client side. LSP's client commands are only run from code lenses and code actions, so the server cannot call one.

### Settle from the next change

Neovim's answer can arrive before or after its `didChange`. The server keeps the undo as a pending request, as it keeps an edit, and settles it `landed` on the session's next change to the buffer, naming the page version that change made, so the browser can wait for the redraw. An answer of `applied: false` settles it `nothing`. An error or any other answer settles it `unsupported`. Unlike an edit, the server checks no text: an undo can change any part of the page.

### Save the block editor's text first, for redo too

Logseq's `undo!` saves the block before it undoes; `redo!` doesn't, but Logseq saves a block as the person types, so typed text has already cleared the redo history by then. The browser sends changed text before both, which gives the same result: undo takes the typing back, and redo after typing finds nothing to redo.

### Leave other text fields alone

The browser handles the keys on the document only when the focus is in the block editor or outside every text field, so a plugin's own input keeps the browser's undo.

## Risks / Trade-offs

- [Neovim joins the applied edit with the person's own typing into one undo step] → Each browser edit already arrives as one `workspace/applyEdit` outside insert mode, which Neovim records as its own step; the plugin's test checks one undo per change.
- [A person types in Neovim between the request and its change, and that change settles the undo] → The result still says `landed` and the browser redraws from the latest version, so the page shown is right.
- [Editors other than Neovim with lsg's plugin can't undo from the browser] → They answer with an error, and the browser says undo needs the plugin.
