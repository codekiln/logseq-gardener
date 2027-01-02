## Why

Workers add plugin calls to the live view one pull request at a time, several at once, to close the gap with Logseq's plugin API ([Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Each such pull request edits the same few lines of the plugin host: a comment that lists every call, a one-line list of the calls the module returns, and the end of another list. Two pull requests that each add a call therefore conflict, and recent ones rebased again and again ([Issue #2573](https://github.com/codekiln/logseq-gardener/issues/2573)). Listing each call on its own line, in alphabetical order, puts two new calls on different lines, so both merge without a rebase. One file for each group of calls was the close alternative; the design compares them.

## What Changes

- The live host module's header comment stops listing its calls and points to the Plugin Host API reference instead. It tells the next worker to add a call in its alphabetical place and to put the call's tests in a test file of its own.
- The calls the live host module returns, and the properties `extend` adds, are written one name to a line in alphabetical order, under a comment that says to keep the order.
- The published host's list of the live view's calls gets the same layout, and its header stops listing them.
- A new test fails when any of these lists falls out of alphabetical order.
- No behavior changes for a plugin or a reader, beyond the order in which the host object's live calls enumerate.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement that keeps the host's live calls in alphabetical order, one to a line.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `crates/logseq-gardener-sdk/src/site/host.mjs`.
- A new test file, `tests/live-host-layout.test.cjs`.
- No docs page changes: [lsg/Ref/Plugin-Host-API](../../../logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md) already documents each call, and no reader can see the change.

## Citations

- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
