## Context

[Issue #1563 · Preview: search the garden from a previewed page](https://github.com/codekiln/logseq-gardener/issues/1563) asks for the published site's search box on a previewed page. `lsg publish --search` builds search records from every selected page, renders each page with an anchor for each block a record names, keeps the records whose anchor the page emitted, and writes the search files: a manifest, a title index, shards of terms, chunks of blocks and the engine. The preview renders a page only when the browser asks for it, so it never has every rendered page.

The options for where results come from:

| Option | A person gets | Cost |
|---|---|---|
| The publisher's search files, built on first request | the published site's dialog, results and ranking | one build per preparation, when someone searches |
| The index `lsg lsp` keeps | results from a second engine, through a new endpoint and a new dialog | a second search to keep in step with the published one |

The preview exists to show what the published site will show, so it uses the publisher's files.

Measured on 2026-12-28 on the encode garden (11,513 pages), release build, Apple silicon laptop: preparing the garden took 4.4 s without search records and 4.9 s with them, and the first request for the search manifest took 2.4 s; later requests answered in a few milliseconds.

## Goals / Non-Goals

**Goals:**

- A previewed page searches the garden as the published site does.
- A garden nobody searches costs little more to prepare.
- `lsg publish` writes the same files as before.

**Non-Goals:**

- Preparing only what a change touches, so a save also rebuilds less of the search: [Issue #1444 · Preview: prepare only the files that changed, so a save reloads the page in milliseconds](https://github.com/codekiln/logseq-gardener/issues/1444).

## Decisions

### Build the search records during preparation, and the files on first request

A page's block anchors come from the search records, and the preview renders pages as soon as it is prepared, so the records are built during preparation (about 0.35 s on the encode garden). The search files cost more (about 2.4 s), and only a person who searches needs them, so the first request for a file whose name starts with `lsg-search-` starts a thread that builds them, as the graph's layout does. Requests wait on that thread through `Answer::Later`, so other pages answer meanwhile.

The alternative, anchoring every block in the preview and building the records later, would make the preview's pages differ from the published ones.

### Index every block that asks for an anchor

Publishing indexes a block only when its page emitted the block's anchor. The preview has not rendered most pages when it builds the files, so it indexes every block that asks for an anchor. The renderer emits the anchor for every block item outside an embed, so the files match the published ones; a block whose anchor is left out opens at the top of its page.

### Publishing and the preview share the search loader

The tags that load search in a page's head and the files that don't depend on the garden (styles, start-up scripts and the dialog) move into `search_loader`, `SEARCH_LINK` and `loads_search`, which both modes call.

## Risks / Trade-offs

- Each preparation takes about 8% longer on the encode garden, searched or not → accepted for now; Issue #1444 makes preparation incremental.
- The first search after a change waits a few seconds on a large garden → the dialog shows its loading state, and other pages answer meanwhile.
