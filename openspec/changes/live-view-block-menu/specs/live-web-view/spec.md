## ADDED Requirements

### Requirement: Open Logseq's block menu with a right-click

In the live view of a page an editor has open, a right-click on the bullet of a block of the page's own outline SHALL make that block the only selected block and open Logseq 0.10.15's block menu beside the pointer, as `block-context-menu-content` in [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L168-L300) does. A right-click anywhere else while blocks are selected SHALL open Logseq's selection menu, as `custom-context-menu-content` does. Any other right-click, such as on a block of an embed, SHALL keep the browser's own menu.

The block menu SHALL list, in this order and with a line between the groups: Open in sidebar; Copy block ref, Copy block embed, Cut, Delete selected blocks; Make a Flashcard, Toggle number list; Expand all, Collapse all. Open in sidebar SHALL be left out when the page has no right sidebar to open. The selection menu SHALL list: Cut, Delete selected blocks, Copy, Copy block ref, Copy block embed; Make a Flashcard, Toggle number list, Rotate the TODO state; Expand all, Collapse all. An item that has a key in the view SHALL show the key. `Up` and `Down` SHALL move between the items, `Enter` SHALL choose one, and `Escape` or a click outside the menu SHALL close it. The browser's script SHALL build each menu from one list of items.

The items SHALL act on the selected blocks:

- Open in sidebar SHALL show the block in the right sidebar, as a Shift-click on its bullet does.
- Copy block ref SHALL send the edit action `reference` from the block menu and `references` from the selection menu, Copy block embed SHALL send `embeds`, and each SHALL copy the answer's `text`.
- Cut, Delete selected blocks and Copy SHALL do what `Mod+X`, `Backspace` and `Mod+C` do on the selection.
- Make a Flashcard SHALL send the edit action `card`, and Toggle number list the edit action `number-list`.
- Rotate the TODO state SHALL do what `Mod+Enter` does on the selection.
- Collapse all SHALL close each selected block and every open block with children under it, and Expand all SHALL open each selected block and every closed block under it, in one fold request, as Logseq's `collapse-all!` and `expand-all!` do ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3623-L3666)).

The edit request SHALL take the actions `reference`, `references`, `embeds`, `number-list` and `card` with `lines`, the first lines of the other selected blocks, and SHALL change every block in one `workspace/applyEdit`:

- `reference`, `references` and `embeds` SHALL give each block without an `id::` line a new id, written where `lsg.writeBlockId` writes it, and the answer SHALL hold `text`: `((id))` of the request's block for `reference`, as Logseq's `copy-block-ref!` copies it; one `- ((id))` line per block, indented by level with a blank line between them, for `references`, and one `{{embed ((id))}}` per block for `embeds`, as Logseq's `copy-block-refs` and `copy-block-embeds` write them ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1016-L1064)). When every block has an id, the answer SHALL come without an edit.
- `number-list` SHALL remove `logseq.order-list-type:: number` from every block when any of them has it, and otherwise write it on every block, as `lsg.toggleNumberList` does.
- `card` SHALL add ` #card` to the end of the first line of each block that doesn't name the `card` page, as Logseq's `batch-make-cards!` does ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L780-L807)), and SHALL leave the other blocks as they are.

A line that starts no block SHALL make the answer `stale`. The browser SHALL show why an item did not land beside the first selected block, as for the selection's keys.

The menu edits blocks of a page the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Right-click a bullet

- **WHEN** the person right-clicks the bullet of the block `- first` while the block `- second` is selected
- **THEN** only `- first` is selected and the block menu opens, starting with Open in sidebar and ending with Collapse all

#### Scenario: Right-click the selection

- **WHEN** two blocks are selected and the person right-clicks the text of one of them
- **THEN** the selection menu opens, starting with Cut, and both blocks stay selected

#### Scenario: Close the menu

- **WHEN** the menu is open and the person presses `Escape`
- **THEN** the menu closes and nothing is sent

#### Scenario: Copy a reference to a block without an id

- **WHEN** the buffer holds `- first\n- second\n` and the person chooses Copy block ref on `- second`
- **THEN** Neovim is asked for one edit, its buffer holds `- first\n- second\n  id:: <new id>\n`, and the clipboard holds `((<new id>))`

#### Scenario: Copy a reference to a block with an id

- **WHEN** the block holds `id:: 6745a1b2-0000-4000-8000-000000000001` and the person chooses Copy block embed
- **THEN** no edit is sent and the clipboard holds `{{embed ((6745a1b2-0000-4000-8000-000000000001))}}`

#### Scenario: Copy references to selected blocks

- **WHEN** the blocks `- a` and its child `- b`, both with ids, are selected and the person chooses Copy block ref
- **THEN** the clipboard holds `- ((<id of a>))\n\n\t- ((<id of b>))`

#### Scenario: Make a flashcard

- **WHEN** the selected blocks are `- question` and `- old #card`, and the person chooses Make a Flashcard
- **THEN** the buffer holds `- question #card` and `- old #card`, in one edit

#### Scenario: Toggle a number list

- **WHEN** the person chooses Toggle number list on the block `- one`
- **THEN** the buffer holds `- one\n  logseq.order-list-type:: number\n`, and choosing it again removes the line

#### Scenario: Collapse all

- **WHEN** the page holds `- a\n\t- b\n\t\t- c\n- d\n\t- e\n` and the person chooses Collapse all on `a`
- **THEN** one edit gives `a` and `b` the line `collapsed:: true`, and `d` stays open

#### Scenario: Cut from the menu

- **WHEN** the person chooses Cut on the block `- first` of `- first\n\t- child\n- next\n`
- **THEN** the clipboard holds `- first\n\t- child` and the buffer holds `- next\n`
