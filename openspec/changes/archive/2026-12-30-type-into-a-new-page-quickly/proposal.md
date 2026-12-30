## Why

When codekiln starts a new page in their large garden, the first character they type and the first `[[` menu after it lag. On 2026-12-29, on logseq-encode-garden with main at `c6c842b5`, the first character took about 75 ms to apply and the first page name completion about 230 ms; every later keystroke took 2 ms or less ([Issue #1213](https://github.com/codekiln/logseq-gardener/issues/1213)). The first keystroke gives the page its title, and the language server then rebuilt every page name and threw away completion's list of names. The server already handles the names a buffer writes by adding them on each request instead of rebuilding the list, so the fix is to handle a buffer's title the same way, and to update the name index one page at a time. The typing check started from a page that already had a block, so it never timed this path. The design's Context has the measurements.

## What Changes

- The first character typed into a new, empty page, and the first page name completion after it, take no longer than any later keystroke.
- `mise run lsp:typing` also types into a new, empty page from its first character, and fails when a keystroke there, the change and the completion request together, takes longer than 50 ms.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the completion requirement's time budget scenario also covers typing into a new, empty page.

## Impact

- `crates/logseq-gardener-sdk/src/index/`: the name index updates one document in place, and completion's cached page names leave out what open buffers give, which each request adds.
- `scripts/lsp/typing.py` and `.mise/tasks/lsp/typing` gain the new-page case and its budget.
- No change to any key, command or setting.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
