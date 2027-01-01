## Why

Since the live view draws a link to a new page as you type ([PR #2451](https://github.com/codekiln/logseq-gardener/pull/2451)), a person can see the link but can't follow it: the new page's address joins the site only when a save prepares the garden again, so a click before the save answers 404 and Neovim opens nothing. Logseq 0.10.15 opens a page it just made from a link at once, with the block that names it in its linked references ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)).

## What Changes

- The live view serves a new page at the address the edited buffer's newest text gives it, drawn as a page with no file, with the linked references and unlinked mentions a fresh preparation with that text would show.
- A click on the new link opens, in Neovim, the file Logseq would create for the page, as a click on any page with no file does, without writing it.
- While the browser shows the new page, typing in the buffer that names it redraws it; the save replaces it with the prepared page.
- The How-To on seeing a page live, the audit row for links and pages and the changelog say that a new link opens before you save.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `one-page-render`: a new requirement draws the page with no file that new text names, at its new route, as a fresh preparation draws it.
- `live-web-view`: a new requirement serves that page and opens its file on a visit before the save.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs`: `PreviewSite::render_new_page`, drawn from `render_edited`'s new page names.
- `crates/logseq-gardener-sdk/src/site/references.rs` and `crates/logseq-gardener-sdk/src/references.rs`: linked references and unlinked mentions for a page the prepared index lacks.
- `crates/logseq-gardener-lsp/src/features/live/site.rs`: answer a new page's route and its visit from the open buffers.
- `logseq-gardener-docs/pages/lsg___How-To___See-a-Page-Live-in-a-Browser.md` and `lsg___Ref___Logseq-Desktop-in-Neovim___Links-and-Pages.md`.
