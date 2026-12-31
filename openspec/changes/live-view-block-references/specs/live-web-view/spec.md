## ADDED Requirements

### Requirement: Reference a block with `((` in the block editor

The live view's block editor SHALL offer block references after `((`, as Logseq 0.10.15 starts the block search on `((` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L657-L658)), shows each matching block whole in the menu ([`block-search-auto-complete`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L178-L225)), and gives a chosen block an `id::` property when it has none (`block-on-chosen-handler` in [`handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs)). Block references make no page, so the page cases of the Logseq parity rule don't apply.

The browser SHALL ask `/_lsg/live/complete` after a change when the text before the caret on its line holds `((`. `lsg lsp` SHALL answer with the block items `textDocument/completion` gives at the caret, in the same order, leaving out the block being edited and its parents. Each item SHALL carry `label`, `detail`, `documentation` with the block's whole text, and `from`, `to` and `text`, where `text` is the block's id followed by `))`. An item for a block without an `id::` SHALL also carry `write`, which names the block's file, the start of its bullet in the buffer text, its first line and the new id.

The menu SHALL show the selected item's `documentation` beside it. Choosing an item SHALL write its `text` into the editor only, and the browser SHALL keep its `write`. When the editor's text goes to `/_lsg/live/edit`, the browser SHALL send the kept writes as `ids`. `lsg lsp` SHALL keep only the writes whose `((id))` the sent text holds. A kept write on the page being edited SHALL go into the same buffer edit as the block's text. A kept write on another page SHALL be written as `lsg.writeBlockId` writes an `id::` line without a reference, to the open buffer when one has the file and otherwise to the file's text. A write whose block's first line changed, or whose block already has an id, SHALL be dropped without refusing the block's edit.

#### Scenario: The menu lists blocks after `((`

- **WHEN** another page has a block `- apple pie recipe` and the person types `((apple pie` in the editor
- **THEN** the menu lists `apple pie recipe`, and the panel beside it shows the block's whole text

#### Scenario: Reference a block that has an id

- **WHEN** the chosen block has `id:: 6578a1b2-0000-4000-8000-000000000001`
- **THEN** the editor's text ends with `((6578a1b2-0000-4000-8000-000000000001))`, and the item carries no `write`

#### Scenario: Reference a block on another page that has no id

- **WHEN** the person chooses a block on `pages/Pie.md` that has no `id::`, and leaves the block
- **THEN** the block's text in the buffer holds `((uuid))` with the item's new id
- **AND** the block on `Pie` gains `id:: uuid` under its first line

#### Scenario: Reference a block on the same page that has no id

- **WHEN** the person edits the second block of a page, chooses the page's third block, which has no id, and leaves the block
- **THEN** one buffer edit writes the reference into the second block and `id:: uuid` under the third block's first line, and the edit lands

#### Scenario: A deleted reference writes no id

- **WHEN** the person chooses a block without an id, deletes the reference, and leaves the block
- **THEN** no `id::` is written

#### Scenario: The block being edited is not offered

- **WHEN** the person types `((` followed by words from the block's own text
- **THEN** the menu does not list that block or its parents
