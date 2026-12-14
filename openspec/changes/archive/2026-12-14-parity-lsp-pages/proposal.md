## Why

The journal replay ([Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004)) checks `lsg lsp` against the names a garden's recent journals write. It cannot see a page that Logseq makes and no recent journal names, such as the page Logseq makes for each property key. `parity:logseq-export` already builds Logseq 0.10.15's own export of a garden, and that export lists every page Logseq has. Asking completion for each of those pages shows what the server leaves out, grouped by why Logseq has the page ([Issue #1013](https://github.com/codekiln/logseq-gardener/issues/1013)).

## What Changes

- `mise run parity:pages --garden <path>` builds a release `lsg`, builds Logseq's export of the garden or reuses one passed with `--export`, and runs `scripts/parity/lsp_pages.py`.
- For each page in Logseq's export, the script types `[[` and the page's title in an unsaved buffer and checks that completion offers the page among its first ten items.
- It writes `lsp-pages.md` and `lsp-pages.json` in a new `target/parity/<UTC time>/` directory, with the missed pages grouped as property keys, task markers and priorities, block ids, and other pages. `--check` exits 1 on any miss.
- `lsg/Ref/Parity Tasks` names the task and explains the report.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parity-comparison-harness`: a task checks that completion offers every page in Logseq's export of a garden.

## Impact

- New `scripts/parity/lsp_pages.py`, which uses the export code in `scripts/parity/logseq_export.py` and the `Server` class in `scripts/lsp/perf.py`, and `.mise/tasks/parity/pages`.
- Docs pages and the docs journal. No Rust code changes. The task runs outside `mise run ci`, since Logseq's export of a large garden takes minutes.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
