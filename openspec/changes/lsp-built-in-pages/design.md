## Context

`page_names.rs` already lists Logseq's built-in pages for the publisher's titles (`built_in_page_title`). Completion builds its names from page titles, aliases, namespace parents, link-only pages and property-key pages.

## Goals / Non-Goals

**Goals:** completion offers the built-in pages Logseq's `[[` menu offers.

**Non-Goals:** changing how the publisher titles or publishes these pages.

## Decisions

- **Check the `[[` menu itself.** Logseq's export and search can list pages its `[[` menu leaves out, so the evidence comes from the Logseq 0.10.15 desktop app, run headless with Playwright's Electron support on the demo graph, which holds the built-in pages and can be edited in memory.
- **Add them before link-only pages.** A link written `[[todo]]` then still shows Logseq's spelling, `TODO`; a page file keeps its own title because titles come first.
- **A kind of its own.** `CandidateKind::BuiltIn` gives the item the detail `built-in page`.

## Risks / Trade-offs

- The built-in names in every garden's list make completion with nothing typed longer. Typing a letter narrows them as for any page.
