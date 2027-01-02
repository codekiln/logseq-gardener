## ADDED Requirements

### Requirement: Folding a block from a plugin

In the live web view, the host SHALL provide `host.setBlockCollapsed(block, flag)`, as Logseq 0.10.15's `logseq.Editor.setBlockCollapsed` does ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L718-L731), [`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L728-L739)), returning a promise. `block` SHALL be a block name, or a block's `uuid` as a string. `flag` SHALL be `true`, `false`, `'toggle'`, or an object whose `flag` holds one of them. `'toggle'` SHALL fold a block whose own lines hold `collapsed:: true` and open any other; any other value SHALL fold when it is truthy and open the block otherwise, as Logseq's `(boolean flag)` does.

The host SHALL read the block as `host.text` does, then post the block's line and the version that read returned, with the new fold, to `POST /_lsg/live/fold`, the request a click on a block's arrow sends, so that `lsg lsp` adds or removes the block's `collapsed:: true` line as it does for the arrow. The promise SHALL settle with `{ landed: true, block }` when the edit lands or the block already has the fold asked for, where `block` names the block in the version that holds the fold and keeps a `uuid` the plugin passed, and otherwise with `{ landed: false, reason }`, with `stale`, `refused` or `timeout` as `host.edit` settles them. The buffer SHALL stay unsaved. A block without children SHALL stay open when the flag folds it, and the promise SHALL settle with `landed: true`, as Logseq's `collapse-block!` folds only a block `collapsable?` accepts ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3395-L3504)). A published site's host SHALL NOT provide `setBlockCollapsed`.

Folding a block decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Fold a block

- **WHEN** a plugin calls `host.setBlockCollapsed` with the uuid of the block `Plants`, which has the child `Water`, and `true`
- **THEN** the Neovim buffer holds `collapsed:: true` after the block's properties, unsaved, the block folds in the browser, and the promise settles with `landed: true` and the block's uuid

#### Scenario: Unfold a block

- **WHEN** a plugin calls `host.setBlockCollapsed` with a block that has `collapsed:: true` and `{ flag: false }`
- **THEN** the buffer holds the block without its `collapsed::` line, and the promise settles with `landed: true`

#### Scenario: Toggle a block

- **WHEN** a plugin calls `host.setBlockCollapsed` with `'toggle'` on a block with children and no `collapsed::` line, and again with `'toggle'` once that lands
- **THEN** the first call adds `collapsed:: true` and the second removes it

#### Scenario: A block without children

- **WHEN** a plugin calls `host.setBlockCollapsed` with `true` on a block that has no children
- **THEN** the buffer is unchanged, Neovim receives no edit, and the promise settles with `landed: true`

#### Scenario: Someone typed first

- **WHEN** the person types in the block after the host read it and before the fold request reaches `lsg lsp`
- **THEN** the promise settles with `landed: false` and reason `stale`, and the person's typing stays

#### Scenario: Published host

- **WHEN** a plugin's `setup` runs on a published page
- **THEN** `host.setBlockCollapsed` is undefined
