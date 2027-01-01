## Context

`:Lsg zoom` zooms one Neovim window by folding away the lines outside a block, and remembers the block with an extmark (`lua/lsg/zoom.lua`). The live view zooms in the browser by hiding blocks with CSS, names the block by its `id::` or its path, and follows it through each redraw (`live.js`, from [PR #2398](https://github.com/codekiln/logseq-gardener/pull/2398)).

Two channels already connect them:

- Neovim to the view: `lsg.liveCursor` sends the first line of the block under the cursor, and the site thread sends each browser on that page `{"cursor": line}` after the page redraws. The site thread also remembers the line, so a browser that loads the page later hears it.
- The view to Neovim: a click posts `/_lsg/live/visit` with the route, the block's line and the page version. `lsg lsp` checks that the leading Neovim's buffer holds the text of that version, then sends `window/showDocument`.

Logseq 0.10.15 has one window, so it has no rule for two views of one zoom. This change follows what the issue asks.

## Goals / Non-Goals

**Goals:**

- A zoom in or out in Neovim zooms the browser on the same page the same way.
- A zoom in or out in the browser zooms the Neovim window that shows the page.

**Non-Goals:**

- Keeping the zoom of a window whose page the browser doesn't show. The view shows one page, the one Neovim follows.
- Syncing while following is off. Following off already stops the cursor and the page from syncing, and zoom is part of the same switch.

## Decisions

### The view shows the zoom of the window the cursor is in

Neovim zooms windows, not buffers, so two windows can show one page at different zooms. The view follows the current window: on each cursor move, window entry, buffer entry and `:Lsg zoom`, the plugin works out the first line of the current window's zoomed block, or none, and sends `lsg.liveZoom` when it differs from what it last sent for that buffer. Entering a window that isn't zoomed sends none, and the browser zooms out.

The issue asks what happens when the browser zooms and the window that shows the page isn't zoomed: the window zooms. The browser's zoom goes to the current window when it shows the page, otherwise to the first window in the current tab page that shows it, otherwise the plugin opens the page in the current window first, as a clicked link does. A window that isn't zoomed is just a window zoomed to the whole page, so no case needs its own rule.

Alternative: send the browser's zoom only to a window that is already zoomed. The person would zoom in the browser and see nothing happen in Neovim, which is the gap the issue closes.

### Neovim to the view: a new command beside `lsg.liveCursor`

`lsg.liveZoom` takes the page's URI and the zoomed block's first line, counted from 1, or `null` for the whole page. Only the editor that leads the view is heard, as with the cursor. The site thread remembers the line per page, sends `{"zoom": line}` or `{"zoom": null}` to each browser on the page after the batch's redraw, and sends a remembered line to a browser that loads the page, marked `remembered`. A page that opened at a zoom's address, such as a link from the published site, keeps that zoom and ignores the remembered one: the person asked for that block by opening the link. Turning following off forgets the lines, as it forgets the cursor lines, and leaves each browser's zoom as it is.

The browser zooms into the block whose `data-lsg-line` equals the line, or shows the whole page, and adds a history entry as the zoom keys do. While the browser's editor is open, it keeps the line and zooms when the editor closes, as the cursor mark waits.

Alternative: add the zoom to `lsg.liveCursor`'s arguments. An older plugin sends two arguments and would then unzoom every browser; a new command leaves older plugins as they are.

### The view to Neovim: the visit carries a `zoom` flag

A browser zoom posts the visit it already uses for a click, with `zoom: true`, and the zoomed block's `line` and `version`, or no line for the whole page. `lsg lsp` applies the visit's checks: following is on, the page has a file, and for a line, the leading editor's buffer holds the text of that version. It then sends that editor `lsg/zoom` with the page's URI and the line, or no line, instead of `window/showDocument`. When the line can't be read from that text, it sends nothing, since the line would name the wrong block.

The plugin answers `lsg/zoom` by zooming the window the decision above picks to the block on that line, or out to the whole page. The cursor stays where it is when the zoom still shows it, and moves to the start of the zoomed block's first line otherwise. The zoom then counts as sent to the view, so Neovim doesn't send the same zoom back.

The browser posts the zoom for the zoom keys, a bullet click, a breadcrumb link, Back and Forward, and the zoom out that opening the editor outside the zoom makes. It doesn't post when the zoom only follows its block through a redraw, when Neovim asked for the zoom, or when a page opens at a zoom's address.

Alternative: a new `/_lsg/live/zoom` route. It would repeat the visit's token, page and version checks for the same fields.

## Risks / Trade-offs

- [A remembered line goes out of date as the page changes] → The plugin sends the zoom again on each cursor move when the zoomed block's first line changed, so the remembered line follows the extmark.
- [Two quick browser zooms could cross Neovim's replies] → Neovim doesn't echo a zoom the browser asked for, and the browser ignores a zoom to the block it already shows.
- [An older plugin doesn't answer `lsg/zoom`] → It answers that the method is unknown, which `lsg lsp` ignores; the browser zooms alone, as before.

## Migration Plan

None: the command and the request are new, and an older plugin or server ignores the other's.

## Open Questions

None.
