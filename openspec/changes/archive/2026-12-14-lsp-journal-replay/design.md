## Context

[Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004) lists five ways to make the parity loop find gaps like [Issue #1003](https://github.com/codekiln/logseq-gardener/issues/1003): a journal replay, a comparison with Logseq's page set, user journeys in headless Neovim, a design-thinking loop, and a spec checklist. The replay comes first because it needs no Logseq export and no Neovim, only the server and a garden.

`scripts/lsp/perf.py` already starts `lsg lsp` on a garden and speaks JSON-RPC with it through its `Server` class. CI already checks out the encode garden at a pinned commit for the `build-plugins` and `publication-speed` jobs.

On the encode garden at `b29463556`, the first run of the replay over the latest 30 journals asked about 1,204 names. Completion missed all 32 names that only links write, which is Issue #1003, and missed 28 of 1,134 pages with a file only after four characters, where many siblings share a namespace. Definition and hover missed nothing.

## Goals / Non-Goals

**Goals:**

- Measure the server against names a person wrote in a real garden, grouped so the worst gap is plain.

**Non-Goals:**

- Compare `lsg lsp`'s page set with Logseq's own export (Issue #1004 proposal B).
- Drive Neovim through journeys (Issue #1004 proposal C).
- Run the replay in CI on a pinned garden, so each pull request shows whether it changed ([Issue #1007](https://github.com/codekiln/logseq-gardener/issues/1007)). GitHub refuses a push that changes a workflow from the token the agent uses, so that part waits for codekiln.

## Decisions

- **Names from journals, typed as a person types them.** For a page name the script types its namespace and the first four characters of its last part, `[[GitP/A/Templ` for `GitP/A/Template`, because the server offers the pages beneath a typed namespace. A second request types the whole name; a miss there means the server does not know the page. For a block reference it types the first three words of the block that writes the id.
- **Found means among the first ten items in the server's order.** Items are sorted by `sortText`, as the server sets it, and a page counts when an item's label matches the name without regard to case. A block counts when an item's edit inserts the id.
- **Kinds come from the garden's files, not from the server.** A name is a journal when it is the title of a journal or has the shape of the garden's journal title format, a page with a file when a file under `pages/` has that title, then an alias, a namespace parent of a title, a name no link writes (tag only), and otherwise link only. The server's own answer would hide the gap the replay looks for.
- **Rank groups by misses times weight.** A miss with the whole name typed, or of definition, weighs 3, hover 2, and a miss after a few characters 1. The loop takes the group at the top.
- **Report first, gate later.** The task exits 0 with misses, and `--markdown` and `--json` write the report for a CI job summary. `--check` exists for when the misses reach zero.
- **Code fences, inline code and Markdown link labels hold no names.** Logseq reads no tag in `[Episode #152](https://…)`, and `lsg lsp` agrees, so the script skips link labels when it looks for tags.

## Risks / Trade-offs

- The script's own reading of links and tags is simpler than the parser. A name it reads that Logseq does not would show as a miss in every capability, as `#152` in a link label did before the script skipped labels. Such a row points at the script first.
