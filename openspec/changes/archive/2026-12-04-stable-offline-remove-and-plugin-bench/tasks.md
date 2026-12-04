## 1. Remove offline copies

- [x] 1.1 Handle the cache's name as a message in `offline-sw.js`: stop queued tasks and delete the cache after the queue
- [x] 1.2 Post the cache's name to the active worker from Remove in `offline.js` before unregistering
- [x] 1.3 Clear the flag on the next navigation, so that Save after Remove in the same tab saves pages again
- [x] 1.4 Delay one request in `scripts/offline/browser.py` until after Remove and check that no cache is left; check that it fails with the old scripts; check that a page opened after Remove is not kept and that Save after Remove keeps the next page

## 2. First-party plugin build time

- [x] 2.1 Compare each first-party plugin with `copy without key` as the median over paired rounds in `scripts/parity/build_bench.py`
- [x] 2.2 Update the comment in `scripts/parity/budgets.toml`

## 3. Documentation and checks

- [x] 3.1 Update `lsg/Ref/Offline Options` and `lsg/Ref/Parity Tasks`
- [x] 3.2 Run `mise run offline:browser-test` several times, `mise run parity:budgets`, `mise run docs:check` and `openspec validate stable-offline-remove-and-plugin-bench --strict`
- [x] 3.3 Record the `parity:build-bench` result from CI on the pull request: [PR #810's `build-plugins` job](https://github.com/codekiln/logseq-gardener/actions/runs/47269411843/job/144828052965) measured `ableton-set` at -0.0094 ms per page, `podcast-episode` at +0.0012 and `sequence-header` at -0.0202, against a budget of 0.05
