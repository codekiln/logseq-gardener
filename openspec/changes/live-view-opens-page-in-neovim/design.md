## Decision

A click on a link in the live view posts the link's route to the view and then loads the page as any link does. The view finds the page's file or title, and `lsg lsp` sends `window/showDocument` to the Neovim that leads the view, the one that pressed `\V` last, while following is on. Neovim's `BufEnter` then sends `lsg.liveFollow` as for any page, which leaves the browser where it is, because the browser already shows that page.

## Context

[Make the live view follow the page you switch to in Neovim](../archive/2026-12-31-live-view-follows-page/design.md) built the direction from Neovim to the browser and left this one out. The browser can already reach any page by a link; the page it reaches shows its file until an editor opens it, and only a page open in an editor takes edits from the browser.

`lsg lsp` already asks an editor to open a file with `window/showDocument` (`commands::show_document`), after a page merge and for `lsg.openPage`, and the plugin's handler for it opens the page in a window without `winfixbuf`. `lsg.openPage` finds the file for a page name with the index's `destinations`, which gives the file Logseq would create for a name without one. The view's site thread knows each route's source file, and the preview site knows each route's title.

## Goals / Non-Goals

**Goals:**

- A click on a link opens the page in the leading Neovim, so the person can edit it from either side.
- The browser's Back button keeps working, and Neovim's jump list gets the switch.
- With following off, a click moves only the browser.

**Non-Goals:**

- Moving Neovim when the browser goes Back or Forward, or when the person types an address. Each of these is a load without a click, and telling one from a load that following started needs state in each tab; a click is the case the issue asks for.
- Opening a block, a reference or an embed's own page at its line. The click opens the page; Neovim's cursor starts where `gd` leaves it.

## Decisions

### The browser posts the route and loads the page itself

The browser's script listens for clicks on links, posts `{ "route": … }` to `/_lsg/live/visit` with `fetch`'s `keepalive`, so the request outlives the page, and lets the browser follow the link. Letting the browser load the page keeps the Back button and leaves no page waiting for Neovim. The browser marks the route it is leaving for, and a `follow` update for that route while the page unloads does nothing, so the browser never loads the page twice.

Alternative considered: report every page load, including Back and a typed address. Rejected for now: a load that following started would then send Neovim to the page it already shows, and a tab would need to tell the two kinds of load apart. See Non-Goals.

### The view finds the page, the main loop finds the file

The connection thread asks the site thread what page the route is: its source file, or its title when it has none. The preview site gains `page(route)`, which answers both, and nothing for a list, the graph or an asset. The connection thread then hands the page to the main loop, which picks the file: the source file when there is one, else `destinations` of the title, the same call `lsg.openPage` makes. The answer to the browser is `204 No Content` at once; the browser does not wait for Neovim.

Alternative considered: send the title alone and let `destinations` find every file. Rejected: a journal's route carries its date, and the source file is exact where a title must be resolved again.

### The leader's following state lives in the server

Only the plugin knows whether `<leader>uV` is on, and a click starts in the browser, so the server keeps a `following` flag beside `leader`. `lsg.liveView` sets it from an optional `{ "follow": false }` argument, so a Neovim with `live_follow = false` in `setup()` never moves; `lsg.liveFollow` turns it on, and the plugin sends it with no URI when the switch comes on in a buffer that is no page, such as a terminal; and `lsg.liveCursor` with no arguments, which the plugin already sends when the switch goes off, turns it off. This adds no command, following [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md). An older plugin sends no `follow` argument, so following counts as on, its default.

### The jump list

Neovim's `vim.lsp.util.show_document` with focus sets the `'` mark before it switches buffers, as `gd` does, so `<C-o>` returns to the page before. The plugin's handler already calls it.

### Logseq parity rule

The visit opens a route the view already serves, and picks the file `gd` and `lsg.openPage` pick for the page's title, so this adds or hides no page; the page cases of `.claude/rules/logseq-parity.md` follow the live-page-preview specification and the definition capability. Logseq 0.10.15 has no editor outside its own window; a click there opens the page for editing, which this matches.

## Risks / Trade-offs

- [A click while Neovim shows a buffer with unsaved changes switches away from it.] → Neovim keeps the hidden buffer when `'hidden'` is set, as LazyVim sets it; otherwise Neovim's handler reports the error and the browser still shows the page.
- [Quick clicks send a visit each.] → Neovim opens each page in turn, and the last one wins, as in the browser.
- [A click while the garden is prepared again can wait longer than the connection waits for the page.] → The browser still loads the page, and `lsg lsp` logs that the editor did not open it.

## Migration Plan

No migration. The browser's script and the server ship together in `lsg`. An older plugin sends no `follow` with `lsg.liveView`, so clicks open pages in Neovim until it turns following off with `<leader>uV`.
