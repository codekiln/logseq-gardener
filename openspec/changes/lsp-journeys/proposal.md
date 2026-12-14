## Why

The journal replay ([Issue #1007](https://github.com/codekiln/logseq-gardener/issues/1007), merged as `lsp:replay`) asks `lsg lsp` for completion, definition and hover over the names a garden's journals write, but it speaks to the server directly and never opens Neovim. A person does not send LSP requests; they type `[[`, read the menu, pick an item and press a key to follow the link. [Issue #1003](https://github.com/codekiln/logseq-gardener/issues/1003) was a gap in that last mile: `[[` completion left out a page the journal already linked. The eight-file fixture `nvim-check` drives hand-picks its names, so it never sampled the case. [Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004) proposal C asks for the journeys themselves, run through Neovim on a copy of a real garden with names taken from the garden, not chosen by the test.

## What Changes

- `mise run lsp:journeys [garden]` builds the release binary, copies the garden to a temporary folder, writes the Neovim configuration from `lsg/How To/Edit a Garden in Neovim` to an `init.lua`, and runs each journey in `tests/journeys/*.lua` in headless Neovim against that copy. It defaults to `tests/fixtures/journeys-garden`, a garden shaped like a real one, and takes any garden root so codekiln can point it at the encode garden.
- `scripts/lsp/journeys.py` samples the names each journey needs from the garden's latest journals, by the kind of name (page with a file, alias, namespace parent only, tag only, link only), reusing `index_garden` and `classify` from `scripts/lsp/replay.py`. It never hand-picks a name.
- The first journey, "link a page I already link to", is the one #1003 broke: for each link-only name a journal writes, it types the start of the name, asks for completion, checks the server offers the page marked `linked, no file yet`, accepts the item and goes to its definition, which opens a buffer at the file Logseq would create.
- `docs/parity/journeys.md` lists each journey's steps as pass, fail or untested, and `lsg/Ref/Command Line` names the task. `--check` exits 1 when a step fails.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: headless Neovim journeys run the documented configuration on a copy of a garden and check real workflows with names sampled from the garden.

## Impact

- New `scripts/lsp/journeys.py`, which imports from `scripts/lsp/replay.py` and `scripts/lsp/perf.py`, `.mise/tasks/lsp/journeys`, `tests/journeys/link_existing_page.lua`, the fixture `tests/fixtures/journeys-garden`, and `docs/parity/journeys.md`.
- Running the journeys in CI on the pinned encode garden is left to a change of its own, alongside the replay ([Issue #1007](https://github.com/codekiln/logseq-gardener/issues/1007)).
- Docs pages and the docs journal. No Rust code changes.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
