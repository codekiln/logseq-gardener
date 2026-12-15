## Why

codekiln asked for a journey that checks the namespace hierarchy Logseq shows at the bottom of a page, including pages that only links name ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). PR #1052 put that hierarchy in a page link's hover in `lsg lsp`, but no journey checks it on a real garden, and `lsg/Ref/Logseq Compatibility/Journeys` still lists it as untested ([Issue #1034](https://github.com/codekiln/logseq-gardener/issues/1034)).

## What Changes

- `mise run lsp:journeys` runs a second journey, "See the pages under a namespace, then go to one", for namespaces the latest journals link or whose pages they link. It hovers a link to the namespace and looks for the Hierarchy, its first page and a page that only links name, then types the namespace and a slash, finds the first page in the completion menu and goes to its definition.
- The journeys page lists the journey with its result.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the journeys task runs the namespace hierarchy journey.

## Impact

- New `tests/journeys/namespace_hierarchy.lua`; `scripts/lsp/journeys.py` samples namespaces. The journeys docs page and the docs journal. No Rust code changes.

## Citations

- [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
