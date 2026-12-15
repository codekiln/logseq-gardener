## Why

Questions about completion need Logseq's `[[` menu itself: Logseq's export and its search list pages the menu leaves out, and the reverse (#1038). Driving the desktop app by hand for each question is slow, and the journal replay judges lsg against a guess at what the menu shows.

## What Changes

- `mise run parity:menu --garden <path> <query>...` opens a copy of the garden in the Logseq 0.10.15 desktop app, headless, types `[[` and each query into a block, and prints the menu's items in order, marking the item that makes a new page. It writes `logseq-menu.md` and `.json` into a new `target/parity/` run directory.
- The app is the official Linux release that `scripts/parity/logseq-export/source.json` already pins, checked against its SHA-256 and cached, or Logseq.app, or `--app`.
- Logseq opens a folder through Electron's folder dialog, so the task replaces `dialog.showOpenDialog` in the app's main process with one that answers with the copy.

## Capabilities

### New Capabilities

### Modified Capabilities

- `parity-comparison-harness`: a task that reads Logseq's `[[` menu.

## Impact

`.mise/tasks/parity/menu`, `scripts/parity/logseq_menu.py`, `scripts/parity/logseq-menu/` (Node driver and lockfile with Playwright 1.60.0), and the Parity Tasks reference page. It runs outside `mise run ci`.
