## Context

[Issue #695 — Three CI checks fail intermittently](https://github.com/codekiln/logseq-gardener/issues/695) lists two checks that still fail now and then: the `offline-browser` assertion that no cache is left after Remove offline copies, and the `ableton-set` row of `parity:build-bench`. Neither is a required check, so each failure costs a rerun and some doubt about the next real failure.

The offline worker in [`offline-sw.js`](https://github.com/codekiln/logseq-gardener/blob/main/crates/logseq-gardener-sdk/src/site/offline-sw.js) saves each response in a queue of tasks, after the response has reached the page. Remove in [`offline.js`](https://github.com/codekiln/logseq-gardener/blob/main/crates/logseq-gardener-sdk/src/site/offline.js) unregistered the worker and deleted the cache. An unregistered worker keeps serving the pages it already controls, so a save that was still queued, or a response that arrived after Remove, opened the cache again. The browser test waits 150 ms after each page load before it chooses Remove, which on a busy runner can end before the last save. A request held two seconds by the test server reproduces the failure on every run with the old scripts.

`parity:build-bench` built each first-party plugin from a hard-linked copy of the encode garden and compared the fastest build with the fastest build of the original folder. [`key_failure`](https://github.com/codekiln/logseq-gardener/blob/main/scripts/parity/build_bench.py) already records that a copy builds a little slower than the original, and compares `:lsg/install` and `:lsg/offline` with a copy instead. On [the failing run](https://github.com/codekiln/logseq-gardener/actions/runs/46936452680/job/143659291880) the no-op plugin, built from the original folder, measured -0.0293 ms per page and `ableton-set` 0.0669.

## Goals / Non-Goals

**Goals:**

- Remove offline copies leaves no cache, however late a save arrives.
- The first-party plugin rows of `parity:build-bench` compare like with like, so the 0.05 ms budget measures the plugin.

**Non-Goals:**

- None.

## Decisions

### The worker deletes its own cache after its queue

Remove posts the garden's cache name to the registration's active worker, then unregisters the worker and deletes the cache as before. A worker that receives its own cache name sets a flag that makes every later task of its queue do nothing, and appends to the queue a step that forgets its record of stored pages and deletes the cache. A save already in progress finishes first, and the appended step removes the cache that save may have opened again. A worker of another garden ignores the message, because the name is not its own.

The next navigation the worker handles clears the flag. An unregistered worker still serves requests from the pages it controls, but Chromium sends it no navigation. When the reader chooses Save again in the same tab, Chromium revives the same worker, with the flag still set; the browser test showed that it then saved nothing until the flag was cleared. The next page the reader opens clears it, and saving goes on.

The page does not wait for the worker. The status message can appear a moment before the worker's deletion runs, and the cache is gone once the save in progress ends. A worker from an older build ignores the message, which is the old behavior.

An answer from the worker, with the page waiting for it, was the other option. It took 250 bytes of `lsg-offline.js`, whose budget is 2 KB, and it changed only when the status message appears.

### Compare each first-party plugin with the copy without a key

The first-party plugin rows use the `copy without key` build that the key rows already use, and the median over paired rounds of the plugin copy's time less the plain copy's. The per-page figure is that median divided by the number of published pages. The no-op build plugin rows keep the fastest build of the original folder, because their builds read the same folder.

## Risks / Trade-offs

- [The fix is reasoned from the code and one reproduction; nobody has seen the CI failure since] → The browser test now delays one request past Remove and fails with the old scripts on every run, so a return of the bug shows on the next run.
- [Clearing the flag on a navigation assumes that a browser sends no navigation to an unregistered worker. A browser that does would save that page and open the cache again] → That is how Remove behaved before this change, so no browser is worse off.
- [`lsg-offline.js` is now exactly 2,000 bytes, its whole `script_kb` budget] → The next change to the script has to fit by trimming, or raise the budget in the offline-reading spec.
- [The median over five paired rounds still varies by about ±0.03 ms per page on a CI runner, judging by the no-op's -0.0293] → If `ableton-set` fails again with the copy baseline, the budget or the round count needs a measured change; the next failure's log holds the paired times.

## Resolved Questions

### 1 - Does the change need a new requirement in `offline-reading`?

No. The Register and store nothing before the reader chooses requirement already says what Remove does. The change adds the order of steps and a scenario for a save still in progress.
