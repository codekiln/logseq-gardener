## Context

In Logseq 0.10.15, [`get-page-unlinked-references`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1325-L1350) builds a pattern from the page's lower-cased name and each alias, searches the content of every block with logbook drawers removed, and drops the blocks of the page itself. The page shows the matching blocks grouped by page, below its linked references.

The published site answers the same question from `ReferenceIndex` in `crates/logseq-gardener-sdk/src/references.rs`, built once for the whole garden with one automaton over every title. Its boundary rule, `is_mention`, rejects a name preceded by a letter, digit, `#` or `[[`, or followed by a letter or digit, so `[[Fruit/Pear]]` and `#pear` are links and `pears` is another word.

`lsg lsp` keeps `GardenIndex`, which updates one document at a time as buffers change and does not hold a `ReferenceIndex`. The options for Neovim were:

- Find references on a page could add unlinked mentions to its list. Logseq keeps the two lists apart, and `gr` would then mix links with plain text that a writer may not mean as a link.
- A `ReferenceIndex` inside the server would keep every page's mentions current, at the cost of a second index to update on each keystroke and a second copy of every block's text.
- A command that searches on request needs no new state. It costs one pass over the garden's text per request.

## Goals / Non-Goals

**Goals:**

- In Neovim, a writer can list the unlinked references of the page on screen with the guide's configuration, and step through them with the quickfix list.
- The list matches Logseq's: title and aliases, any letter case, the site's boundary rule, logbooks skipped, the page's own blocks left out.

**Non-Goals:**

- Turning a mention into a link. Logseq 0.10.15 offers no such action in the list either; the writer edits the block.
- Filters on the list, which Logseq's linked references have and its unlinked references do not.

## Decisions

### Search on request in the index

`GardenIndex::unlinked_references` reads the page's title and its `alias::` names, then each other document block by block: the text before the first bullet, then each bullet up to the next. It lower-cases a block only when an ASCII name appears in it in some letter case, found by one case-insensitive `AhoCorasick` over the names; a name with other characters turns that filter off, because lower-casing can change a character's length. An ASCII block keeps its byte offsets when lower-cased; another block keeps, for each byte of the lower-cased text, the offset of the character it came from, so the answer points at the name as written.

### Answer with the first mention of each block

Logseq lists blocks, not every occurrence. One location per block gives the quickfix list one line per block, with the cursor on the name, so `Enter` lands where the edit goes.

### Name the Neovim command `:LsgUnlinked`

The list is the page's *unlinked* references, the heading Logseq shows. The guide gives the command and suggests a key under `<localleader>`, as it does for `:LsgPriority`; the keys in codekiln's dotfiles come in a separate change.

## What Neovim showed

In headless Neovim 0.12 with the guide's configuration and a release build of this branch, on 2026-12-06 in the fixture garden, `mise run lsp:nvim-check` typed `- Bake fruit/pear tarts` and `- [[Fruit/Pear]] is a link` into an unsaved buffer of `pages/Kitchen.md`, opened `pages/Fruit___Pear.md` and ran `:LsgUnlinked`. The quickfix list held one line, `pages/Kitchen.md:1:8`, and left out the linked block.

On the encode garden, 30 runs of the command each with a release build of this branch took 26.5 ms at the median and 30.0 ms at the 95th percentile for `tmux` (968 blocks), 29.5 ms and 30.5 ms for `mise` (2,692 blocks), and 81.0 ms and 93.1 ms for `Logseq` (10,701 blocks). Before the case-insensitive filter, `Logseq` took 277 ms at the median.

## Risks / Trade-offs

- [A page whose name nearly every block writes, such as `Logseq` in a Logseq garden, comes close to the 100 ms target] → The time grows with the number of matching blocks, and such a page's list is too long to read anyway.
- [A non-ASCII character whose lower case is an ASCII letter, such as the Kelvin sign, can hide a mention behind the ASCII filter] → Logseq's own patterns would match it; the case is rare enough to leave.

## Resolved Questions

### 1 - Should the command reuse the site's `ReferenceIndex`?

No. The server would have to keep a second index current on every edit, and a search on request already meets the time target on codekiln's largest garden. Both share `is_mention`, so the boundary rule cannot drift.

## Open Questions

None.
