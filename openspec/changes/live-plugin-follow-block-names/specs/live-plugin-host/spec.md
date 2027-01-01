## ADDED Requirements

### Requirement: Block names follow later changes

The live view's server SHALL keep, for each page, which lines each change to its recent versions touched, found by comparing the page's text before and after the change line by line, and SHALL follow a block name from an older version to the page's current version through them, so that a name stays usable as a Logseq block's uuid does ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L603-L673)). The name's line SHALL move by the lines each change adds or removes above the block. The server SHALL answer `stale` when a change since the name's version touched the block's own lines, including text added to its end, and when it no longer holds every change since that version: after a change that replaces the whole buffer, after another editor draws the page, after the page was closed and opened again, or once more versions have passed than it keeps. It SHALL also answer `stale` when the followed line no longer starts a block, as when a code fence opened above takes it in. A block removed since the name's version SHALL leave its name stale, even when another block has the same text. Children added, changed or removed under the block SHALL leave its name usable. A change that touches the block on the line above the named block SHALL leave the named block's name usable.

Block names decide no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Change two selected blocks from one command

- **WHEN** two blocks without an `id::` are selected and a plugin's palette command calls `host.upsertBlockProperty(block, 'type', 'book')` for each name in `blocks`, awaiting each call
- **THEN** both calls settle with `landed: true`, and the Neovim buffer holds `type:: book` under each block's first line, unsaved

#### Scenario: Typing elsewhere on the page

- **WHEN** a plugin holds a name without a `uuid`, the person types in another block below it in Neovim, and the plugin calls `host.edit` with the name
- **THEN** the edit lands on the named block

#### Scenario: A child added under the block

- **WHEN** a plugin holds a name without a `uuid`, another call adds a child under that block, and the plugin then calls `host.edit` with the name
- **THEN** the edit replaces the block's own text and keeps the child

#### Scenario: Another editor drew the page

- **WHEN** a plugin holds a name without a `uuid` and another editor sharing the server opens the page and draws it
- **THEN** `host.edit` with the name settles with `landed: false` and reason `stale`

## MODIFIED Requirements

### Requirement: Edits from a plugin

In the live web view, the host SHALL provide `host.edit({ block, content })`, which asks the editor to replace the named block's own text with `content`, and returns a promise. `content` SHALL be the block's text without its bullet or indentation, with its continuation lines and property lines and without its children. The host SHALL resolve a `uuid` to the block's current line, and the live view's server SHALL follow a name from an older version to the page's current version as the requirement "Block names follow later changes" says, settling the promise with `{ landed: false, reason: "stale" }` without sending an edit when the name can't be followed. The server SHALL then send a `workspace/applyEdit` request to the editor that made the page's latest version, naming that editor's buffer version, and settle the promise from that editor's next change to the page, following the edit's first line through that change's ranges: `{ landed: true, block }` with the block's new name when the block that starts there has the text `content`, and `{ landed: false, reason: "stale" }` when it does not. The promise SHALL settle with `{ landed: false, reason: "refused" }` when the editor refuses the request, and with `{ landed: false, reason: "timeout" }` when no change arrives within 2 seconds. The editor's `applied: true` answer alone SHALL NOT settle the promise. When no editor has the page open any more, the promise SHALL settle with `{ landed: false, reason: "stale" }`. The edit SHALL leave the buffer unsaved.

#### Scenario: An edit lands

- **WHEN** a plugin calls `host.edit` with the current name of a block and new content
- **THEN** the Neovim buffer holds the new content unsaved, the page redraws, and the promise settles with `landed: true` and the block's new name

#### Scenario: A name from an older version

- **WHEN** a plugin calls `host.edit` with a name that has no `uuid`, and the person has since typed in that block in Neovim
- **THEN** the promise settles with `landed: false` and reason `stale`, Neovim receives no request, and the typing stays

#### Scenario: A name from before another block's edit

- **WHEN** a plugin calls `host.edit` with a name that has no `uuid`, and since that name's version only a block above it has gained a line
- **THEN** the edit replaces the named block at its new line, one line lower, and the promise settles with `landed: true` and the block's name in the page's new version

#### Scenario: A block with an id moved

- **WHEN** a plugin holds the name of a block with an `id::`, the person adds two lines above the block, and the plugin calls `host.edit` with the old name
- **THEN** the edit replaces the block at its new line and the promise settles with `landed: true`

#### Scenario: Neovim drops the edit

- **WHEN** Neovim answers `applied: true` but its next change to the page does not hold the block with the new content
- **THEN** the promise settles with `landed: false` and reason `stale`

#### Scenario: No change arrives

- **WHEN** Neovim sends no change to the page within 2 seconds of the request
- **THEN** the promise settles with `landed: false` and reason `timeout`

### Requirement: Reading a block's text

In the live web view, the host SHALL provide `host.text(block)`, which returns a promise of the named block's own text as the editor's buffer holds it, unsaved changes included. The text SHALL be the block's text without its bullet or indentation, with its continuation lines and property lines and without its children: the text that `host.edit` replaces for that name. The host SHALL resolve a `uuid` to the block's current line and ask the live view's server for the block's text at that line and version. The server SHALL follow a name from an older version to the page's current version as the requirement "Block names follow later changes" says, and the host SHALL settle with `{ found: true, content, block }`, where `block` is `{ uuid: null, line, version }` for the line and version the server read, so that `host.edit` with it settles as `stale` after a later change to the block. The promise SHALL settle with `{ found: false, reason: "stale" }` without asking the server when a `uuid` names no block on the page, and SHALL settle with `stale` when the server can't follow the name, the line holds no block or no editor has the page open. It SHALL settle with `{ found: false, reason: "refused" }` when the server refuses the request or does not answer.

#### Scenario: Read, change part, write back

- **WHEN** a block of the page Fruit has the source `TODO Call [[Fruit]] about ((6512a0f4-0000-4000-8000-000000000002))` with a `priority:: high` property line, and a plugin reads it with `host.text`, replaces `TODO` with `DONE` and passes the result to `host.edit` with the name `host.text` returned
- **THEN** the edit lands and the Neovim buffer holds `DONE Call [[Fruit]] about ((6512a0f4-0000-4000-8000-000000000002))` with the `priority:: high` line, every other character unchanged

#### Scenario: Unsaved text

- **WHEN** the person types in a block in Neovim without saving, and a plugin then reads the block with its name from the change event
- **THEN** `content` holds the typed text, not the text in the file

#### Scenario: A name from an older version

- **WHEN** a plugin calls `host.text` with a name that has no `uuid` from version 12, and version 13 added a line to the block above it
- **THEN** the promise settles with `found: true`, the block's text and the name with the block's line in version 13 and the version 13

#### Scenario: A block with an id moved

- **WHEN** a plugin holds the name of a block with an `id::`, the person adds a line above the block, and the plugin calls `host.text` with the old name
- **THEN** the promise settles with `found: true`, the block's text and the name `{ uuid: null }` with the block's new line and the page's current version

#### Scenario: Typing between the read and the edit

- **WHEN** a plugin reads a block that has an `id::`, the person then types in that block, and the plugin calls `host.edit` with the name `host.text` returned
- **THEN** the promise settles with `landed: false` and reason `stale`, Neovim receives no request, and the typing stays

### Requirement: Inserting a block from a plugin

In the live web view, the host SHALL provide `host.insert({ block, content, sibling, before })`, which asks the editor to add a new block holding `content` next to or under the named block, and returns a promise. `content` SHALL have the form `host.edit` takes. The new block SHALL go where Logseq 0.10.15's `insertBlock` puts it ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L603-L646)), with `sibling` and `before` `false` when left out: after the named block and its children when `sibling` is true; right before the named block when both are true; as the named block's last child when neither is; and as its first child when only `before` is. A child SHALL take the indentation of the named block's existing children, or one tab more than the named block's when it has none, and the named block SHALL keep its text, its properties and its fold. The host SHALL name and send the edit, and settle `stale`, `refused` and `timeout`, as for `host.edit`. When the editor's next change to the page holds the new block, the promise SHALL settle with `{ landed: true, block }`, where `block` names the new block in the version that holds it, with `uuid` taken from an `id::` line in `content` or `null`. The edit SHALL leave the buffer unsaved.

#### Scenario: Add a last child

- **WHEN** a plugin calls `host.insert` with the name of a block that has one child and the content `Water the plants`, giving neither flag
- **THEN** the Neovim buffer holds `Water the plants` as the block's second child, unsaved, and the promise settles with `landed: true` and the new block's line and the page's new version

#### Scenario: Add a first child

- **WHEN** a plugin calls `host.insert` with `before: true` on a block that has children
- **THEN** the new block is the block's first child, at the indentation of the other children

#### Scenario: Add a child to a block without children

- **WHEN** a plugin calls `host.insert` with neither flag on a block indented with one tab that has no children
- **THEN** the new block follows the block's own lines, indented with two tabs

#### Scenario: Add the next sibling

- **WHEN** a plugin calls `host.insert` with `sibling: true` on a block that has children
- **THEN** the new block follows the block's last child, at the block's own indentation

#### Scenario: Add the previous sibling

- **WHEN** a plugin calls `host.insert` with `sibling: true` and `before: true`
- **THEN** the new block sits right before the named block, at its indentation

#### Scenario: Content with properties

- **WHEN** a plugin inserts the content `Call Ann` followed by the line `id:: 6512a0f4-0000-4000-8000-000000000003`
- **THEN** the new block's continuation line holds the property, and the name the promise returns has that `uuid`

#### Scenario: A name from an older version

- **WHEN** a plugin calls `host.insert` with a name that has no `uuid`, and the person has since changed that block's text in Neovim
- **THEN** the promise settles with `landed: false` and reason `stale`, and Neovim receives no request

### Requirement: Removing a block from a plugin

In the live web view, the host SHALL provide `host.remove({ block })`, which asks the editor to remove the named block with all its children, as Logseq 0.10.15's `removeBlock` does ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L668-L673)), and returns a promise. The host SHALL name and send the edit, and settle `stale`, `refused` and `timeout`, as for `host.edit`, except that the server SHALL NOT follow a name from an older version: such a name SHALL settle with `{ landed: false, reason: "stale" }` and Neovim SHALL receive no request, because the removal takes the block's children, which following doesn't protect. When the editor's next change to the page shows the removal, as the requirement "Confirming an edit that only removes lines" checks it, the promise SHALL settle with `{ landed: true }`. The edit SHALL leave the buffer unsaved.

#### Scenario: Remove a block with children

- **WHEN** a plugin calls `host.remove` with the name of a block that has two children, followed by another block
- **THEN** the Neovim buffer holds neither the block nor its children, unsaved, the following block is unchanged, and the promise settles with `landed: true`

#### Scenario: Remove the last block of a page

- **WHEN** a plugin removes the page's last block
- **THEN** the buffer ends with the block before it, and the promise settles with `landed: true`

#### Scenario: Neovim drops the removal

- **WHEN** Neovim answers `applied: true` but its next change to the page still holds the block
- **THEN** the promise settles with `landed: false` and reason `stale`

#### Scenario: A name from an older version

- **WHEN** a plugin holds a block's name without a `uuid`, the person then adds a child under that block in Neovim, and the plugin calls `host.remove` with the name
- **THEN** the promise settles with `landed: false` and reason `stale`, Neovim receives no request, and the child stays
