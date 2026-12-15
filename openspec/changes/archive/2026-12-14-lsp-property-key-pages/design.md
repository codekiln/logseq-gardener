## Context

`GardenIndex` counts every property key in `property_keys`. `crate::graph::property_page` holds Logseq's built-in keys, which the publisher's graph already leaves out. `GardenIndex::property_page` names a key's page for definition and hover.

## Goals / Non-Goals

**Goals:** completion offers the property-key pages Logseq has.

**Non-Goals:** publishing those pages ([Issue #1025](https://github.com/codekiln/logseq-gardener/issues/1025)); changing definition or hover, which already lead to the page.

## Decisions

- **A list apart from link-only pages.** `link_only_pages` must name the same pages as the publisher's reference-only pages, and a test checks that. Until the publisher publishes property-key pages, they stay in their own list, `property_key_pages`, and completion appends it.
- **No cache.** A garden writes far fewer property keys than links, so the list is built from `property_keys` on each request.
- **A kind of its own.** `CandidateKind::PropertyPage` gives the item the detail `property, no file yet`, so a reader can tell why the page exists.

## Risks / Trade-offs

- A key the user is typing on a new property line counts once written with `::`. Completion after `[[` rarely meets that case.
