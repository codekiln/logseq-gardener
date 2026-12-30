## Why

CI checks four speed budgets, and they fail at random by a few percent, then pass when the job runs again ([Issue #1914](https://github.com/codekiln/logseq-gardener/issues/1914)). A check that fails at random teaches agents to rerun failures, and then a real slowdown goes unnoticed. The cause is GitHub's shared runners: the same work runs faster or slower from one job to the next by more than a slowdown worth catching. The publication speed check compares a build with times recorded weeks earlier on other runners, which no allowance can fix. A wider allowance would also let real slowdowns pass. A fixed time can't settle the question, so each check compares with a reference timed on the same runner, and measures a miss again before it fails. The design's Context gives the measurements and the options considered.

## What Changes

- A shared module, `scripts/parity/speed.py`, holds the rules every CI time budget follows. It times what is checked against a reference on the same runner in alternating rounds, and a miss is measured again from scratch before it fails.
- `parity:publish-bench --check` times each corpus against a pinned `lsg` release in alternating rounds, and fails when the median ratio is over `slowdown_pct`. The recorded rows in `docs/parity/publication-speed.json` remain a history and no longer set the limit. **BREAKING** for the `[publication]` table: `unknown_cpu_slowdown_pct` gives way to `reference_lsg`.
- `parity:build-bench` measures a variant again, with the builds it compares with, before its added time fails a budget.
- `offline:browser-test` measures `nav_overhead_ms` again before it fails.
- `lsp:typing` types every case again before a completion budget fails.

## Capabilities

### New Capabilities

- `speed-checks`: the rules every time budget that CI checks follows on shared runners.

### Modified Capabilities

- `publication-speed`: the regression check compares with a pinned release timed on the same runner, and rows record that comparison.

## Impact

- `scripts/parity/speed.py` and its tests, `scripts/parity/publish_bench.py`, `scripts/parity/build_bench.py`, `scripts/offline/browser.py`, `scripts/lsp/typing.py`.
- `scripts/parity/budgets.toml`: the `[publication]` table.
- The `publication-speed` CI job downloads the reference release from GitHub, so it takes longer: each warm build is followed by a build with the reference.
- `logseq-gardener-docs/pages/lsg___Ref___Publication-Speed.md`: how the check works and when to move the reference.

## Citations

- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
- [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
