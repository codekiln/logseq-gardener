## Decision

When the new text of a page names a page that no page of the prepared garden answers to, `render_text` gives that name a page with no file, at the route a fresh preparation would give it, and draws the edited page with it, instead of answering `PageNames`. It still answers `PageNames` whenever the new page could change another page or the new page's title could come from another file.

A link to a page with no file that other pages already name draws the same way when the new text spells the name exactly as that page's title, because the page's title can't change.

## Context

The live view draws a page from an unsaved buffer with `PreviewSite::render_text`, which must answer byte for byte what a fresh preparation of the garden with that text serves (`one-page-render`). Until now, any name the text adds that resolves to no page answered `PageNames`, so the browser kept the old drawing and showed "the text adds or removes a page name the prepared site depends on" until `:w`.

Logseq 0.10.15 makes a page for every name a link, a tag or a page-valued property writes, as soon as the block is saved to its database, and draws the link at once ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). Preparation does the same: `reference_only::find` lists the names no page answers to, and `place_reference_only` gives each a route.

What a new page with no file can change, and how each case is handled:

| A new page can change | Handled by |
|---|---|
| the edited page's link: its `href` and whether it is `unresolved` | drawing the page with a copy of the page names that holds the new page |
| the edited page's source anchors and search anchors, which mark blocks that other pages list | the same copy of the page names |
| the new page's own title, which the first file Logseq reads that writes the name spells | waiting, when any other file of the garden writes the name or is the journal it names |
| another page's address: a route already taken, a reserved name at the output root, an `index.html` segment, or a folder another page spells in other letter case | waiting, by checking the new route against every prepared route and folder |
| the edited page's hierarchy section, when the name sits under the page's own title or an alias | waiting |
| the results of a query on the edited page | running block queries with the new pages, and waiting when a query answers with pages, which the reference index lists without the new page |
| other pages: All pages, the graph, search, the journals feed, the new page itself | left to the save, as every live render leaves other pages |

The prepared garden keeps a withheld page's name out of reference-only pages, so a name a withheld page answers to also waits.

## Goals / Non-Goals

**Goals:**

- A new link, tag, page-valued property or property key draws at once in the live view, including a namespace name whose parent has no file and a journal date with no file.
- Every page `render_text` draws still matches a fresh preparation byte for byte.
- Typing a new name one letter at a time stays as fast as typing other text: the render's cost grows with the edited page, apart from one copy of the page names on the first new name of a page.

**Non-Goals:**

- Open the new page from its link before the save. The prepared site serves the new page's route after the save prepares the garden again; [Issue #2452 · Open a new page from its link in the live view before you save, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2452) tracks it.
- Draw the names that still wait, such as a new spelling of a page that other pages name. That needs the language server's index shared with the live view, which [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306) leaves for later.

## Decisions

### Give the new page its route from the prepared routes

A `TakenRoutes` value in `publication.rs` holds every prepared route and every folder of a readable route in its spelling. `place` computes the new page's route with the same `route_for` preparation uses, and refuses a route that `place_reference_only` would leave out or that `folder_spellings` would respell another page for. It lives next to `place_reference_only` so the two rules stay side by side. `render_text` builds it the first time an edit names a new page.

Alternative: run `select_pages` again with the edited text. It gives the exact answer in every case but reads every page of the garden on each keystroke, which the speed requirement of `one-page-render` rules out.

### Spell the title from the edited page alone

`reference_only::find` runs on the edited page alone, so a page that writes the name in two spellings keeps the one Logseq's parser keeps. This matches preparation only when no other file writes the name, so `render_text` first checks an index of the names each file writes, built the first time an edit names a new page, and waits when another file writes it.

### Run block queries with the new pages

Today's journal shows the garden's default queries in most gardens, including codekiln's, and a journal is where a person writes most new links. So the page's queries run with the copy of the page names, and a block that links a new page is listed and drawn as preparation lists it. A simple query that answers with pages could list the new page, which the reference index lacks, so the render waits when one does. An advanced Datalog query reads only pages with a file, so a new page can't change it.

### Draw with a copy of the page names, kept between keystrokes

`page_body` draws an edited page with `EditedParts::names`: the prepared page names, or a copy that holds the new pages. The copy is kept for the next render of the same page, and `PageNameIndex::remove_generated` takes out the pages the previous render added, so typing `[[Cherry]]` copies the page names once. The page's reference sections, which show other pages' blocks, draw with the same copy; those blocks don't name the new page, because another file that wrote it would have made the edit wait.

## Risks / Trade-offs

- A garden with many pages copies its page names on the first new name of each edited page → the copy happens once per page, and later keystrokes reuse it.
- A rule in preparation that decides routes could change without `TakenRoutes` → `TakenRoutes` sits beside `place_reference_only`, and the one-page-render tests compare each new-page case with a fresh preparation.
- Clicking the new link before saving opens a route the prepared site doesn't serve yet → the save prepares the garden again, as today; [Issue #2452](https://github.com/codekiln/logseq-gardener/issues/2452) tracks opening the page earlier.
