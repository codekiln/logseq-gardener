## ADDED Requirements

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

- **WHEN** a plugin calls `host.insert` with a name that has no `uuid` and a version older than the page's
- **THEN** the promise settles with `landed: false` and reason `stale`, and Neovim receives no request

### Requirement: Removing a block from a plugin

In the live web view, the host SHALL provide `host.remove({ block })`, which asks the editor to remove the named block with all its children, as Logseq 0.10.15's `removeBlock` does ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L668-L673)), and returns a promise. The host SHALL name and send the edit, and settle `stale`, `refused` and `timeout`, as for `host.edit`. When the editor's next change to the page shows the removal, as the requirement "Confirming an edit that only removes lines" checks it, the promise SHALL settle with `{ landed: true }`. The edit SHALL leave the buffer unsaved.

#### Scenario: Remove a block with children

- **WHEN** a plugin calls `host.remove` with the name of a block that has two children, followed by another block
- **THEN** the Neovim buffer holds neither the block nor its children, unsaved, the following block is unchanged, and the promise settles with `landed: true`

#### Scenario: Remove the last block of a page

- **WHEN** a plugin removes the page's last block
- **THEN** the buffer ends with the block before it, and the promise settles with `landed: true`

#### Scenario: Neovim drops the removal

- **WHEN** Neovim answers `applied: true` but its next change to the page still holds the block
- **THEN** the promise settles with `landed: false` and reason `stale`

### Requirement: Confirming an edit that only removes lines

In the live web view, when an edit to the page only removes lines and writes none, the host SHALL settle it as `landed` only when the editor's next change holds, where the removed lines began, the line that followed them, and, when the removal reached the end of the page, only when the line before them ends the page. An edit whose written text has no final newline SHALL likewise land only when that text ends the page. This SHALL apply to every such edit, whether a plugin or the browser's block editor made it.

#### Scenario: Backspace removes the first block

- **WHEN** the person presses Backspace in the page's emptied first block and Neovim applies the removal
- **THEN** the edit settles with `landed`

#### Scenario: A page without a final newline

- **WHEN** a plugin removes the last block of a page whose text has no final newline, and Neovim's next change leaves the block in place
- **THEN** the edit settles with `landed: false` and reason `stale`

#### Scenario: A dropped removal

- **WHEN** an edit removes a block and Neovim's next change to the page leaves that block in place
- **THEN** the edit settles with `landed: false` and reason `stale`
