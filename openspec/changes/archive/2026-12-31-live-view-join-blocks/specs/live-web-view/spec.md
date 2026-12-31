## ADDED Requirements

### Requirement: Join blocks from the block editor

In the live view's block editor, Backspace with the cursor at the start of the text and nothing selected, and Delete with the cursor at the end of the text, or before the `id::` and `collapsed::` lines that end it, and nothing selected, SHALL join two blocks as Logseq 0.10.15's editor does ([`keydown-backspace-handler`, `keydown-delete-handler`, `delete-block!` and `delete-concat`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L825-L869)), each as one edit request that carries the editor's current text, so text typed before the key lands with it in one `workspace/applyEdit` and one undo step in Neovim. Elsewhere in the text, or with Ctrl, Alt, Meta or Shift held, the keys SHALL delete characters as in any text box.

- **Backspace** SHALL remove the block and add its text, without its property lines, to the end of the previous block the page shows, the nearest block above it that no collapsed block hides. The block's children SHALL become the children of the block above it at the same level. When the block has children, Backspace SHALL change nothing unless the block above it at the same level exists and has no children, as Logseq refuses that join. On the page's first block, Backspace SHALL remove the block only when its text is blank apart from `id::` and `collapsed::` lines, it has no children and the page has another block, and SHALL then close the editor; otherwise it SHALL change nothing.
- **Delete** SHALL remove the next block and add its text to the end of the block: the block's first child when the block has children and no `collapsed:: true`, and otherwise the block after it at the same level, whose children become the block's children. Delete SHALL change nothing when there is no such block, when that first child has children, or when the block is collapsed and the block after it has children.

The joined text SHALL be the upper block's text, without its `id::` and `collapsed::` lines, followed directly by the lower block's text. When the lower block has an `id::`, which Logseq writes when something references the block and leaves afterwards, the joined block SHALL take the lower block's `id::` and its other properties, which replace the upper block's properties of the same name, as Logseq gives the joined block the removed block's identity; the upper block's `id::` and the references to it SHALL be lost, as in Logseq. Otherwise the joined block SHALL keep the upper block's `id::` and `collapsed::`; Backspace SHALL drop the lower block's property lines, and Delete SHALL keep them as text, as Logseq does. The joined block's property lines SHALL follow its first line, and blank lines after the lower block SHALL stay.

`lsg lsp` SHALL report the result as it reports a text edit. A `landed` answer SHALL name the line of the joined block, the page version that holds it and `caret`, the place of the join in the joined block's text, counted in UTF-16 code units as the browser counts. Once the browser has drawn that version, it SHALL open the editor on the joined block with the cursor at `caret`. When the key changes nothing, the editor SHALL stay on the block with the cursor where it was.

These keys change blocks within one page and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Backspace joins the block to the one above

- **WHEN** the page holds `- first\n- second\n` and the person presses Backspace at the start of `second`
- **THEN** the buffer holds `- firstsecond\n`, unsaved, and the editor opens on `firstsecond` with the cursor after `first`

#### Scenario: Backspace removes an empty block

- **WHEN** the page holds `- first\n-\n- third\n` and the person presses Backspace in the empty block
- **THEN** the buffer holds `- first\n- third\n`, and the editor opens at the end of `first`

#### Scenario: Backspace joins to the last visible child above

- **WHEN** the page holds `- a\n\t- a1\n- b\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- a\n\t- a1b\n`

#### Scenario: Backspace skips a collapsed block's children

- **WHEN** the page holds `- a\n  collapsed:: true\n\t- a1\n- b\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- ab\n  collapsed:: true\n\t- a1\n`

#### Scenario: The children move with the joined block

- **WHEN** the page holds `- a\n- b\n\t- b1\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- ab\n\t- b1\n`

#### Scenario: Backspace refuses a join that would mix two sets of children

- **WHEN** the page holds `- a\n\t- a1\n- b\n\t- b1\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer is unchanged, Neovim receives no request, and the editor stays on `b`

#### Scenario: Backspace on the page's first block

- **WHEN** the person presses Backspace at the start of the page's first block, which holds text
- **THEN** the buffer is unchanged and the editor stays on the block

#### Scenario: Delete joins the next block

- **WHEN** the page holds `- first\n- second\n` and the person presses Delete at the end of `first`
- **THEN** the buffer holds `- firstsecond\n`, and the editor stays on it with the cursor after `first`

#### Scenario: Delete joins the first child

- **WHEN** the page holds `- a\n\t- a1\n\t- a2\n` and the person presses Delete at the end of `a`
- **THEN** the buffer holds `- aa1\n\t- a2\n`

#### Scenario: Delete on the last block

- **WHEN** the person presses Delete at the end of the page's last block
- **THEN** the buffer is unchanged and the editor stays on the block

#### Scenario: A referenced block keeps its id

- **WHEN** the page holds `- a\n  id:: 1111\n- b\n  id:: 2222\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- ab\n  id:: 2222\n`, so references to `b` find the joined block

#### Scenario: The upper block keeps its id

- **WHEN** the page holds `- a\n  id:: 1111\n- b\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- ab\n  id:: 1111\n`

#### Scenario: Text typed before Backspace

- **WHEN** the person changes the text of `second` to `2nd`, moves the cursor to the start and presses Backspace
- **THEN** Neovim receives one `workspace/applyEdit`, and the buffer holds `- first2nd\n`
