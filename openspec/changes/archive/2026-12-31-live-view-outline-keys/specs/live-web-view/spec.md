## MODIFIED Requirements

### Requirement: Edit a block from the browser

In the live view, clicking the text of a block of the page's own outline, away from a link, a checkbox or a button, SHALL open an editor that holds the block's own text: its first line without the bullet and its continuation lines, without its indentation and without its children. Escape, and leaving the editor by a click elsewhere, SHALL send the text and close the editor, as Logseq 0.10.15 saves a block when the person leaves it; the editor SHALL send nothing when the text did not change. Shift+Enter SHALL add a line. Enter, Tab and Shift+Tab SHALL change the outline, as the requirement `Write an outline from the block editor` says. The browser SHALL send the edit with the block's line and the page version the page was drawn from. While an edit the browser sent has not settled, opening another block's editor SHALL wait for it to settle and for the page version that holds it to be drawn. `lsg lsp` SHALL refuse an edit whose page version is older than the page's latest, or whose editor has since closed the page, as `stale`, without asking any editor. The browser's request for a block's text SHALL name the page version in the same way. Otherwise it SHALL send a `workspace/applyEdit` request to the editor that made the page's latest version, naming that editor's buffer version, that replaces the block's own lines and keeps the block's bullet and indentation. The edit SHALL leave the buffer unsaved.

`lsg lsp` SHALL report the edit's result to the browser from that editor's next change to the buffer, following the first line the edit replaced through that change: `landed` when the buffer holds the lines the edit wrote from that line on, `stale` when it does not, `refused` when the editor answers that it did not apply the edit, and `timeout` when no change arrives within 2 seconds. An edit that would leave the buffer as it is SHALL be reported `landed` without asking the editor. The editor's `applied: true` alone SHALL NOT report the edit as landed. The browser SHALL show a result other than `landed` beside the block.

#### Scenario: An edit lands

- **WHEN** the person clicks the block `second`, changes the text to `second, edited` and presses Escape
- **THEN** the Neovim buffer holds `- second, edited` with the block's continuation lines gone, unsaved, and the browser shows the new text

#### Scenario: A click elsewhere keeps the text

- **WHEN** the person changes the text of the block `second` and clicks the block `third`
- **THEN** the buffer holds the new text of `second`, and the editor opens on `third` once the page shows the change

#### Scenario: An edit from an older version

- **WHEN** the person types in Neovim after the browser drew the page, and then sends an edit from that drawing
- **THEN** the browser shows that the edit did not land because the page changed, and Neovim receives no request

#### Scenario: Neovim drops the edit

- **WHEN** Neovim answers `applied: true` but its next change does not hold the sent text at the block's line
- **THEN** the browser reports the edit as `stale`

#### Scenario: A child block keeps its place

- **WHEN** the person edits a block that has children
- **THEN** the children keep their lines and indentation in the buffer

#### Scenario: The edit goes to the editor that changed the page last

- **WHEN** two Neovims share the server, both have `pages/Fruit.md` open, the second one changed it last, and the person edits a block in the browser
- **THEN** only the second Neovim receives the `workspace/applyEdit` request, naming its own buffer version

#### Scenario: The editor behind the version closed the page

- **WHEN** the browser drew the page from a Neovim's change, that Neovim closed the page, and the person sends an edit from that drawing
- **THEN** the browser shows that the edit did not land because the page changed, and no editor receives a request

## ADDED Requirements

### Requirement: Write an outline from the block editor

In the live view's block editor, Enter, Tab and Shift+Tab SHALL change the outline as Logseq 0.10.15's editor does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L536-L568), [`indent-outdent-blocks`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L802-L853)), each as one edit request that carries the editor's current text, so text typed before the key lands with it in one `workspace/applyEdit` and one undo step in Neovim:

- **Enter** SHALL split the block at the cursor: the block keeps the text before the cursor, and a new block holds the text after it with its leading whitespace removed. The new block SHALL be the block's first child when the block has children and no `collapsed:: true`, and SHALL otherwise follow the block and its children at the block's indentation. When the text before the cursor is blank and the text after it is not, an empty block SHALL go in above the block instead, and the block SHALL keep its text and properties. The block SHALL keep its `id::` and `collapsed::` lines, which Logseq's editor doesn't show, wherever the cursor was, and blank lines after the block SHALL stay after the new block. Enter inside a code fence SHALL add a line, as Shift+Enter does.
- **Tab** SHALL indent the block with its children under the block above it at the same level, as that block's last child, removing that block's `collapsed:: true` line, as the Neovim key does. A block with no block above it at its level SHALL keep its place.
- **Shift+Tab** SHALL outdent the block with its children when it has a parent: in place, so the blocks after it under the same parent become its children, or, with `:editor/logical-outdenting? true` in `logseq/config.edn`, after its parent's other children. A top-level block SHALL keep its place.

Each indentation step SHALL be a tab, as Logseq and the Neovim keys write it.

`lsg lsp` SHALL report the result as it reports a text edit, and a `landed` answer SHALL name the line of the block the editor opens on next and the page version that holds it: the new block, or the empty block above, after Enter; the moved block after Tab or Shift+Tab. Once the browser has drawn that version, it SHALL open the editor on that block, at the start of a new block and at the same place in the text of a moved one.

These keys change blocks within one page and decide no page `lsg` knows. A page reference typed into a new block makes a page as a reference typed in Neovim does, so the page cases of Logseq parity follow the requirement `Draw the page from the buffer`.

#### Scenario: Enter at the end of a block

- **WHEN** the person edits the block `third` of `- first\n\t- child\n- second\n  continued\n- third\n`, with the cursor at the end, and presses Enter
- **THEN** the buffer holds `- third\n-\n` at the end, unsaved, and the editor opens on the new empty block

#### Scenario: Enter in the middle of a block

- **WHEN** the person edits the block `second` with the cursor after `sec` and presses Enter
- **THEN** the buffer holds `- sec\n- ond\n  continued\n` in its place, and the editor opens at the start of `ond`

#### Scenario: Enter on a block with children

- **WHEN** the person edits the block `first`, which has the child `child`, with the cursor at the end, and presses Enter
- **THEN** the new block goes in as the first child of `first`, before `child`, with `child`'s indentation

#### Scenario: Enter at the start of a block

- **WHEN** the person edits a block `second\nid:: 1234` with the cursor at the start and presses Enter
- **THEN** an empty block goes in above it, the block keeps `id:: 1234`, and the editor opens on the empty block

#### Scenario: Enter keeps the block's id

- **WHEN** the person edits the block `a\nid:: 1234` with the cursor at the end of `a` and presses Enter
- **THEN** the buffer holds `- a\n  id:: 1234\n-\n`, so references to the block still find it

#### Scenario: Tab indents with the children

- **WHEN** the person edits the block `second` and presses Tab
- **THEN** the buffer holds `\t- second\n\t  continued\n` after `child`, and the editor stays on `second`

#### Scenario: Tab with nothing to indent under

- **WHEN** the person edits the block `first`, the first block of the page, and presses Tab
- **THEN** the buffer is unchanged, Neovim receives no request, and the editor stays on `first`

#### Scenario: Shift+Tab outdents in place

- **WHEN** the page holds `- a\n\t- b\n\t- c\n` and the person presses Shift+Tab on `b`
- **THEN** the buffer holds `- a\n- b\n\t- c\n`, so `c` becomes `b`'s child

#### Scenario: Logical outdenting

- **WHEN** `logseq/config.edn` holds `:editor/logical-outdenting? true`, the page holds `- a\n\t- b\n\t- c\n` and the person presses Shift+Tab on `b`
- **THEN** the buffer holds `- a\n\t- c\n- b\n`

#### Scenario: Text typed before Tab

- **WHEN** the person changes the text of `second` to `second!` and presses Tab
- **THEN** Neovim receives one `workspace/applyEdit` that both changes the text and indents the block
