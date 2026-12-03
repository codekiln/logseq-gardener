## Context

`lsg lsp` answers `textDocument/inlayHint` with the first line of the referenced block after each block reference and block embed. The answer reads the index, which holds the text of every open buffer and of every file, so a request always gets the current text. The stale hint comes from the client: it asks for a document's hints when that document changes, and a change to another document starts no request.

These facts shape the design:

- The Language Server Protocol has the request [`workspace/inlayHint/refresh`](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#workspace_inlayHint_refresh), which a server sends when its hints changed for a reason the client cannot see. It carries no parameters and covers every document.
- Neovim 0.12 announces `workspace.inlayHint.refreshSupport`. Its handler, `vim.lsp.inlay_hint.on_refresh`, fetches the hints of each buffer of the client that a window shows and that has inlay hints on.
- The server already runs code after every change to the index: `diagnostics::refresh` publishes the diagnostics that changed after an edit of an open buffer, after a closed buffer and after a file changed on disk.
- The encode garden holds 172 files with a block reference. The 20 files with the most hold 266 references.

## Goals / Non-Goals

**Goals:**

- Show the referenced block's current text after a block reference in Neovim, without an edit of the page that shows it.
- Send the request only when a hint changed, so typing costs the editor no extra requests.

**Non-Goals:**

- Fetch the hints of a hidden buffer when Neovim shows it again. Neovim fetches hints for the buffers that windows show at the time of the request.

## Decisions

### The server compares hints after each change to the index

The server keeps, for each open document, the hints the index gave for the whole document after the last change. After the next change it reads the hints of each open document again and compares them with the kept ones. A difference in any document sends one `workspace/inlayHint/refresh`.

The comparison reads only open documents, so its cost grows with the open documents and their block references and stays the same as the garden grows.

### The document the client just changed sends no request

A client fetches the hints of a document after it changes that document. After `textDocument/didOpen` and `textDocument/didChange` the server compares every open document and leaves the changed document out of the decision to send. A change on disk and a closed buffer leave no document out: an open buffer keeps its text through both, so the client fetches nothing by itself.

### One request covers every document

The request has no parameters, and the client decides which documents to fetch. The server sends one request for one change to the index, whatever the number of documents whose hints changed.

### A client without refresh support gets no request

The server reads `workspace.inlayHint.refreshSupport` from the `initialize` request. Without it the server keeps the hints and sends nothing, as the protocol asks.

## Risks / Trade-offs

- [The comparison runs on every edit] → With a release build on the encode garden and its 20 pages with the most block references open, an edit of another open page took 4.3 ms at the median and 4.7 ms at the 95th percentile until the server answered the next request. Without the comparison the same edit took 0.4 ms. The epic's target is 100 ms.
- [An edit of a referenced block's first line sends a request for each keystroke] → Neovim then asks for the hints of its visible buffers, and a whole-page request takes 1.2 ms on the garden's page with the most references.

## Resolved Questions

### 1 - Should the server send the request after every change to the index?

No. Neovim answers each request with one `textDocument/inlayHint` request for every visible buffer, so a request for each keystroke would double the messages of ordinary typing. The comparison costs the server a few milliseconds and keeps the editor quiet.

### 2 - Does codekiln's Neovim need a change in the dotfiles?

No. Neovim 0.12 announces refresh support and handles the request in its runtime.

## Open Questions

None.
