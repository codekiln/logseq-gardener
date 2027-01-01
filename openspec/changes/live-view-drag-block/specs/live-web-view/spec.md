## ADDED Requirements

### Requirement: Drag a block by its bullet within the page

In the live view, a person SHALL be able to drag the bullet of a block of the page's own outline and drop it on another shown block of that outline, as Logseq 0.10.15 does ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2623-L2671), [`dnd.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)).

- While the person drags over a block, the view SHALL draw a line where the blocks will land and choose the place as Logseq's `block-drag-over` does: `top` when the block is the first in its list and the pointer is within 16 pixels of the block's top, otherwise `nested` when the pointer is more than 50 pixels right of the block's left edge, otherwise `sibling`.
- The dragged blocks SHALL be the selected blocks when the dragged bullet's block is selected, and that block alone otherwise. Of the dragged blocks, only those inside no other dragged block SHALL move, each with its children, in page order.
- `top` SHALL put the blocks right before the target, at the target's level. `sibling` SHALL put them after the target and its children, at the target's level. `nested` SHALL put them before the target's other children, at the level of its children. Each moved line SHALL keep its indentation relative to its block, and the blocks SHALL keep their `id::` and other properties.
- A `nested` drop SHALL leave the target's `collapsed::` property as it is, as Logseq's `insert-blocks` does.
- A drop on a dragged block or on a block inside one SHALL change nothing, as Logseq's `move-blocks` refuses it.
- The drop SHALL send one edit request naming the shown version, the dragged blocks, the target and the place, which the server turns into one `workspace/applyEdit`, so Neovim records one undo step. An open block editor SHALL save its text first. An edit refused as `stale` SHALL be reported beside the dragged block. After the drop, no block SHALL be selected.

A block of another page, such as one in the right sidebar or in a linked reference, SHALL take no drop.

Moving blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Drop a block after another as its sibling

- **WHEN** the page holds `- a\n\t- a1\n- b\n- c\n` and the person drags `c`'s bullet onto `a`, near `a`'s left edge
- **THEN** the buffer holds `- a\n\t- a1\n- c\n- b\n`, and one undo in Neovim brings back the old text

#### Scenario: Drop a block before the first block

- **WHEN** the page holds `- a\n- b\n- c\n` and the person drags `c`'s bullet onto the top edge of `a`
- **THEN** the buffer holds `- c\n- a\n- b\n`

#### Scenario: Drop a block under another as its first child

- **WHEN** the page holds `- a\n\t- a1\n- b\n\t- b1\n` and the person drags `b`'s bullet onto `a`, more than 50 pixels right of `a`'s left edge
- **THEN** the buffer holds `- a\n\t- b\n\t\t- b1\n\t- a1\n`

#### Scenario: Drop a child out to the top level

- **WHEN** the page holds `- a\n\t- a1\n- b\n` and the person drags `a1`'s bullet onto `b`, near `b`'s left edge
- **THEN** the buffer holds `- a\n- b\n- a1\n`

#### Scenario: Drag the selection

- **WHEN** the page holds `- a\n- b\n- c\n- d\n`, `a` and `b` are selected, and the person drags `a`'s bullet onto `d`, near `d`'s left edge
- **THEN** the buffer holds `- c\n- d\n- a\n- b\n`, and no block is selected

#### Scenario: Drop inside the dragged block

- **WHEN** the page holds `- a\n\t- a1\n- b\n` and the person drags `a`'s bullet onto `a1`
- **THEN** the buffer is unchanged

#### Scenario: A block keeps its properties

- **WHEN** the page holds `- a\n- b\n  id:: 6500a0b0-0000-4000-8000-000000000001\n  collapsed:: true\n\t- b1\n` and the person drags `b`'s bullet onto `a`, more than 50 pixels right of `a`'s left edge
- **THEN** the buffer holds `- a\n\t- b\n\t  id:: 6500a0b0-0000-4000-8000-000000000001\n\t  collapsed:: true\n\t\t- b1\n`
