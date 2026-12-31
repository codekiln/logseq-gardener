## Why

A site plugin in the live view can change a block's text with `host.edit`, but it can't add a block or remove one ([Issue #2168](https://github.com/codekiln/logseq-gardener/issues/2168), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). A person can't write a plugin such as a template button that adds their daily checklist under a block, or a cleanup button that removes empty blocks. Logseq 0.10.15's plugin API pairs `updateBlock` with `insertBlock` and `removeBlock` ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L681-L711)), and [Issue #2167](https://github.com/codekiln/logseq-gardener/issues/2167) has since settled how an edit that adds or removes lines is confirmed.

## What Changes

- The live plugin host gains `host.insert({ block, content, sibling, before })`, which adds a block holding `content` next to or under the named block, in the same four places Logseq's `insertBlock` uses.
- The live plugin host gains `host.remove({ block })`, which removes the named block with its children, as Logseq's `removeBlock` does.
- Both reach the Neovim buffer as one unsaved edit and settle with `landed`, `stale`, `refused` or `timeout` from Neovim's next change, as `host.edit` does. `insert` names the new block when it lands.
- An edit that only removes lines is confirmed by the line that follows the removed ones, so a removal Neovim drops settles as `stale` instead of `landed`. This also tightens Backspace on the page's first block in the live view's editor.
- The published host offers neither member, and the host API stays at version `1`.
- The Plugin Host API reference and the How To for site plugins show a plugin that adds and removes blocks; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: new requirements for inserting and removing blocks from a plugin.
- `published-plugin-host`: the Host API requirement leaves `insert` and `remove` out of the published host, as it does `edit` and `text`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`blocks.rs`, `mod.rs`, `http.rs`, `host.mjs`) and `crates/logseq-gardener-sdk/src/site/host.mjs`.
- `tests/lsp_live_view.rs` and the unit tests in `blocks.rs`.
- Docs: `lsg/Ref/Plugin-Host-API`, `lsg/How-To/Add-a-Site-Plugin`, and the Logseq-Desktop-in-Neovim audit row for plugins.
