## Context

The benchmark jobs in `.github/workflows/ci.yml` check out a pinned encode garden commit and run when `.mise/tasks/pr/needs-benchmarks` prints `true`. `mise run lsp:replay` builds a release `lsg` and replays the garden's latest journals.

## Goals / Non-Goals

**Goals:** a replay report on each pull request that changes `lsg`.

**Non-Goals:** failing the job on a miss. The garden still has misses that are ranking questions, not bugs.

## Decisions

- **Reuse the pinned commit and the `changes` gate.** The replay's results then compare across pull requests, and a documentation-only pull request skips it.
- **Report in the job summary.** A reader sees the misses without downloading the artifact; the JSON stays for comparison.

## Risks / Trade-offs

- The job adds a release build to CI time on pull requests that change code. It runs in parallel with the other benchmark jobs.
