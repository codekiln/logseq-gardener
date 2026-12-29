## Context

The Page graph card reads a page's neighbourhood file, `_graph/p/<hash>.json`. The publisher writes no file when the neighbourhood is over 100 KB gzip, and the card then draws the page from a global graph file: `default.bin` with Show Journals off, `journals.bin` with it on. `default.bin` holds no journal pages, so that fallback lost the journals a page names, and on a journal page it could not find the page at all. The global file's edges carry no direction, so the card cannot tell from it alone which journals a page names and which name the page.

On logseq-encode-garden, three pages reach the fallback: `Logseq`, `Logseq/Entity` and `logseq-entity`. None of them names a journal, so the reader sees the fix on a journal page that names many pages, or on any page over the limit that names a journal.

## Goals / Non-Goals

**Goals:**

- The large-page fallback shows the same journals Logseq 0.10.15 shows, with Show Journals off and on.
- Pages over the limit keep within the 100 KB budget each neighbourhood file has.

**Non-Goals:**

- Draw a page over the limit with the edges Logseq draws among its neighbours. The fallback draws every edge among them from the global file, which this change keeps.

## Decisions

For a page over the limit in a garden with journals, the publisher writes a small file to the page's usual path: `{"v":1,"j":[...]}`, the titles of the journals the page names or tags. The card reads `j` as a sign to draw from `journals.bin` and, with Show Journals off, keeps only those journals and the page itself. The file costs a few bytes per page over the limit, and the card still makes the same two requests it made before.

Alternatives considered:

- **Write the neighbourhood without the journals that name the page, when that fits.** It fixes most journal pages, but not a page whose other neighbours alone pass the limit, such as `Logseq`. It also leaves Show Journals on to a different file shape.
- **Always write the neighbourhood file, whatever its size.** It is the simplest fix but gives up the size budget the fallback exists for.
- **Add edge direction to the global files.** It changes the data format for every reader of `graph.html` to serve a few pages.

A garden without journals has no journal pages in its graph, so it needs no list and keeps the old fallback. A list itself over 100 KB is also left to the old fallback; a page would have to name thousands of journals.

## Risks / Trade-offs

- [With Show Journals off, a page over the limit is drawn at `journals.bin`'s positions instead of `default.bin`'s] → Both are layouts of the same garden. The card already uses `journals.bin` for these pages with the switch on, so the switch no longer moves the nodes.
- [`journals.bin` is a little larger than `default.bin`] → The difference is the journal nodes, a small part of the file on logseq-encode-garden.
