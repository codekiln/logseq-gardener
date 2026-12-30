## Context

CI checks four time budgets on GitHub's `ubuntu-latest` runners, in the jobs `publication-speed`, `build-plugins`, `offline-browser` and `lsp-replay`. On 2026-12-29 three pull requests failed one of them and passed when run again ([Issue #1914](https://github.com/codekiln/logseq-gardener/issues/1914)).

The failed `publication-speed` runs show the cause. The check set its limit from one row recorded on 2026-11-08 for the runner's processor model, plus 20%:

| Pull request | Warm Gitpa-sized build | Warm encode garden build | Limit set by the recorded row |
| --- | --- | --- | --- |
| [#1778](https://github.com/codekiln/logseq-gardener/pull/1778), first run | 5.18 s | 27.39 s | 5.15 s and 28.45 s |
| [#1898](https://github.com/codekiln/logseq-gardener/pull/1898), first run | 6.21 s | 32.63 s | 5.15 s and 28.45 s |

Both runs had the same processor model, AMD EPYC 9V74. The second runner was about 20% slower than the first across every phase of both corpora, so the variation is between runners, not inside one build. Seven weeks of features had also slowed the build since the row was recorded. A limit set from a fixed time mixes the two, and no allowance separates them: an allowance wide enough for slow runners lets a real slowdown through.

The `build-plugins` job already compares on the same runner. It builds each variant and its baseline in alternating rounds and judges the median over the rounds of their difference ([Issue #1256](https://github.com/codekiln/logseq-gardener/issues/1256)). Its budgets are small, such as 0.05 ms per page for a first-party plugin, so the median of five rounds still misses now and then. The issue reports one miss by the `ableton-set` plugin. Measuring locally on 4 processors for this change, the `:lsg/offline` key once measured 1155 ms against its 1000 ms budget and then within budget on the next measurement.

The options from the issue, weighed:

- **More recorded rows per processor model.** This would widen the limit to the slowest row on record. A slow runner would still fail whenever it was slower than every recorded one, and the creep since the rows were recorded would still count against the build.
- **Best of more runs.** This removes slow moments inside one job, which the fastest of five warm builds already does. It can't remove a runner that is slow for the whole job, the cause above.
- **A limit from the spread of recorded runs.** This is a better allowance, but it is still an allowance: it has to be as wide as the slowest runner, which hides real slowdowns of that size.
- **A reference timed on the same runner.** A slow runner slows both builds of a round, so their ratio stays put. This is what `build-plugins` does, and it removes the cause.
- **Measure a miss again.** This removes the random misses that remain once the reference is on the same runner, and works for a budget with no reference.

## Goals / Non-Goals

**Goals:**

- Every time budget CI checks passes on a slow or busy runner when the code is no slower, and fails when the code is slower than the budget allows.
- One shared module holds the rules, so a new speed check follows them by calling the module.

**Non-Goals:**

- Make `parity:perf`'s `build_slowdown_pct` marks follow the same rules. That task runs on a contributor's own machine against a `--baseline-lsg` binary and reports rather than gates CI; it can call the module later.

## Decisions

### Every CI time budget follows two rules from `scripts/parity/speed.py`

The module gives a check four functions. `interleaved` runs the measured command and its reference once each per round. `median_difference` and `median_ratio` compare the two over paired rounds. `confirm` measures a miss again. A check judges the second measurement on its own, never pooled with the first: the completion budget includes the slowest request, and the maximum of a pooled sample only grows. A check with many variants measures again only the variants that missed and the builds they compare with, so a confirmation costs little.

Measuring once more turns a miss rate of `p` into about `p²` when the misses are random, and a real slowdown is over both times. Measuring more than once more would cost another full measurement for little gain.

### `publication-speed` compares with a pinned release

The reference for the publication speed check is a released `lsg`, named by `reference_lsg` in `[publication]`, timed in the same rounds as this build. The check fails when the median over the rounds of this build's warm time divided by the release's is over `1 + slowdown_pct / 100`. The benchmark downloads the release archive for the machine from GitHub once into `target/reference-lsg/`, checks it against its published SHA-256 and reuses it.

A pinned release, rather than the pull request's base commit, keeps catching slowdowns that add up across pull requests: each pull request may be a few percent slower, and once together they pass 20% the check fails. A base-commit reference would let each small slowdown through. A release also needs no second compilation in the job.

`slowdown_pct` stays at 20. The new comparison is tighter than the old one, which also had to absorb weeks of creep and the runner variation. A pull request that slows publication on purpose raises `slowdown_pct` with its reason, and a follow-up moves `reference_lsg` to the next release and sets `slowdown_pct` back.

The recorded rows in `docs/parity/publication-speed.json` remain a history of measured times. Each row records the reference's fastest warm time and the median ratio when the run checked speed. `unknown_cpu_slowdown_pct` goes away, because the processor model no longer matters.

### The checks that already compare on the same runner gain the second rule

`parity:build-bench`, `offline:browser-test`'s `nav_overhead_ms` and `lsp:typing` call `speed.confirm`. `lsp:typing` has no reference: its budget is a fixed time a person notices in an editor, so a slow runner can still slow it. Its budgets sit well above what CI measures, so a second measurement is enough there.

### How the change was checked

On a 20-processor Linux machine, each check ran limited to 4 processors with `taskset`, like a GitHub runner:

| Check | Situation | Result |
| --- | --- | --- |
| `parity:publish-bench --check`, Gitpa-sized | Quiet machine | Passed: warm 3.72 s, 1.006 times the release's |
| `parity:publish-bench --check`, Gitpa-sized | Two processes keeping 2 of the 4 processors busy | Passed: warm 4.92 s, 32% slower, but 0.983 times the release's. The old limit, recorded time plus 20%, would have failed |
| `parity:publish-bench --check`, Gitpa-sized | A 1-second sleep added to `lsg publish` | Failed: 1.275 times the release's, then 1.281 when measured again |
| `parity:build-bench --offline-only`, encode garden | Unchanged code | Passed after a random miss: 1155 ms over the 1000 ms budget, then within budget |
| `parity:build-bench --offline-only`, encode garden | A 1.5-second sleep only when publishing the `:lsg/offline` copy | Failed: +1674 ms, then +1254 ms |
| `lsp:typing`, encode garden | Unchanged code | Passed |
| `lsp:typing`, encode garden | Page budget set to 1 ms | Failed both measurements |
| `offline:browser-test` | Unchanged code | Passed |

`scripts/parity/test_speed.py` simulates a check whose measurements miss one time in twenty at random: fewer than one run in a hundred fails, and a check that always misses always fails.

## Risks / Trade-offs

- [The release download fails, or a machine has no release] → The download raises an error with the URL, and a machine with no release reports the speed as not checked while still checking sizes and memory.
- [A future release can't publish with the benchmark's options] → `reference_lsg` names a release that has every option the benchmark passes. A change that adds an option to the benchmark moves the reference to a release that has it.
- [A confirmation hides a slowdown that is only sometimes over budget] → The budgets have room above the normal measurement. A slowdown that is over budget only some of the time is too small for the budget to settle, and a second miss in a row still fails.
- [The job takes longer] → Each warm build is followed by a reference build, which roughly doubles the warm builds of `publication-speed`. A confirmation runs only after a miss.
