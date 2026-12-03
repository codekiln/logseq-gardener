## Why

In Neovim, `gr` on a `{{query …}}` lists the blocks the query matches. On codekiln's encode garden the answer takes about 60 ms, and about 370 ms when a page changed since the last query. After a change, `ReferenceIndex::replace` reads the edited page again and then rebuilds the linked references, unlinked mentions and tagged pages of every page in the garden. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) sets a target of 100 ms, and [Issue #759 — Update only the edited page in the reference index](https://github.com/codekiln/logseq-gardener/issues/759) scopes this change.

## What Changes

- `ReferenceIndex::replace` takes the replaced document's blocks and page out of the linked references, unlinked mentions and tagged pages, and adds the new ones in their places. The entries of other documents stay as they are.
- The answers stay the same as a full rebuild: blocks in document order, and tagged pages in lower-cased title order with ties in document order.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `reference-index`: replacing one document's contribution updates only that document's entries.

## Impact

- `crates/logseq-gardener-sdk/src/references.rs`: `replace` calls new `remove_entries` and `add_entries` methods in place of `aggregate`. A unit test replaces several documents in turn and compares every answer with a full rebuild.
- Every caller of `replace` gets quicker: the `{{query …}}` matches in `lsg lsp` and any other user of `QueryIndex`.
- No new dependencies and no change to any answer.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
