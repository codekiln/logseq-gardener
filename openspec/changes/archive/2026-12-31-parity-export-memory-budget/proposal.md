## Why

Agents on this project each run under a memory limit of 1 GB, and the parity tasks build Logseq's own export of a garden, which loads the whole garden into one Node process. On logseq-encode-garden that process needs a heap of about 4 GB and died at Node's default with a V8 crash ([Issue #2078 · parity:pages runs out of memory exporting a large garden](https://github.com/codekiln/logseq-gardener/issues/2078)). The machine's managing agent decided the fix in that issue: a small fixture garden by default, sized to fit the 1 GB budget, and a full run that a person asks for, in a memory scope of its own. Raising the limit for every run was the other option; it would let any agent use several gigabytes without asking. The design's Context gives the measurements.

## What Changes

- `mise run parity:pages` checks `tests/fixtures/parity-garden` when no `--garden` is given, instead of requiring `--garden`.
- `mise run parity:logseq-export` compares the fixture garden by default, instead of the docs graph, whose comparison ran out of memory at 1 GB in Chromium.
- A new `--full` flag on both tasks checks logseq-encode-garden, or the `--garden` given, in a systemd scope of its own with `MemoryMax` from `--memory` (8G by default) and a Node heap of three quarters of it.
- Without `--full`, Logseq's export gets a Node heap of 640 MB. When the export runs out of memory, the task stops with a message that names the cause, the heap, `--full` and `--memory`, instead of a V8 crash.
- `mise run parity:perf --advanced-queries` and `--first-party`, which export the whole garden by design, run in a scope of their own, with a `--memory` flag.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parity-comparison-harness`: the export comparison and the completion page check default to the fixture garden, take `--full` for a large garden, and explain running out of memory.

## Impact

- `.mise/tasks/parity/common.py`, `logseq-export.py`, `pages.py`, `perf.py` and `test_logseq_export.py`.
- `lsg/Ref/Parity-Tasks` and `lsg/How-To/Compare-a-Build-with-Logseq` in the docs graph.
- CI runs neither task. It runs the harness's unit tests, which now cover the heap, the scope size and the failure message.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
