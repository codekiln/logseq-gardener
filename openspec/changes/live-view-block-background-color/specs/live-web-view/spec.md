## ADDED Requirements

### Requirement: Pick a block's background color from the block menu

In the live view, the block menu and the selection menu SHALL open with Logseq 0.10.15's row of color swatches above the heading row, as `ui/menu-background-color` draws it in [`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L78-L91) and `content.cljs` places it ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L40)): one swatch for each of `yellow`, `red`, `pink`, `green`, `blue`, `purple` and `gray`, titled with the color's name, such as "Yellow", and a Remove background button. `Up` and `Down` SHALL treat the row as one item, and `Left` and `Right` SHALL move between its buttons.

A button SHALL send the edit action `background-color` with `color` set to the swatch's color or `none`, and `lines`, the first lines of the other selected blocks. The edit request SHALL refuse any other `color`. It SHALL change every selected block in one `workspace/applyEdit`, as Logseq's `set-block-property!` and `batch-add-block-property!` change a Markdown block:

- a color SHALL replace the value of the block's `background-color::` line, or add `background-color:: <color>` after the block's last property line;
- `none` SHALL remove the block's `background-color::` line.

When no block changes, the answer SHALL be `landed` without an edit. A line that starts no block SHALL make the answer `stale`.

The row edits blocks of a page the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Color a block

- **WHEN** the buffer holds `- first\n- second\n` and the person right-clicks the bullet of `- second` and chooses the yellow swatch
- **THEN** Neovim is asked for one edit and its buffer holds `- first\n- second\n  background-color:: yellow\n`

#### Scenario: Change a block's color

- **WHEN** the block holds `- second\n  background-color:: red\n  id:: <uuid>` and the person chooses blue
- **THEN** the block holds `- second\n  background-color:: blue\n  id:: <uuid>`

#### Scenario: Remove the color from the selection

- **WHEN** the selected blocks are `- a` with `background-color:: red` and `- b` with `background-color:: green`, and the person right-clicks the selection and chooses Remove background
- **THEN** one edit leaves `- a` and `- b` with no `background-color::` line

#### Scenario: Nothing to change

- **WHEN** the only selected block holds `background-color:: yellow` and the request asks for `yellow`
- **THEN** the answer is `landed` and no edit is sent
