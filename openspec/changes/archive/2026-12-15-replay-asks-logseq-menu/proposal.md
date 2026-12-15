## Why

The journal replay counts a completion miss when a name is not among lsg's first ten items. Logseq's own `[[` menu lists up to 100 items, and `parity:menu` showed that Logseq also ranks the replay's prefix misses past ten in the encode garden, mostly in the order lsg gives (#1092). The replay reported 28 misses that are Logseq's behavior, not lsg's, and they hid any real miss among them.

## What Changes

- `mise run lsp:replay <garden> --logseq-menu` reads the Logseq 0.10.15 desktop app's `[[` menu, through `parity:menu`'s code, for the text typed for each completion miss after `[[` or `#[[`.
- A miss whose name Logseq's menu also leaves out of its first `--top` items is listed in a section of its own, with where Logseq's menu puts it, and is not counted as a miss. `--check` passes on such misses.
- Without the flag the replay is unchanged, so CI, which has no Logseq app, keeps its report.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: the journal replay can compare its completion misses with Logseq's menu.

## Impact

`scripts/lsp/replay.py`, `.mise/tasks/lsp/replay`, `scripts/parity/logseq_menu.py` (a reusable `read_menus`), and the Measure Performance how-to.
