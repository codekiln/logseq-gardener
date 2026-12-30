tags:: [[Diataxis/Reference]]
see-also:: [[lsg/Ref/Publication-Speed]], [[lsg/Ref/Parity-Tasks]], [[lsg/How-To/Measure-Performance]]

- # Speed Checks
	- CI fails a pull request that makes `lsg` slower than a time budget allows. GitHub's shared runners vary in speed from one job to the next by more than a slowdown worth catching, so every speed check follows two rules, kept in [`.mise/tasks/parity/speed.py`](https://github.com/codekiln/logseq-gardener/blob/main/.mise/tasks/parity/speed.py):
		- **Compare on the same runner.** The check times what it measures against a reference on the same runner, alternating the two in rounds, and judges the median over the rounds of the difference or the ratio. A slow runner, or a slow moment on it, slows both sides of a round, so it barely changes the result.
		- **Measure a miss again before failing.** When a measurement is over budget, the check measures again from scratch and fails only when the second measurement is over budget too. A real slowdown is over both times. A random miss rarely is. The check judges the second measurement on its own, so a budget on the slowest sample stays fair. The log shows what the first measurement missed and whether the second missed too.
	- A check that fails is reporting a slowdown, and running the job again won't fix it. [Issue 1914](https://github.com/codekiln/logseq-gardener/issues/1914) explains why the checks changed: before these rules, the checks failed at random and passed when run again.
	- ## The checks
		- | CI job | Task | Budget | Reference on the same runner |
		  | --- | --- | --- | --- |
		  | `publication-speed` | `parity:publish-bench --check` | `[publication] slowdown_pct` | The release `reference_lsg`; see [[lsg/Ref/Publication-Speed]] |
		  | `build-plugins` | `parity:build-bench` | `[build_plugins]`, `[plugins.<id>] build_ms_per_page`, `[install] build_ms` and `[offline] build_ms` | The same garden built without the plugin or key |
		  | `offline-browser` | `offline:browser-test` | `[offline] nav_overhead_ms` | The same page opened without the offline worker |
		  | `lsp-replay` | `lsp:typing` | Completion time after each keystroke, in `.mise/tasks/lsp/typing.py` | None: the budget is a fixed time a person notices, so only the second rule applies |
		- The budgets are in [`docs/parity/budgets.toml`](https://github.com/codekiln/logseq-gardener/blob/main/docs/parity/budgets.toml) except the completion budget.
	- ## Add a speed check
		- Use `speed.interleaved` to alternate the measurement with its reference, `speed.median_difference` or `speed.median_ratio` to compare them, and `speed.confirm` to measure a miss again. Add a row to the table above.
