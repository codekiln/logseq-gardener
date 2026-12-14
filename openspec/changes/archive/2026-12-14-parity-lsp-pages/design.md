## Context

`scripts/parity/logseq_export.py` builds Logseq 0.10.15's export of a garden and can read the export's page list. `scripts/lsp/perf.py` starts `lsg lsp` and sends it requests. The journal replay in `scripts/lsp/replay.py` covers names that journals write; this task covers every page Logseq has.

## Goals / Non-Goals

**Goals:** list each page Logseq has that `[[` completion leaves out, grouped so the largest group of misses is easy to pick.

**Non-Goals:** checking definition and hover for every page; running in CI. A large garden's export takes minutes and the check takes minutes more.

## Decisions

- **Type the whole title.** The journal replay already measures ranking after a short prefix. Here the question is whether the server knows the page at all, so the script types the full title and accepts the page among the first ten items.
- **Group misses by why Logseq has the page.** Property keys come from the `key::` lines in the garden's files, task markers and priorities from Logseq's fixed list, block ids from the UUID form. Each group points at one fix.
- **Load `scripts/lsp/perf.py` by path.** `scripts/parity/perf.py` has the same module name, so a plain import picks the wrong file.

## Risks / Trade-offs

- An export built from an older garden commit lists pages the garden no longer has. The report names the garden commit and the export folder so a reader can tell.
