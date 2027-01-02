## ADDED Requirements

### Requirement: Reading a block by its uuid from a plugin

In the live web view, the host SHALL provide `host.getBlock(block, options)`, `host.getBlockProperties(block)`, `host.getPreviousSiblingBlock(block)` and `host.getNextSiblingBlock(block)`, as Logseq 0.10.15's calls of the same names do ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api/block.cljs#L11-L28), [api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L714-L758)). `block` SHALL be a block's `uuid` as a string, or a block name. A uuid SHALL find the block whose `id::` holds it, in any letter case, on any page of the garden, reading an open Neovim buffer's unsaved text. A name without a uuid SHALL find the block on its line of the page the view shows, followed to the page's latest version.

`getBlock` SHALL settle with the block in the shape `host.getPageBlocksTree` gives a block, plus `page`, `{ name, originalName }` of the page that holds it. With `options.includeChildren`, `children` SHALL hold the nested blocks; otherwise it SHALL list each child as `["uuid", uuid]`, with `null` for a child without `id::`. `getBlockProperties` SHALL settle with the block's `properties`. `getPreviousSiblingBlock` and `getNextSiblingBlock` SHALL settle with the block just before or after it under the same parent, in `getBlock`'s shape without `includeChildren`, or `null` when there is none. The text before a page's first bullet SHALL count as the first block of the page.

Each call SHALL settle with `null` when no block is found, when `block` is neither a string nor a name, or when `lsg lsp` gives no answer. A published site's host SHALL NOT provide these calls.

#### Scenario: A block on another page, by its uuid

- **WHEN** `pages/Project Alpha.md` holds a block with `id:: 6512A0F4-0000-4000-8000-000000000009` and a child, and a plugin on another page calls `host.getBlock("6512a0f4-0000-4000-8000-000000000009")`
- **THEN** the promise settles with the block's `content`, `uuid` `6512a0f4-0000-4000-8000-000000000009`, `page` `{ name: "project alpha", originalName: "Project Alpha" }`, a `block` name whose `line` is `null`, and `children` listing the child as `["uuid", null]`

#### Scenario: The children, nested

- **WHEN** a plugin calls `host.getBlock(uuid, { includeChildren: true })` for that block
- **THEN** `children` holds the child block with its own `content` and `children`

#### Scenario: A block's properties

- **WHEN** the block holds `status:: active` and a plugin calls `host.getBlockProperties(uuid)`
- **THEN** the promise settles with `{ id: "6512A0F4-0000-4000-8000-000000000009", status: "active" }`

#### Scenario: The blocks beside it

- **WHEN** the block has a block before it and none after it under the same parent, and a plugin calls `host.getPreviousSiblingBlock(uuid)` and `host.getNextSiblingBlock(uuid)`
- **THEN** the first settles with the block before it and the second with `null`

#### Scenario: Unsaved text in Neovim

- **WHEN** Neovim has the block's page open with an unsaved change to the block, and a plugin calls `host.getBlock(uuid)`
- **THEN** the promise settles with the changed text

#### Scenario: A block on the page the view shows

- **WHEN** a plugin calls `host.getBlock(name)` with a name `host.getPageBlocksTree` gave for a block of the page the view shows
- **THEN** the promise settles with the block, and its `block` name carries the block's line and the page's latest version

#### Scenario: A uuid no block has

- **WHEN** a plugin calls `host.getBlock` with a uuid no `id::` holds, or with a number
- **THEN** the promise settles with `null`
