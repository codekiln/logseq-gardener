## Context

The live web view prototype in [PR #1907 · prototype a web view kept in sync with LazyVim](https://github.com/codekiln/logseq-gardener/pull/1907) timed `lsg`'s parts on a copy of logseq-encode-garden, about 11,500 pages and journals, on 2026-12-29. Its findings are on `lsg/Live-Web-View-Prototype` in `logseq-gardener-docs`:

| Step | Time |
| --- | --- |
| Load the language server's index (`GardenIndex`) | 2.6 s |
| Replace one page's text in that index | 0.15 ms on a journal, 8.6 ms on the largest page |
| Prepare the whole site from disk | 4.6 s |
| Render one page of a prepared site | 0.8 ms on a journal, 3.8 ms on the largest page |

A `lsg publish --timings` run of the same garden for this change spent 1.1 s reading files, 0.6 s parsing them and 3.4 s building the site's indexes before rendering a page. Preparation is therefore spread over many structures, not one slow step: the page names and routes, the property views, the reference index behind linked and unlinked references, block targets for block references and embeds, query and flashcard state, search records and the build plugins' output.

[Issue #1904](https://github.com/codekiln/logseq-gardener/issues/1904) asks for a render of one page from the text the index holds, including unsaved text, that reuses what preparation computes and keeps the output identical to publishing. [Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905) will serve the live view from `lsg lsp` and render off its main thread from a snapshot; [Issue #1906](https://github.com/codekiln/logseq-gardener/issues/1906) builds on that.

Three designs were weighed:

1. **Render from the language server's `GardenIndex`.** The index already takes unsaved text in 0.15 ms. But the site renderer reads the site's own structures, not the index's: page routes, property views, reference fragments, query state and plugin output have no counterpart in `GardenIndex`. Building them from the index is a second implementation of preparation, with the same risk of drifting from publishing.
2. **Make every preparation step update one page in place.** The reference index already has `ReferenceIndex::replace`. The other structures borrow the loaded documents for the length of the preparation and would each need a replace operation and shared mutable access, a rewrite of most of `build_site`.
3. **Keep one preparation and render the edited page against it.** Most of what a page's HTML reads from the rest of the garden does not depend on the page's own text: the linked and unlinked references and tagged pages shown on a page come from other pages, since Logseq leaves a page's own blocks out of them. What does depend on the page's text can be recomputed for the one page, or detected, so the render is refused when it would differ.

## Goals / Non-Goals

**Goals:**

- Render a page of a prepared preview site from new text in the time a prepared page takes to render, on the largest page of logseq-encode-garden.
- Give the same bytes that a fresh preparation with that text serves for the page, and say why when the render cannot.
- Leave room for `lsg lsp` to own a prepared site on its own thread, as #1905 plans.

**Non-Goals:**

- Serve the live view from `lsg lsp`, with a key and a `:Lsg` command: [Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905).
- Prepare `lsg preview` faster after a save, by rendering the saved page at once and preparing the rest in the background.
- Keep query results live on the edited page, by replacing the page in the reference index and the query graph.

## Decisions

### Render the edited page against the prepared site (option 3)

`PreviewSite::render_text(source, text)` parses `text` as the document at `source` and renders that page with the prepared site's names, routes, hierarchy, reference index, query state and plugin output. It answers `Ok(bytes)`, the HTML `PreviewSite::get` would serve for the page's route if the garden had been prepared with `text` in the file, or `Err(PrepareAgain)` with a reason. Option 3 was chosen over option 2 because it reaches the target speed with changes local to the preview branch of `build_site`, and over option 1 because the renderer keeps one source of truth for what a page looks like. The reference index's `replace` stays available for the later goal of live query results.

`render_text` keeps no state: `get` on the route still serves the prepared page. It does register the reference fragments, query files and copied assets the rendered page names, so a browser can load them. Whether the route keeps serving edited text is #1905's decision, since only the live view knows the buffer's lifetime.

### Recompute what the page's own text decides

For the edited document, the render recomputes:

- the parse, with each block id the page holds kept once, and the title spellings the prepared document had;
- the page's property view and its sequence navigation;
- the source anchors linked references use, from the page's own outgoing references, through a one-document reference index;
- the block targets of the page's own `id::` blocks, at their new positions, in a copy of the garden's targets made only when the page holds ids;
- the embed and reference documents map, with the edited document in place of the prepared one, copied only when the page holds a block reference or an embed;
- the page's search anchors, from the search records of the one document;
- syntax highlighting for the page's code blocks.

### Refuse an edit that changes what the prepared site depends on

The render answers `PrepareAgain` when:

| Reason | When | Why the fast render would differ |
| --- | --- | --- |
| `NotPrepared` | `source` is not a page or journal of the prepared site | It has no route, or a new file makes a new page |
| `PageProperties` | the page's leading properties change, or whether it holds `public:: false` anywhere | Title, aliases, tags, visibility, entity types and the first-party plugins all read them |
| `PageNames` | the text adds or removes a written name, including a property key's page, that is not a page with a file or a namespace page other than this one, or changes how the page spells its own title | A new name makes a reference-only page; a removed one can remove it or change its spelling; Logseq spells a title as the page's own blocks name it |
| `BlockIds` | the page's block ids change, or the prepared page lost a duplicated id | Block references and embeds elsewhere resolve through them |
| `Transcluded` | a block listed in the page's references embeds the page or its blocks, or refers to a block whose own lines change, directly or through other pages | That block shows the page's old text, and the references keep each listed block's render for reuse |
| `Queries` | the rendered page shows a query, including the default journal queries on today's journal | Query results include the page's own blocks as prepared |
| `Flashcards` | flashcards are on and the page's card blocks change | The header shows the garden's count of due cards |
| `Plugins` | a build plugin placed rows, anchors or metadata on the page, a first-party plugin's step run on the edited page alone places anchors, or a build plugin runs an external command | Plugin output was computed from the prepared text, and a first-party plugin chooses pages by their outline too |

Each check compares the edited document with the prepared one, so typing inside a block, adding and removing blocks and linking to existing pages stay fast. A block that the page's references do not list does not appear on the page, and a block reference shows only the referenced block's own lines. So the `Transcluded` check looks only at listed blocks, and at a block reference only when those lines change; on logseq-encode-garden this keeps the largest page fast, though a page its Linked References list quotes one of its blocks. A refused edit is correct but slow: the caller prepares the garden again, as `lsg preview` does after a save.

### Measure with the prototype's timing program

The live web view prototype's `measure` program, outside the workspace, gains a `render_text` timing: it renders the journal and the largest page from their text with one letter added, as the prototype's keystroke test did, and reports the median and 95th percentile. It also checks the render against a fresh preparation of an edited copy, once per page. The numbers go on `lsg/Live-Web-View-Prototype`.

On a copy of logseq-encode-garden, `render_text` met the 50 ms target on both pages and matched a fresh preparation of each; `lsg/Live-Web-View-Prototype` has the timings. On the large page the time goes to work that grows with the page: working out its own references for the anchors, comparing the names it writes, parsing it and drawing it.

## Risks / Trade-offs

- [A dependency on the page's text that the checks miss gives a page that differs from publishing] → Tests render edits of each kind from a small garden and compare with a fresh preparation; the timing program compares real pages of logseq-encode-garden. A new dependency added to preparation later needs a check here, which a comment at the page body names.
- [Edits that add a link to a new page are slow] → They are rarer than typing within a block, and the answer names the reason so #1905 can prepare in the background.
- [Copying the garden's block targets on each keystroke costs time on a page with ids] → Measured on logseq-encode-garden; the copy is made only for pages that hold ids.
- [The highlighter keeps every code block it has drawn, so a live view that redraws a code block on each keystroke grows that store] → The store grows the same way in `lsg preview` today; #1905 decides whether the live view needs a limit.

## Migration Plan

None. The change adds an SDK method; no command, file or published page changes.
