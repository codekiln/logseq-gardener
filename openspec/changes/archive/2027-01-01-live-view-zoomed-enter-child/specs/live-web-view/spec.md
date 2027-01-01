## ADDED Requirements

### Requirement: Enter on the zoomed block adds its first child

In the live view's block editor, Enter on the block the view is zoomed into SHALL add the new block as that block's first child, as Logseq 0.10.15 does: `insert-new-block!` calls `insert-new-block-aux!` with `sibling? false` when `block-self-alone-when-insert?` finds that the edited block is the zoomed one ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L457-L462), [`insert-new-block!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L536-L568)).

- The browser SHALL send the split with `child: true` when the edited block is the zoomed one, and SHALL NOT send it otherwise.
- With `child`, `lsg lsp` SHALL split the block at the cursor as Enter does, and put the new block, holding the text after the cursor, before the block's other children. It SHALL do so when the block has no children, taking the block's indentation plus a tab, when the block writes `collapsed:: true`, and when the text before the cursor is blank, so no empty block goes in above.
- The new block SHALL take the indentation of the block's first child when the block has children.
- The view SHALL stay zoomed into the block and open the editor at the start of the new child.

Enter on a block inside the zoom that is not the zoomed block SHALL act as the requirement `Write an outline from the block editor` says.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Enter at the end of the zoomed block with no children

- **WHEN** the view is zoomed into `b` of `- a\n\t- b\n- c\n`, the person edits `b` with the cursor at the end, and presses Enter
- **THEN** the page reads `- a\n\t- b\n\t\t-\n- c\n`, the view stays zoomed into `b`, and the editor opens on the new empty block

#### Scenario: Enter in the middle of the zoomed block with children

- **WHEN** the view is zoomed into `b` of `- a\n  - b\n    - c\n`, the person edits `b` as `bx` with the cursor after `b`, and presses Enter
- **THEN** the page reads `- a\n  - b\n    - x\n    - c\n`

#### Scenario: Enter on a collapsed zoomed block

- **WHEN** the view is zoomed into `b`, which writes `collapsed:: true` and has the child `c`, and the person presses Enter at the end of `b`
- **THEN** the new block goes in above `c` as `b`'s first child, and `b` keeps `collapsed:: true`

#### Scenario: Enter at the start of the zoomed block

- **WHEN** the view is zoomed into `b`, and the person presses Enter with the cursor at the start of `b`
- **THEN** no block goes in above `b`; `b` keeps its properties and loses its text, and its new first child holds the text `b`

#### Scenario: Enter on a child inside the zoom

- **WHEN** the view is zoomed into `b`, the person edits its child `c` with the cursor at the end, and presses Enter
- **THEN** the new block follows `c` at `c`'s indentation, as Enter does with no zoom
