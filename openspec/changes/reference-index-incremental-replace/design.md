## Context

`QueryIndex` in `crates/logseq-gardener-sdk/src/index/queries.rs` keeps a `ReferenceIndex` between queries. When a document changes and its title and aliases stay the same, the next query calls `ReferenceIndex::replace` with that document's new contribution. `replace` read the document again and then called `aggregate`, which cleared the maps behind `linked`, `unlinked` and `tagged_with` and filled them again from every document. On the encode garden that took about 310 ms of a 370 ms answer.

## Goals / Non-Goals

**Goals:**

- A query right after an edit answers as quickly as a query without one.
- Every answer stays the same as a full rebuild, in the same order.

**Non-Goals:**

- Keep the index when an edit changes a page's title or aliases. `QueryIndex` builds the whole index again then, because a new name can change what any link names.

## Decisions

### Take out the old entries, then add the new ones

`remove_entries` reads the replaced document's old expanded references, mentions and tags, and takes that document's blocks, or its page, out of each list they name. A list that empties leaves the map, so the maps hold the same keys as after a full rebuild. `add_entries` then adds the new entries. A full build keeps its own loop, which appends every entry and sorts the tagged pages once at the end.

### Insert in sorted order

The lists of blocks are in document order, which is the order of `BlockId`. `add_entries` inserts each block at its place with a binary search. Tagged pages are sorted by lower-cased title, and a full build keeps ties in document order with a stable sort. `add_entries` sorts on the title and then the document's position, which gives the same order.

When `aggregate` called `add_entries` for every document, the first query on the encode garden took about 1.9 s against 1.8 s for the v0.0.70 release. The same gap stayed after `aggregate` went back to its own loop, so it comes from the release binary's thin link-time optimization in `[profile.dist]`. The separate loop stays, because it keeps the full build as it was.

## Risks / Trade-offs

- [A page named by many documents has a long list, and an insert into its middle moves the entries after it] → The longest list on the encode garden, `mise`, holds about 600 blocks; moving them costs microseconds.

## Resolved Questions

### 1 - How long does a query take after an edit?

On codekiln's encode garden, a script built on `scripts/lsp/perf.py` opened an unsaved page holding `{{query [[mise]]}}` and ran `textDocument/references` on it 15 times without an edit and 15 times right after an edit to that page. With the v0.0.70 release, the answer took 58 ms at the median without an edit and 374 ms after one. With a release build of this change, it took 61 ms and 61 ms, at most 65 ms at the 95th percentile. Both builds answered with 441 matches.

### 2 - What does Neovim show with codekiln's configuration?

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build first in `PATH`, an unsaved buffer `pages/zz perf query.md` in the encode garden held `- {{query [[mise]]}}`. A script added a block to the buffer and then sent `textDocument/references` at the query, five times. Each answer after an edit took 59 to 65 ms and listed 441 blocks, as the answer without an edit did.

## Open Questions

None.
