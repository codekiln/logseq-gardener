# User journeys in headless Neovim

Logseq parity is judged two ways in this repository, and both leave a gap. Rust tests and
`mise run lsp:nvim-check` drive an eight-file fixture with names the test author chose.
`mise run lsp:replay` ([Issue #1007](https://github.com/codekiln/logseq-gardener/issues/1007))
takes its names from a real garden's journals, but speaks to `lsg lsp` directly and never opens
Neovim. A person does neither: they type `[[`, read the menu, pick an item and press a key.
[Issue #1003](https://github.com/codekiln/logseq-gardener/issues/1003) lived in that last mile —
`[[` completion left out a page the journal already linked — and neither scoreboard saw it.

`mise run lsp:journeys` closes the gap. It runs real workflows through headless Neovim, with the
configuration from the documentation, on a copy of a garden, and takes the names each workflow
needs from the garden's own journals. It is proposal C of
[Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004) and
[Issue #1014](https://github.com/codekiln/logseq-gardener/issues/1014).

## How to run it

```sh
mise run lsp:journeys                 # the fixture garden, tests/fixtures/journeys-garden
mise run lsp:journeys /path/to/garden # a copy of your own garden
mise run lsp:journeys --check         # exit 1 when a step fails
mise run lsp:journeys --markdown target/journeys.md
```

The task builds the release binary, copies the garden to a temporary folder, writes the first Lua
block of `lsg/How To/Edit a Garden in Neovim` to an `init.lua`, and runs each journey in
`tests/journeys/*.lua` with `nvim --headless --clean -u init.lua`. It changes no file of the
source garden, because the journeys — which link pages and open journals — run on the copy.

`scripts/lsp/journeys.py` samples the names, reusing `index_garden` and `classify` from
`scripts/lsp/replay.py`, so a journey cannot sidestep a hard case by hand-picking a name. For the
first journey it takes the link-only names the latest journals link, most-linked first, up to
`--sample` of them.

## What it drives, and what it does not

The journeys ask the server for completion and apply the chosen item's edit, and use the built-in
`vim.lsp` keys — `vim.lsp.buf.definition()` is what `CTRL-]` and LazyVim's `gd` run. They prove the
server's answers and the keys Neovim ships. They do **not** drive a completion plugin's popup menu
(`blink.cmp`), a pairing plugin, or LazyVim's own maps; the documented LazyVim form adds the same
server to `nvim-lspconfig`, so the server's answers are the same, but its menu and maps are a
plugin's, not the server's, and stay out of scope here. `docs/parity/journeys.md` and the report
say which keys each step drives.

## Journeys

### 1. Link a page I already link to

The workflow [Issue #1003](https://github.com/codekiln/logseq-gardener/issues/1003) broke, and the
regression guard for its fix ([#1010](https://github.com/codekiln/logseq-gardener/pull/1010)). For
each sampled link-only name, the journey opens a page of the garden, types `[[` and the start of
the name, and checks each step below. On the fixture the sampled names are `Deno Deploy`,
`Digital Garden`, `LazyVim` and `Sourdough Starter`, none of which has a file.

| Step | Keys / request | Result |
| --- | --- | --- |
| Completion offers the page | `textDocument/completion` after `[[Deno` | pass — 4 / 4 names |
| The item says `linked, no file yet` | the item's `detail` | pass — 4 / 4 names |
| Accepting writes the link | apply the item's text edit → `- [[Deno Deploy]]` | pass — 4 / 4 names |
| Definition opens the page's file | `vim.lsp.buf.definition()` → `pages/Deno Deploy.md`, not yet on disk | pass — 4 / 4 names |

A step passes when every sampled name passes it; a fail names the missed names. `--check` exits 1
on any fail. The results above are from `mise run lsp:journeys` on the fixture garden with the
release `lsg` built from this checkout (0.0.114, commit `a08609d`), in headless Neovim; see the
report for the latest.

## Next known gaps

- The other workflows [#1004](https://github.com/codekiln/logseq-gardener/issues/1004) proposal C
  lists — write today's journal with `:LsgJournal`, tag a page, a block reference, a TODO, follow a
  link, rename a page — each as another `tests/journeys/*.lua`.
- Running the journeys in CI on the pinned encode garden, alongside the replay
  ([Issue #1007](https://github.com/codekiln/logseq-gardener/issues/1007)).
- Sampling names of the other kinds (alias, namespace parent only, tag only) once journeys need them.
