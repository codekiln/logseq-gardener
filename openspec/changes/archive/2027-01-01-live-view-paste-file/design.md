## Decisions in brief

The browser posts each pasted or dropped file's bytes to a new token-checked route, `POST /_lsg/live/asset`, which streams them into `assets/` with the same naming and copy code as `lsg.addAsset` and answers with the link. The browser then writes the link at the caret with Logseq's spacing, and the block's text reaches Neovim when the person leaves the block, as typed text does. The requirement decides no page `lsg` knows, so the page cases of the Logseq parity rule don't apply.

## Context

`lsg lsp` already names and copies an asset as Logseq 0.10.15 does: `lsg.addAsset` takes an absolute path, copies the file to `assets/<stem>_<ms>_<count><extension>` without writing over an existing file, and answers with the link `pasted_link` gives. Neovim's paste, drop and `:Lsg asset` use it. The live view's block editor is a text field in a browser, where a pasted or dropped file is a `File` with a name and bytes but no path. The live view's HTTP server takes edits as JSON of at most 1 MiB, each checked against the token the view writes into its pages.

Logseq 0.10.15's `editor-on-paste!` pastes files only when the clipboard's `text` and `text/html` are both blank, or when `:editor/preferred-pasting-file?` is on ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L231-L259)). A screenshot on the clipboard has no text; a file copied in a file manager usually carries its name as text, so Logseq pastes the name. A drop on the editor goes to `upload-asset` with the dropped files. `upload-asset` saves each file and inserts its link with `insert-command!` and an empty `last-pattern`, so `commands/insert!` joins the link to the text before and after it with one space each, using `concat-without-spaces`, and puts the caret after the link ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L337-L407)).

## Goals / Non-Goals

**Goals:**

- A screenshot pasted, or any file dropped, in the block editor lands in `assets/` under the name Neovim's paste would give it, with its link at the caret.
- A request from another site can't write a file, as it can't edit a buffer.

**Non-Goals:**

- `:editor/preferred-pasting-file?`. Its default is off, and reading it would add a setting for a case most people never meet.
- A drop on a block that isn't being edited, which Logseq turns into a new block holding the link. It needs an insert next to a block, which the live view has for plugins; it can follow once the editor case works.
- Logseq's alias folders (`:assets/alias-dirs`). `lsg.addAsset` leaves them out too.
- A progress bar for a large file. The copy runs at disk speed on the same computer.

## Decisions

### Send the bytes to a route of their own, not to `lsg.addAsset`

The browser can't send a path, and the language server's main loop talks to Neovim, not the browser, so the live view's HTTP server takes the file. A route of its own keeps the bytes out of the JSON edit request and its 1 MiB limit, and lets the server stream the body into the file: an hour of video doesn't pass through memory. The body is the raw bytes, with the page's path as `source` and the file's name as `name` in the query, since a `multipart/form-data` parser would be new code for one field.

Alternative considered: read the body into memory and call the same copy. It needs a size limit, and any limit is either too small for a video or large enough to hurt.

### Write the file on the connection's thread, with `lsg.addAsset`'s copy

The copy touches no buffer, so it needs nothing from the main loop. `copy_to_assets` in `commands.rs` takes a reader in place of a source path, so the route and `lsg.addAsset` share the naming, the `create_new` open that never writes over a file, the rising count and the removal of a partial file. The route wraps the body in a reader that fails when the body ends before `Content-Length`, so a cut connection leaves no partial file, as a failed copy doesn't. A request with no `Content-Length` copies nothing.

### Check the token before reading, and the page path before writing

The route answers `403` without the token, as edits do, without copying any of the body. The page path only sets where the link points from, but the route still refuses an absolute path or one with `..`, so the link can't count from outside the garden. It doesn't require an open page: the link is text in the editor until the person leaves the block, and that edit is checked against Neovim's buffer as every edit is.

### The browser decides, in Logseq's order, and writes the link itself

On a paste, the editor takes files only when `text/plain` and `text/html` are both blank, as Logseq does; otherwise the existing paste handlers run. On a drop with files, it always takes the files. It posts one request per file, in order, and inserts each answer's link at the caret with Logseq's spacing. The editor stays open, and the block's new text reaches Neovim when the person leaves the block, as after typing or a formatting key, so a paste is one undo step with what the person types around it. A refused request shows the live view's usual note beside the block; the links of files that landed before it stay, and the files after it aren't sent. When the person leaves the block while a file is on its way, the block's text waits for its link. A blur because the browser window lost focus, as when the person starts dragging a file in the file manager, keeps the editor open, so the file can be dropped on it.

Alternative considered: have the server write the link into the buffer. It would race the text the person is typing in the editor, which Neovim hasn't seen yet.

## Risks / Trade-offs

- [A garden's page shows the image only once Neovim has the link] → The live view draws the page from Neovim's buffer, so the image appears after the person leaves the block, as any typed text does. The How-To says so.
- [The editor's text and HTML paste handlers run on the same paste event] → The file handler acts only when the clipboard has neither text nor HTML, so it never overlaps them.
- [The browser test sends drop events without a real drag from the file manager] → The editor stays open when the window loses focus, and a person tries a real drag before release.
