## Context

[Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004) lists five ways to make the parity loop find gaps like [Issue #1003](https://github.com/codekiln/logseq-gardener/issues/1003). The journal replay (proposal A) came first and now runs as `lsp:replay`. It speaks JSON-RPC to the server through the `Server` class in `scripts/lsp/perf.py` and classifies each name by kind in `scripts/lsp/replay.py`. It does not open Neovim, so it cannot see a gap between the server's answer and what a person gets when they type.

`.mise/tasks/lsp/nvim-check` does open Neovim. It writes the configuration from `lsg/How To/Edit a Garden in Neovim` to an `init.lua`, starts `nvim --headless --clean -u init.lua` on a copy of `tests/fixtures/lsp-garden`, and checks completion, definition, folds, hints, rename and the `:Lsg*` commands. Its garden is eight files and its names are hand-picked, the scoreboard #1004 says the loops optimised while #1003 hid in plain sight.

This change joins the two: the names come from a garden's journals, as in the replay, and the checks run through Neovim, as in `nvim-check`.

## Goals / Non-Goals

**Goals:**

- Run a real workflow through headless Neovim on a copy of a garden, with the documented configuration, and mark each step pass, fail or untested.
- Take the names from the garden, by kind, so the test cannot sidestep the hard cases by hand-picking.
- Start with "link a page I already link to", the workflow #1003 broke, as a regression guard for #1010.

**Non-Goals:**

- Drive a plugin menu or a real LazyVim install. The journeys ask the server for completion and apply the chosen item's edit, as `nvim-check` does; the documented LazyVim form adds the same server to `nvim-lspconfig`, so the server's answers are the same.
- Run the journeys in CI on a pinned garden ([Issue #1007](https://github.com/codekiln/logseq-gardener/issues/1007) covers CI for this family of checks).
- Add every workflow at once. The journeys list in #1004 (journal, tag, block reference, TODO, follow a link, rename) grows one `tests/journeys/*.lua` at a time.

## Decisions

- **One Neovim per journey, names from a plan.** `journeys.py` copies the garden, writes `init.lua` and a Lua `plan` of the sampled names, then runs each `tests/journeys/<name>.lua` once with `nvim --headless --clean -u init.lua <page> -c "luafile <journey>"`. The journey reads the plan from `LSG_JOURNEY_PLAN`, loops over the sampled names, writes each step's result as a JSON line to `LSG_JOURNEY_RESULT`, and `journeys.py` tallies them. A journey that cannot start, such as when no client attaches, is a fail, not a crash.
- **A copy, because journeys write.** Linking a page and opening a journal create buffers and, on save, files. The task copies the garden to a temporary folder and runs there, so the source garden is untouched. The replay reads only and asserts the git status is unchanged; the journeys do not, because writing is the point.
- **Names sampled by kind, most-used first.** For the link-only journey the script takes the distinct names that only a `[[link]]` writes in the latest journals, ordered by how often they appear, and tests up to `--sample` of them. The report names the ones it tried. The kinds come from the garden's files, not the server, as in the replay.
- **A fixture shaped like a real garden.** `tests/fixtures/journeys-garden` has pages with files, a page reached only by an alias, a namespace parent with no file, a name only a tag writes, and link-only names a journal links, so the sampler finds one of each without a private garden. It is larger than `lsp-garden` and small enough to read. Codekiln runs the task against the encode garden for the real sample.
- **Steps are observable.** A step passes on what Neovim shows: the completion item with the page's name and the detail `linked, no file yet`, the buffer line that now holds `[[name]]`, the buffer definition opens at the path Logseq would create, and the absence of that file on disk. No step reads the server's internals.

## Risks / Trade-offs

- The fixture's names are still chosen by hand when the fixture is written. The sampling guards the test only as far as the fixture resembles a real garden; the real guard is codekiln running the task on the encode garden, as #1004 proposal D's loop asks. The fixture keeps CI honest between those runs.
- Headless Neovim with `--clean` is not a person's Neovim. It proves the server's answers and the built-in `vim.lsp` keys, not a completion plugin's menu or LazyVim's maps. The journeys state which keys they drive, and `docs/parity/journeys.md` says what stays untested.
