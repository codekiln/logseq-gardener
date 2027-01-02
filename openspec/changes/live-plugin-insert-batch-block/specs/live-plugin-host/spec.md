## ADDED Requirements

### Requirement: Inserting a tree of blocks from a plugin

In the live web view, the host SHALL provide `host.insertBatch(block, batch, options)`, which asks the editor to add a tree of new blocks next to or under the block `block` names, as Logseq 0.10.15's `logseq.Editor.insertBatchBlock` does ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L649-L665)), and returns a promise. `block` SHALL be a uuid or a name `host.block` returns. `batch` SHALL be one block or a list of blocks, each `{ content, properties, children }`, where `children` is a list of blocks of the same shape. The tree SHALL go after the block and its children, at its level, when `options.sibling` is true; after the block before it, at that block's level, when `options.sibling` and `options.before` are true, which is right before the block when it has a sibling above it, after its parent and the parent's children when it is a first child, and at the top of the page when it is the page's first block; as the block's first children when `options.sibling` is false; and, when `options.sibling` is left out or null, as the block's first children when it has children and after the block otherwise. `options.before` without `options.sibling` SHALL change nothing, as in Logseq. A top-level block SHALL take the indentation of the block's existing children, or one tab more than the block's when it has none, for children, or the block's indentation for siblings, and each level of `children` SHALL add one tab. Each block's `properties` SHALL become property lines under its first line, written as `host.upsertBlockProperty` writes one, with keys in lower case and a space in a key written as `-`, where Logseq would write a key no parser reads, and a list value written as page references joined by `, `. Without `options.keepUUID`, the host SHALL drop the `id` property from `properties` and the first `id::` line from `content`; with it, an `id` SHALL stay, a kept `id` that is not a UUID SHALL settle `{ landed: false, reason: "refused" }` without asking Neovim, as Logseq throws, and when an `id` is already on the page or appears twice in the batch, nothing SHALL change, Neovim SHALL receive no request, and the promise SHALL settle with `{ landed: false, reason: "refused" }`. The tree SHALL be one edit of the Neovim buffer, so one undo in Neovim removes all of it, and the buffer SHALL stay unsaved. The host SHALL name and send the edit, follow the name, and settle `stale`, `refused` and `timeout`, as for `host.insert`. A `batch` that holds no block, or a block whose `content` is not a string, SHALL settle `{ landed: false, reason: "refused" }` without asking Neovim. When the editor's next change holds the tree, the promise SHALL settle with `{ landed: true, blocks }`, where `blocks` names each new top-level block in the version that holds it, with `uuid` taken from its kept `id` or `null`. A published site's host SHALL NOT provide `insertBatch`.

Inserting blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Add an outline under a block

- **WHEN** the page holds `- a` with no children, and a plugin calls `host.insertBatch` with a's name, the batch `[{ content: "x", children: [{ content: "y" }] }, { content: "z" }]` and `{ sibling: false }`
- **THEN** the buffer holds `- a`, then `x` indented one tab, `y` indented two tabs and `z` indented one tab, unsaved, and the promise settles with `landed: true` and the names of `x` and `z`

#### Scenario: One undo removes the tree

- **WHEN** a plugin's `host.insertBatch` lands a tree of three blocks and the person presses `u` in Neovim
- **THEN** the buffer holds the page as it was before the call

#### Scenario: Siblings after a block with children

- **WHEN** a plugin calls `host.insertBatch` with `{ sibling: true }` on a block that has children
- **THEN** the tree follows the block's last child, at the block's level

#### Scenario: Before a block with a sibling above it

- **WHEN** a plugin calls `host.insertBatch` with `{ sibling: true, before: true }` on a block that has a sibling above it
- **THEN** the tree sits right before the block, after the sibling and its children, at the block's level

#### Scenario: Before a first child

- **WHEN** a plugin calls `host.insertBatch` with `{ sibling: true, before: true }` on a block that is its parent's first child
- **THEN** the tree follows the parent and all its children, at the parent's level

#### Scenario: Sibling left out

- **WHEN** a plugin calls `host.insertBatch` without `sibling`, once on a block with children and once on a block without
- **THEN** the first tree becomes the block's first children, and the second follows the block at its level

#### Scenario: Before alone

- **WHEN** a plugin calls `host.insertBatch` with `{ before: true }` on a block with children
- **THEN** the tree goes where it goes without `before`: the block's first children

#### Scenario: Properties become property lines

- **WHEN** a plugin inserts the block `{ content: "Read", properties: { "Due Date": "2027-01-05", tags: ["book", "[[later]]"] } }`
- **THEN** the new block's lines are `- Read`, `due-date:: 2027-01-05` and `tags:: [[book]], [[later]]`

#### Scenario: An id without keepUUID

- **WHEN** a plugin inserts a block whose `properties` hold `id` and whose `content` holds an `id::` line, without `keepUUID`
- **THEN** the new block has no `id::` line, and its name's `uuid` is `null`

#### Scenario: An id with keepUUID

- **WHEN** a plugin inserts a block whose `properties` hold an `id` no block on the page has, with `keepUUID: true`
- **THEN** the new block has that `id::` line, and its name's `uuid` is that id

#### Scenario: An id already on the page

- **WHEN** a plugin inserts a block with `keepUUID: true` and an `id` that a block on the page already has
- **THEN** the buffer is unchanged, Neovim receives no request, and the promise settles with `landed: false` and reason `refused`

#### Scenario: A name changed since it was taken

- **WHEN** a plugin holds a name without a uuid, the person then types in that block's first line in Neovim, and the plugin calls `host.insertBatch` with it
- **THEN** the promise settles with `landed: false` and reason `stale`, and Neovim receives no request
