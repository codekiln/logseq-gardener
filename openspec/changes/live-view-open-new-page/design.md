## Decision

The live view answers a route the prepared site lacks by asking each open buffer whether its newest text names a new page at that route. `PreviewSite::render_new_page` renders the buffer's page as `render_text` does, and when that render gave a new page the route, draws the new page as preparation draws a page with no file: its linked references and unlinked mentions come from the prepared references with the buffer's text in place of its file. A visit to the route opens the file Logseq would create for the new page's title, as for any page with no file.

The new page still answers 404 until the save when the buffer's text waits for a save, or when the text holds a query or a deck, whose results its references would show from the old text.

## Context

`render_text` already gives each name the edited text adds a page with no file and a route, in a copy of the page names it keeps between keystrokes ([design of live-view-new-page-link](../archive/2027-01-01-live-view-new-page-link/design.md)). It draws only the edited page. The live view's site thread answers every other route from the prepared site, so a click on the new link gets 404, and `ToSite::Page` answers `None`, so the visit opens nothing.

A new page's content in a fresh preparation is `reference_body`: tagged pages, linked references, the hierarchy below it and unlinked mentions. `render_edited` makes a name a new page only when no other file writes it, so the edited page is the only source of its linked references and tags. Unlinked mentions can come from any page.

## Goals / Non-Goals

**Goals:**

- A click on a new link before the save shows the new page and opens its file in Neovim, as Logseq does.
- The new page matches, byte for byte, what a fresh preparation with the buffer's text serves at that route.
- Typing stays as fast as before: the new page is drawn only when a browser asks for it or shows it.

**Non-Goals:**

- Write the new page's file. Logseq 0.10.15 writes a file only when the page gets a block; the buffer Neovim opens is not saved until the person saves it, as for any page with no file.
- Update other pages that list pages, such as All pages or the graph, before the save.

## Decisions

### Ask the open buffers, not a cache of new routes

On a route the prepared site doesn't serve, the site thread asks `render_new_page` with each open buffer's text until one answers. A cache of routes from the last render of each page would go stale when two buffers change, and the renders are cheap next to a click. The visit (`ToSite::Page`) asks the same way and answers the new page's title.

Alternative: prepare the garden again on the click. It gives the exact answer, but takes as long as a save's preparation and would write nothing the save doesn't.

### Draw the references from the prepared index with the buffer's text

`References::with_page` already gives the references with one page's text replaced, as the live queries use. A new method adds the new page's title to that copy, with its unlinked mentions found by the same boundary rule the index uses and the single unlinked-mentions file preparation gives every page with no file. `reference_body` then draws it as preparation does.

Alternative: draw the new page empty and wait for the save to fill in its references. Logseq shows the block that names the page in its linked references at once, and that block is usually why the person clicked.

### Build the hierarchy again for a new namespace name

A new page's Hierarchy section lists the pages under it and above it, and the prepared hierarchy holds none of the new pages. When a new title holds a `/`, the render builds the hierarchy again with the new pages as pages with no file, as preparation lists them. A title with no `/` has no hierarchy: no page sits under a page that didn't exist, and a page under it in the same text would hold a `/`.

Alternative: wait for the save on a namespace name. The issue's own example, `Stone2443/Cherry`, is one, and codekiln's garden uses namespaces widely.

### Redraw the new page as the person types

When a buffer changes, the site thread also redraws each shown route that the prepared site lacks, so the new page's linked references follow the text. When the text no longer names the page, the browser keeps its last drawing until the save, with a notice that says no open page links to it, as a waiting page keeps its drawing.

## Risks / Trade-offs

- [A rule in `reference_body` changes without the new page's render] → both draw through the same closure, and a one-page-render test compares the new page with a fresh preparation.
- [Many open buffers make a 404 cost several renders] → a route the prepared site lacks is rare, a reference fragment's route is skipped, and a buffer whose text names no new page at the route stops once its new names are known, before it draws its page.
- [A new page's render copies the garden's reference index] → the copy happens only when a browser shows the new page. When no buffer names the page any more, the view stops drawing it and tells the browser why.
- [Unlinked mentions search every block of the garden for the new title, and a namespace name builds the hierarchy again] → both run only when a browser shows the new page, once per render of it.
- [Two open buffers both name the same new page] → the view asks the buffers in path order, so the same buffer answers each time, and the page shows that buffer's blocks until the save, since each render reads the other buffer as saved.
