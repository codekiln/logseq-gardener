## ADDED Requirements

### Requirement: The current page and blocks

In the live web view, the host SHALL provide `host.currentPage()`, `host.currentBlock()` and `host.selectedBlocks()`, each returning a promise, as Logseq 0.10.15's `logseq.Editor.getCurrentPage`, `getCurrentBlock` and `getSelectedBlocks` do ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L528-L540), [api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L704-L712)). Each block in an answer SHALL be the name `host.block` returns for that block's element.

- `host.currentPage()` SHALL settle with the block name of the zoomed block when the view is zoomed into a block, as Logseq routes a zoom to the block's uuid. Otherwise it SHALL settle with what `host.getPage` settles with for the shown page's lower-case name, and with `null` on a view that shows no page. Which pages exist follows `Reading another page`, so the page cases of the parity rule apply there, not here.
- `host.currentBlock()` SHALL settle with the name of the block whose editor is open, or, when no editor is open, of the first selected block, as Logseq does; otherwise with `null`.
- `host.selectedBlocks()` SHALL settle with the names of the selected blocks in page order, or with `null` when no block is selected.

#### Scenario: The page shown

- **WHEN** the live view shows `pages/Project Alpha.md`, not zoomed, and a plugin calls `host.currentPage()`
- **THEN** the promise settles with the page `host.getPage("project alpha")` gives, with `name: "project alpha"`

#### Scenario: A zoomed view

- **WHEN** the view is zoomed into a block whose first line is line 5 of version 8 and a plugin calls `host.currentPage()`
- **THEN** the promise settles with `{ uuid: null, line: 5, version: 8 }`

#### Scenario: The block being edited

- **WHEN** a person edits the block whose first line is line 3 of version 8 and a plugin's palette command calls `host.currentBlock()`
- **THEN** the promise settles with `{ uuid: null, line: 3, version: 8 }`, and `host.text` with that name reads the block's saved text

#### Scenario: No editor open, blocks selected

- **WHEN** no editor is open, the blocks on lines 3 and 7 are selected, and a plugin calls `host.currentBlock()`
- **THEN** the promise settles with the name of the block on line 3

#### Scenario: Nothing edited or selected

- **WHEN** no editor is open, no block is selected, and a plugin calls `host.currentBlock()` and `host.selectedBlocks()`
- **THEN** both promises settle with `null`

#### Scenario: The selected blocks

- **WHEN** a person selects the blocks on lines 7 and 3 with Shift+Up and a plugin calls `host.selectedBlocks()`
- **THEN** the promise settles with the names of the block on line 3 and the block on line 7, in that order
