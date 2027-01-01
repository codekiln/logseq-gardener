## Why

A live view plugin names a block by its first line and the page version that line belongs to. Each edit makes a new version, so a command run on two selected blocks changes the first and then finds the second name stale: [Issue #2364](https://github.com/codekiln/logseq-gardener/issues/2364) saw this when setting `type:: book` on two blocks. Logseq names blocks by uuid, so its plugins can change each selected block in turn. The choice was between following a name through later changes and a batch form of each call. Following keeps every call as Logseq has it and also helps a plugin that awaits other work between calls. The safety the version gave stays: a name goes stale when its block's own lines changed. The design's Context compares the options.

## What Changes

- The live view's server keeps, for each page, which lines its recent changes touched, and follows a block name from an older version to the page's current version when no change since touched the named block's own lines.
- `host.edit`, `host.insert`, `host.remove`, `host.text` and the property calls send a name from an older version to the server instead of settling it as `stale` in the browser. `host.text` returns the name at the version it read.
- A name still settles as `stale` when a change touched its block, when the server no longer holds every change since the name's version, or when another editor drew the page since.
- Docs: `lsg/Ref/Plugin-Host-API`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: changes `Edits from a plugin` and `Reading a block's text` so that a name from an older version follows its block, and adds a scenario for a palette command that changes several selected blocks.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: a new `history.rs` with the change steps and the following, the page history in `mod.rs`, a `follow` field on the edit and block requests in `http.rs`, and `host.mjs`.
- Tests: Rust unit tests for following, and a plugin browser test for the two-block command.
- The Plugin Host API reference page.

## Citations

- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
