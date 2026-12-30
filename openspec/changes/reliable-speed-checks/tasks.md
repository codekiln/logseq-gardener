## 1. Shared rules

- [x] 1.1 Add `scripts/parity/speed.py` with `interleaved`, `median_difference`, `median_ratio` and `confirm`
- [x] 1.2 Add `scripts/parity/test_speed.py`: a slow runner leaves the ratio, a random miss passes, a real slowdown fails, only what missed fails, and simulated noise rarely fails

## 2. Publication speed

- [x] 2.1 Replace `unknown_cpu_slowdown_pct` with `reference_lsg` in the `[publication]` table, with the reason in its comment
- [x] 2.2 Download and verify the reference release in `parity:publish-bench`, alternate its builds with the warm builds, record the reference time and ratio, and judge the ratio with `speed.confirm`
- [x] 2.3 Replace the recorded-row limit tests with tests of the ratio check

## 3. The other CI speed checks

- [x] 3.1 Use `speed.interleaved` and `speed.confirm` in `parity:build-bench`, measuring again only the variants that missed and their baselines, and show both measurements in the report
- [x] 3.2 Use `speed.interleaved` and `speed.confirm` for `nav_overhead_ms` in `offline:browser-test`, logging to standard error so standard output stays one JSON line
- [x] 3.3 Use `speed.confirm` in `lsp:typing`

## 4. Documentation

- [x] 4.1 Add `lsg/Ref/Speed-Checks` with the rules and a row for each CI speed check
- [x] 4.2 Rewrite the CI check section of `lsg/Ref/Publication-Speed`, and update `lsg/Ref/Parity-Tasks` and `lsg/How-To/Measure-Performance`

## 5. Verification

- [x] 5.1 On 4 processors, show that `parity:publish-bench --check` passes on a busy machine and fails with an injected delay
- [x] 5.2 Show that `parity:build-bench --offline-only` passes after a random miss and fails with an injected delay
- [x] 5.3 Run `lsp:typing` and `offline:browser-test`, and show `lsp:typing` failing both measurements under a budget it can't meet
- [ ] 5.4 See the four CI jobs pass on the pull request
