## Decision

A click on a block's text in the live view does two things at once: it opens the block's editor in the browser, as it does now, and it moves the cursor of the Neovim the browser follows to that block. Clicking a block is one gesture that says "this block", as a click in Logseq puts the cursor in the block, so the browser's editor and Neovim's cursor land on the same block. The browser posts the click to the `/_lsg/live/visit` route that [Issue #2188](https://github.com/codekiln/logseq-gardener/issues/2188) built, adding the block's first line and the page version it was drawn from. `lsg lsp` then sends the leading Neovim `window/showDocument` for the page's file with a `selection` at the start of the block's text, while following is on. Neovim's cursor-follow then reports the same block back; the browser has already noted that block as the one it scrolled to, so it marks the block and doesn't scroll. Nothing here waits on codekiln.

## Context

[Keep the block under Neovim's cursor in view](../archive/2026-12-31-live-view-cursor-block/design.md) built the direction from Neovim to the browser and named this direction as a non-goal. [Open the clicked page in Neovim](../archive/2026-12-31-live-view-opens-page-in-neovim/design.md) built the channel from the browser to Neovim: `POST /_lsg/live/visit` with a route, a `following` flag the leader's `live_follow` switch sets, and `window/showDocument` to the leading Neovim.

Each block of a page's own outline carries `data-lsg-line`, its first line in the text the page was drawn from. A click on a block's text away from its links and controls already opens the browser's block editor, when an editor has the page open. The browser marks the block under Neovim's cursor with `block-highlight` and scrolls to it only when the block differs from the one it last scrolled to.

## Goals / Non-Goals

**Goals:**

- A click on a block moves Neovim's cursor to that block, so the person can keep writing there in Neovim.
- Neovim moves only while following is on, and only the Neovim the browser follows.
- No loop: the browser doesn't scroll again when Neovim reports the block the click asked for.

**Non-Goals:**

- Moving Neovim's cursor as the person moves between blocks in the browser's editor with Enter or Tab. Only a click is a request from the person; the editor's moves follow the outline change the edit made.
- Moving Neovim's cursor to a block of an embed or a linked reference. Those blocks carry no line of the page's own text.
- A new command or route. The click reuses the visit route, following [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md).

## Decisions

### Opening the block editor also moves Neovim's cursor

Every click on a block's text both opens the editor and moves Neovim. When the person types in the browser, Neovim's cursor is already in the block whose text changes, so the edit lands where they look in Neovim too. A page that no editor has open carries no block lines, so the click there does nothing, as before; a click on a link to it opens it in Neovim.

Alternative considered: move Neovim only on a click that opens no editor, such as a click on a block's bullet. Rejected: the bullet is a link in a published page, and a person would have to learn a second place to click. Alternative considered: a modifier key, such as Alt-click. Rejected: it isn't discoverable, and a person who clicks a block wants Neovim there in the common case. With `<leader>uV` off, the click edits in the browser only.

### The visit carries the line and the version

The browser posts `{ "route", "line", "version" }`: the block's `data-lsg-line` and the page version the browser shows. A visit that names a line takes the page from the route as any visit does. The line counts in the text that version was drawn from. When the page has a newer version than the one the browser names, or another Neovim drew that version from unsaved text the leader's buffer doesn't hold, the line may point at another block in the leader, so `lsg lsp` opens the page without moving the cursor. A line past the end of the text also moves nothing.

### The cursor goes to the start of the block's text

The selection is empty and sits after the block's `- ` marker, where a person keeps writing, as Logseq puts the caret in the block's text. A line that holds only `-` puts the cursor on the `-`. The indent and the marker are ASCII, so the column is the same in every position encoding.

`window/showDocument` with `takeFocus` and a `selection` makes Neovim set the `'` mark before it moves, so `<C-o>` returns to where the cursor was, as after `gd`.

### The browser notes the clicked block, so Neovim's answer doesn't scroll it

Moving Neovim's cursor fires `CursorMoved`, and the plugin sends `lsg.liveCursor` with the block's first line. The view then sends that line to each browser on the page. Without care, the browser that was clicked would treat the line as a new block and scroll it to the middle of the window under the person's pointer. The browser records the clicked block's line as the block it last scrolled to before it posts the visit, so Neovim's answer marks the block and scrolls nothing. Other browsers on the page scroll to it, as they follow Neovim.

The page doesn't loop either: when the click opens another page in Neovim, Neovim's `BufEnter` sends `lsg.liveFollow`, and the view sends no `follow` to a browser that already shows the page. The browser marks the block only when Neovim reports it, so with following off it marks nothing it doesn't know Neovim is on. Neovim's report arrives while the browser's editor is open, and the browser marks nothing then. Closing the editor marks Neovim's cursor. When no report for the clicked block arrives soon after the click, such as with following off, the browser forgets the note, so a later move of Neovim's cursor to that block scrolls to it as usual.

Alternative considered: let the server drop Neovim's report of the line it just asked for. Rejected: other browsers on the page should still follow, and the server would have to guess when the report arrives.

### Logseq parity rule

The click opens a page the view already serves, at the file the visit already picks, so this decides no page that `lsg` knows, and the page cases of `.claude/rules/logseq-parity.md` do not apply. Logseq 0.10.15 has no editor outside its own window; a click on a block there puts the cursor in that block, which this matches.

## Risks / Trade-offs

- [A person who clicks a block to read its source in the browser's editor moves Neovim's cursor away from where they were writing.] → `<C-o>` returns, and `<leader>uV` off keeps Neovim still.
- [A click lands just after Neovim changed the page, before the browser redrew it.] → The version check opens the page without moving the cursor.
- [Neovim with unsaved changes in another buffer switches buffers when the click is on another page.] → As for a link click: LazyVim sets `'hidden'`, and otherwise Neovim reports the error.

## Migration Plan

No migration. The browser's script and the server ship together in `lsg`, and the plugin's `window/showDocument` handler already passes the selection to Neovim's own handler.
