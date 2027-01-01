## ADDED Requirements

### Requirement: Pick a block's heading from the block menu

In the live view, the block menu and the selection menu SHALL open with Logseq 0.10.15's row of heading buttons above their items, as `ui/menu-heading` draws it in [`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L1174-L1210): `H1` to `H6`, Auto heading and Remove heading, each with Logseq's title, such as "Heading 1". In the block menu, the button for the heading the block has SHALL be turned off, reading `heading::` first and then the block's `#` marks; Remove heading SHALL be turned off when the block has no heading. The selection menu SHALL turn off no button. `Up` and `Down` SHALL treat the row as one item, and `Left` and `Right` SHALL move between its buttons.

A button SHALL send the edit action `heading` with `heading` set to `1` to `6`, `auto` or `none`, and `lines`, the first lines of the other selected blocks. The edit request SHALL change every selected block in one `workspace/applyEdit`, as Logseq's `set-heading!` and `batch-set-heading!` change a Markdown block ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3822-L3885)):

- a level SHALL write that many `#` marks before the block's text, replacing marks it has, and SHALL remove its `heading::` line;
- `auto` SHALL write `heading:: true` and remove the block's `#` marks;
- `none` SHALL remove both.

A block that has the heading already, or whose first line holds no text for `#` marks, SHALL stay as it is. When no block changes, the answer SHALL be `landed` without an edit. A line that starts no block SHALL make the answer `stale`.

The row edits blocks of a page the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Make a block a heading

- **WHEN** the buffer holds `- first\n- second\n` and the person right-clicks the bullet of `- second` and chooses `H2`
- **THEN** Neovim is asked for one edit and its buffer holds `- first\n- ## second\n`

#### Scenario: Auto heading replaces the marks

- **WHEN** the block holds `- ## second` and the person chooses Auto heading
- **THEN** the block holds `- second\n  heading:: true`

#### Scenario: Remove a heading from the selection

- **WHEN** the selected blocks are `- # a` and `- b` with `heading:: true`, and the person right-clicks the selection and chooses Remove heading
- **THEN** one edit leaves `- a` and `- b`, with no `heading::` line

#### Scenario: The current heading is turned off

- **WHEN** the person right-clicks the bullet of `- ## second`
- **THEN** the menu's `H2` button is turned off and the others work

#### Scenario: Nothing to change

- **WHEN** the only selected block holds `- ## second` and the request asks for heading `2`
- **THEN** the answer is `landed` and no edit is sent
