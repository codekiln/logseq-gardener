## Context

The view's server keeps the latest cursor line per page and sends it to browsers as `{"cursor": <line>}`. When following goes off, the plugin sends `lsg.liveCursor` with no arguments, and the server forgets the lines, so a browser that opens a page later sees no mark. A browser already showing a page keeps `block-highlight` on the last block, because no update tells it otherwise.

## Goals / Non-Goals

**Goals:**

- Remove the mark in every browser of the view as soon as following goes off, or another Neovim leads the view.
- Mark the current block and bring it into view as soon as following comes back on.

**Non-Goals:**

- None.

## Decisions

- **Send `{"cursor": null}` to every browser of the view.** The same key keeps one meaning, "where Neovim's cursor is", with `null` for "nowhere". A new key such as `unmark` was the alternative; it would add a second message the browser must order against `cursor`. Every browser gets the update, not only those on a page with a remembered line, because a browser may have been marked before its line was replaced by a line on another page.
- **The `null` goes out before any line in the same batch.** When a second Neovim opens the view and sends its cursor at once, the old mark goes and the new one stays.
- **The browser forgets which block it last scrolled to.** Turning following back on with the cursor on the same block then scrolls to it, so the person sees where Neovim is, as the issue asks.

## Risks / Trade-offs

- An older browser script that ignores `null` keeps its mark, as today. A reload of the page loads the new script.
- A browser whose event stream drops and reconnects while following goes off keeps its page and its mark, because a browser that opens a page while following is off hears no `cursor` update. Reloading the page clears it. Sending `null` on every subscribe would cover this, at the cost of an update to every browser that opens a page; the case is rare enough to leave.
