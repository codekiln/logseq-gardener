## Why

The journal replay asks `lsg lsp` about one name at a time. It cannot tell whether a person can finish a piece of work in Neovim, such as opening today's journal, linking a page they already link to and following the link. Issue #1004 proposal C asks for journeys like that, run in headless Neovim against a real garden, with a page that lists each journey as passing, failing or untested ([Issue #1014](https://github.com/codekiln/logseq-gardener/issues/1014)).

## What Changes

- `mise run lsp:journeys <garden>` drives headless Neovim, set up as the Neovim guide says, through the journey "Link a page I already link to, then follow the link" for names sampled from the garden's latest journals. It works on a copy of the garden and reports each step as passed or failed.
- `lsg/Ref/Logseq Compatibility/Journeys` lists the journeys with their status, including the ones no task runs yet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a requirement for the journeys task.

## Impact

- New `scripts/lsp/journeys.py`, `tests/journeys/link_a_page.lua` and `.mise/tasks/lsp/journeys`. Docs pages and the docs journal. No Rust code changes, and CI does not run the task yet.

## Citations

- [Issue #1004 · Parity loop: converge on real user journeys instead of a feature list](https://github.com/codekiln/logseq-gardener/issues/1004)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
