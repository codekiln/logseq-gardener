## Why

A live view plugin that keeps state on a block, such as a page maturity plugin marking a block `status:: done`, must read the block's text with `host.text`, find the property line itself and write the whole text back with `host.edit` ([Issue #2333](https://github.com/codekiln/logseq-gardener/issues/2333), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Every such plugin repeats the same parsing, and each one can put the property where Logseq would not. Logseq 0.10.15 gives plugins `upsertBlockProperty`, `getBlockProperty` and `removeBlockProperty` for this ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L784-L792)).

## What Changes

- The live plugin host gains `host.getBlockProperty(block, key)`, `host.upsertBlockProperty(block, key, value)` and `host.removeBlockProperty(block, key)`, with Logseq's names and arguments, so a Logseq plugin's call ports unchanged apart from the block name.
- Each one reads the block with `host.text` and, for a change, writes it with `host.edit`, so a change settles as `edit` does and never overwrites typing that came first.
- A new property goes where Logseq writes it: after the block's other properties, or on the line after the block's first line when it has none, and before `collapsed::`. A property that exists keeps its line and gets the new value.
- The published host offers none of the three, and the host API stays at version `1`.
- The Plugin Host API reference documents the three calls, the audit row for plugins names them, and the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for reading, setting and removing a block's property from a plugin.
- `published-plugin-host`: the Host API requirement leaves the three property calls out of the published host, as it does `edit`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `crates/logseq-gardener-sdk/src/site/host.mjs`. No change to `lsg lsp`'s requests.
- A new Node test, `tests/live-host.test.cjs`, for the property text and the calls' results.
- Docs: `lsg/Ref/Plugin-Host-API` and the Logseq-Desktop-in-Neovim audit page for plugins.
