## Why

`mise run lsp:replay` shows what `lsg lsp` misses for the names a real garden's journals write ([Issue #1005](https://github.com/codekiln/logseq-gardener/issues/1005)). It only helps when someone runs it. Running it in CI on every pull request that changes `lsg` shows a new miss in the pull request that causes it ([Issue #1007](https://github.com/codekiln/logseq-gardener/issues/1007), part of [Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004)).

## What Changes

- A CI job, `lsp-replay`, runs `mise run lsp:replay` on the encode garden commit the benchmark jobs pin, whenever the CI `changes` job says the benchmarks need to run.
- The job writes the Markdown report to the job summary and uploads the JSON results. A miss does not fail the job yet; once the misses reach zero, `--check` can make it a gate.
- `lsg/Ref/Project Checks` lists the job, and the comment in `.mise/tasks/pr/needs-benchmarks` names it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: CI replays the pinned encode garden's journals and reports the misses.

## Impact

- `.github/workflows/ci.yml` gains a job; `.mise/tasks/pr/needs-benchmarks` changes only in a comment.
- Docs page and the docs journal. No Rust code changes.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
