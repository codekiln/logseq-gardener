## ADDED Requirements

### Requirement: Select blocks in the browser

The live view SHALL let a person select blocks of the page's own outline, as Logseq 0.10.15 does:

- Escape in the block editor SHALL send the text as the requirement `Edit a block from the browser` says, close the editor and, once the edit settles, select the block, as Logseq's `escape-editing` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3742-L3750)). The block SHALL be selected even when the edit does not land.
- In the block editor, Shift+Up with the caret on the text's first drawn row, and Shift+Down with the caret on its last drawn row, before the `id::` and `collapsed::` lines, SHALL do what Escape does, as Logseq's `shortcut-select-up-down` selects the block at the edge of its text ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3266-L3284)). Elsewhere in the text, the keys SHALL extend the text selection as the browser does.
- With blocks selected, Shift+Up and Shift+Down SHALL add the shown block above the first selected block or below the last one, skipping the blocks inside a collapsed block. When the selection last grew the other way and holds more than one block, the key SHALL instead drop the block added last, as Logseq's `select-block-up-down` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1249-L1285)).
- Shift+click on a block's text SHALL select every shown block from the block the selection started from to the clicked one, in page order, as Logseq's `highlight-selection-area!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1234-L1247)). With the block editor open, the range SHALL start at the edited block, after its text is sent; with nothing selected or edited, the clicked block alone SHALL be selected. A Shift+click SHALL NOT open the editor or move Neovim's cursor.
- Enter SHALL open the last selected block in the editor with the caret at the end of its text, as Logseq's `open-selected-block!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3286-L3305)).
- Escape, and a click that is not a Shift+click, SHALL clear the selection.

A selected block SHALL carry the class `selected` and the background `--ls-block-highlight-color`, as in Logseq. The keys SHALL act only while the focus is outside every text field. When a change from Neovim redraws the page, each selected block that is still on the page SHALL stay selected, and a block the change removed SHALL leave the selection.

Selecting blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Escape selects the edited block

- **WHEN** the person edits the block `second` and presses Escape
- **THEN** the buffer holds the block's new text, the editor is closed and `second` carries the class `selected`

#### Scenario: Shift+Down grows the selection

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `a` is selected, and the person presses Shift+Down twice
- **THEN** `a`, `b` and `b1` are selected

#### Scenario: A collapsed block's children are skipped

- **WHEN** `b` is collapsed with its child `b1` hidden, `b` is selected, and the person presses Shift+Down
- **THEN** `b` and `c` are selected

#### Scenario: The other direction shrinks the selection

- **WHEN** the person selected `a`, pressed Shift+Down twice, and then presses Shift+Up
- **THEN** `a` and `b` are selected

#### Scenario: Shift+Up in the middle of the text selects text

- **WHEN** the block editor holds two lines and the caret is on the second, and the person presses Shift+Up
- **THEN** the editor stays open and nothing is selected

#### Scenario: Shift+click selects a range

- **WHEN** `a` is selected and the person Shift+clicks `c`
- **THEN** `a`, `b`, `b1` and `c` are selected, and no editor opens

#### Scenario: Enter edits the last selected block

- **WHEN** `a` and `b` are selected and the person presses Enter
- **THEN** the editor opens on `b` with the caret at the end of its text

#### Scenario: Escape clears the selection

- **WHEN** blocks are selected and the person presses Escape or clicks another block
- **THEN** no block is selected

#### Scenario: The selection follows its block across a change from Neovim

- **WHEN** `c` is selected and the person adds a block above `a` in Neovim
- **THEN** `c` is still selected once the page is redrawn

### Requirement: Delete the selected blocks

With blocks selected in the live view, Backspace or Delete SHALL remove every selected block with its children, as Logseq 0.10.15's `delete-selection` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L307-L308), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1079-L1099)), and clear the selection.

The browser SHALL send one request to `/_lsg/live/edit` with `action` `remove`, the first selected block's line as `line`, the other selected blocks' lines as `lines`, and the page version it shows. `lsg lsp` SHALL remove the block on `line` and each block on `lines`, each with its children, from the text of that version, and send the result to the editor as one `workspace/applyEdit`, so Neovim records one undo step. A line in `lines` that starts no block SHALL make the edit `stale`, as `line` does. The edit SHALL be named, sent and settled as the plugin host's removal is, and SHALL leave the buffer unsaved. A `remove` without `lines` SHALL remove only the block on `line`, as before.

Once the browser draws the version that holds the removal, it SHALL open the editor on the shown block above the first removed one, with the caret at the end of its text, as Logseq's `delete-blocks!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L871-L886)). When no block is above, the browser SHALL open no editor. When the edit doesn't land, the browser SHALL report why beside the first selected block and keep the selection.

Deleting blocks changes one page's text and decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Delete a run of blocks in one undo step

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n- d\n`, `b` and `c` are selected, and the person presses Backspace
- **THEN** Neovim receives one `workspace/applyEdit`, the buffer holds `- a\n- d\n`, unsaved, and the editor opens at the end of `a`
- **AND** one `u` in Neovim brings back `b`, `b1` and `c`

#### Scenario: A selected child goes with its parent

- **WHEN** `b` and `b1` are selected and the person presses Delete
- **THEN** the buffer holds `- a\n- c\n- d\n`

#### Scenario: Delete the first block

- **WHEN** only `a` is selected and the person presses Delete
- **THEN** the buffer holds the page without `a`, and no editor opens

#### Scenario: A deletion from an older version

- **WHEN** the person types in Neovim after the browser drew the page, and then deletes the selection
- **THEN** the browser reports that the page changed, the selection stays, and Neovim receives no request
