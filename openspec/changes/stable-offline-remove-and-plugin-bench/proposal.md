## Why

Two checks failed on a pull request that changed only the version number, and passed when the release bot rebuilt it ([Issue #695 — Three CI checks fail intermittently](https://github.com/codekiln/logseq-gardener/issues/695)). A check that fails without a cause in the change teaches everyone to rerun it, so a real failure gets rerun too.

After Remove offline copies, the browser test found the garden's cache still present. The worker saves a page after the page has loaded. A save still queued when the reader chooses Remove opens the cache again after the page deleted it, so the reader keeps copies they asked to remove.

The `ableton-set` plugin measured 0.0669 ms per page against a 0.05 budget, while the no-op plugin measured -0.0293 in the same run. The plugin's build ran on a copy of the garden and was compared with a build of the original folder, which is a little faster. The `:lsg/install` and `:lsg/offline` rows already compare two copies.

## What Changes

- Remove offline copies tells the garden's worker to stop saving. The worker deletes the cache after the saves it already started, and the page then unregisters it and deletes the cache as before. A worker from an older build gets two seconds to answer.
- `parity:build-bench` compares each first-party plugin's copy of the garden with a copy without the key, and takes the median over paired rounds, the same way as the `:lsg/install` and `:lsg/offline` rows.
- `lsg/Ref/Offline Options`, `lsg/Ref/Parity Tasks` and the comment in `scripts/parity/budgets.toml` describe both.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `offline-reading`: Remove offline copies leaves no cache behind when a save is still in progress.
- `first-party-plugins`: the build-time row is measured against a copy of the garden without the key.

## Impact

- `crates/logseq-gardener-sdk/src/site/offline.js` and `offline-sw.js`, which every site with `:lsg/offline true` publishes.
- `scripts/parity/build_bench.py`, `scripts/parity/budgets.toml`.
- Documentation under `logseq-gardener-docs/pages/`.

## Citations

- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [My/Pref/Writing/Be specific and explicit](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Writing___Be%20specific%20and%20explicit.md)
