## Context

`GraphIndex::neighbourhood_at` builds a page's page graph for the published Page graph card. It skipped referring journals while journals were off, except when the page itself was a journal: then it kept them as ordinary pages. Logseq 0.10.15 has no such exception. `build-page-graph` in `frontend/handler/graph.cljs` passes the Show Journals switch to `get-pages-that-mentioned-page`, which adds `[?mentioned-page :block/journal? false]` to its query whenever the switch is off. `GraphIndex::page_links`, which the Neovim page graph list uses, already follows Logseq since [PR #1766 · list the pages linked to and from a page](https://github.com/codekiln/logseq-gardener/pull/1766).

## Goals / Non-Goals

**Goals:**

- The published Page graph card shows a journal page's graph as Logseq does with Show Journals off and on.
- The card and the Neovim page graph list show the same pages for every page.

**Non-Goals:**

- Make the large-page fallback, which draws a neighbourhood from the global graph file, match Logseq for journals a page names. [Issue #1847 · Keep journals a page names in the Page graph card's large-page fallback](https://github.com/codekiln/logseq-gardener/issues/1847) tracks it.

## Decisions

Drop the exception, so every referring journal is left out while journals are off and flagged `JOURNAL_ONLY` when on and nothing else brings it in. The publisher already writes each page's graph with journals and removes `JOURNAL_ONLY` nodes for a site built without journals, so no change is needed outside `neighbourhood_at`. A test checks that `page_links` and `neighbourhood` list the same pages for a journal page, so the two views cannot drift again.

### Page cases

The change decides only whether a page that refers to the page is a journal. A journal with a file is the case the scenarios cover. A journal without a file has no blocks, so it refers to nothing and cannot be a referring page. Pages with a file, pages named only by links, tags or property values, aliases, namespace parents, letter case, hidden pages and built-in pages keep the treatment the rest of the requirement gives them, because none of them is a journal.

## Risks / Trade-offs

- [A reader used to seeing neighbouring days on a journal's card sees fewer nodes] → Show Journals brings them back, as in Logseq.
