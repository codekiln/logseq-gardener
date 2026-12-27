## Context

[Issue #1330 · Preview: follow a link from the previewed page to any page](https://github.com/codekiln/logseq-gardener/issues/1330) is milestone 2 of [Epic #1319 · Live preview of the current page in a browser](https://github.com/codekiln/logseq-gardener/issues/1319). `lsg preview` prepares the garden once, then renders a page with a file when the browser asks for it. `lsg publish` writes more pages than that, in later steps of the same function (`site::build_site`): a page for each namespace parent with no file, a page for each name that only references give, All pages, the journals feed and the graph view. The preview stops before those steps, so links to their pages end at a 404 notice.

The options for serving them:

| Option | A save costs | A first click costs |
|---|---|---|
| Publish the whole site into memory after each change | a full render, about 16 s on the encode garden ([docs/parity/publication-speed.json](https://github.com/codekiln/logseq-gardener/blob/main/docs/parity/publication-speed.json), Apple M2 Pro) | nothing |
| Render each page when it is asked for | what it costs now | one page's render |

The epic asks that "a link is rendered as I click it", and the first option makes every save slower, so the preview renders on request.

## Goals / Non-Goals

**Goals:**

- Every link on a previewed page leads to the page the published site would show.
- A save costs what it costs now.
- `lsg publish` writes the same files as before.

**Non-Goals:**

- Search from a previewed page: [Issue #1563 · Preview: search the garden from a previewed page](https://github.com/codekiln/logseq-gardener/issues/1563).
- Preparing only what a change touches, and profiling the index phase: [Issue #1444 · Preview: prepare only the files that changed, so a save reloads the page in milliseconds](https://github.com/codekiln/logseq-gardener/issues/1444).
- One shared server per garden: [Issue #1331 · Preview: share one lsg preview server per garden between Neovim sessions](https://github.com/codekiln/logseq-gardener/issues/1331).

## Decisions

### Publishing and the preview call the same code for each kind of page

The bodies of the publisher's steps move into closures inside `build_site`, as the body of a selected page did in the first preview change: one for a namespace page, one for a reference-only page, one that builds the All pages list, one that starts the graph. Publishing calls each closure in its loop; the preview calls it for the route the browser asked for. The preview repeats the calls that wrap an All pages screen, a feed page and the graph view in the site's page frame. A test compares the preview's answer with the published file for each kind, so a difference fails the test.

The alternative, a second renderer for the preview, would let the preview and the published site differ.

### The journals feed renders one batch at a time

A feed page shows a batch of journals with their blocks. The preview renders only the journals of the batch the browser asked for, so the feed's first page costs a few journal renders however many journals the garden holds. `Feed` gains a method that names a batch's journals.

### All pages is built once per preparation, on first request

All pages needs every page's dates from the git history, which a thread reads during preparation. The first request for any All pages address waits for that thread, builds each screen and the list data, and keeps them until the garden is prepared again.

### The graph starts on first request

Laying out the graph of the encode garden takes about 10 s, and most previews never open the graph view. The preview starts the layout threads the first time the browser asks for the graph view, a layout file or a page's graph data. A request for a page's graph data waits only for the thread that writes those files; a request for a layout file waits for the layouts.

### The page at `/` is the published home page

`/` answers with what publishing writes to `index.html`: the journals feed when the garden has journals, otherwise All pages. It replaces the notice that asked the person to open a page from the editor.

### What the preview still leaves out

Search, the offline service worker, plugin modules, the flashcard widget and redirects from old addresses stay out. Each one either indexes or reads every rendered page, which the preview does not have, or would keep serving an old page after a change.

## Risks / Trade-offs

- The preview answers requests on one thread, so while it waits for the graph's layout it answers nothing else: 9.7 s for the layout file and 1.7 s for a page's graph data on the encode garden, once per preparation → a person waits only when they open the graph view or a page's graph; [Issue #1567 · Preview: lay out the graph view without holding other pages](https://github.com/codekiln/logseq-gardener/issues/1567) removes the wait.
- All pages waits for the git history the first time → 70 ms on the encode garden once the history is read, and each screen is kept until the next preparation.
- Publishing's later steps add text to a page's head, such as the query styles → the preview applies the same additions in the same order, and the tests compare whole files.

## Measurements

Measured on 2026-12-27 on a copy of the encode garden (about 11,500 pages), release build, Apple M2 Pro, after a preparation of 3.7 s:

| First request for | Time |
|---|---|
| a namespace page with no file | 2 ms |
| a page that only references name | 6 ms |
| a journal without a file | 1 ms |
| the journals feed at `/` | 2 ms |
| the feed's next page | 19 ms |
| All pages, with its list data | 70 ms |
| a page's graph data | 1.7 s |
| the graph view's layout | 9.7 s |

A second request for any of them takes under 1 ms.
