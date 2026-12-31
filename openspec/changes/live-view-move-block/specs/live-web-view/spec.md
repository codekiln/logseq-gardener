## ADDED Requirements

### Requirement: Move a block from the block editor

In the live view's block editor, `Mod+Shift+Up` and `Mod+Shift+Down` on macOS, and `Alt+Shift+Up` and `Alt+Shift+Down` on other systems, SHALL move the block with its children as Logseq 0.10.15's `move-blocks-up-down` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L285-L289), [`core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L799)), and as Neovim's `Alt+k` and `Alt+j` do in a Logseq buffer. Each key SHALL send one edit request that carries the editor's current text, so text typed before the key lands with the move in one `workspace/applyEdit` and one undo step in Neovim.

- **Up** SHALL move the block above the block before it at the same level, with that block's children. A first child SHALL move to the end of its parent's previous sibling's children; a first child whose parent has no previous sibling, and a top-level first block, SHALL keep their place.
- **Down** SHALL move the block below the block after it at the same level, with that block's children. A last child SHALL move to the start of its parent's next sibling's children; a last child whose parent has no next sibling, and the last top-level block, SHALL keep their place.

The block SHALL keep its indentation, and the blank lines after a block SHALL stay where they are. A move that would leave the page as it is SHALL be reported `landed` without asking the editor. `lsg lsp` SHALL report the result as it reports Tab's, naming the moved block's new line and the page version that holds it, and the browser SHALL reopen the editor on the moved block, at the same place in its text, once it has drawn that version.

These keys move blocks within one page and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Move a block up past its sibling

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n` and the person presses `Mod+Shift+Up` on macOS in the editor of `b`
- **THEN** the buffer holds `- b\n\t- b1\n- a\n- c\n`, unsaved, and the editor stays on `b`

#### Scenario: Move a block down past its sibling

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n` and the person presses `Alt+Shift+Down` on Linux in the editor of `b`
- **THEN** the buffer holds `- a\n- c\n- b\n\t- b1\n`

#### Scenario: A first child moves into the previous parent

- **WHEN** the page holds `- a\n\t- a1\n- b\n\t- b1\n` and the person moves `b1` up
- **THEN** the buffer holds `- a\n\t- a1\n\t- b1\n- b\n`

#### Scenario: A last child moves into the next parent

- **WHEN** the page holds `- a\n\t- a1\n- b\n\t- b1\n` and the person moves `a1` down
- **THEN** the buffer holds `- a\n- b\n\t- a1\n\t- b1\n`

#### Scenario: The first block stays

- **WHEN** the person moves the first block of the page up
- **THEN** the buffer is unchanged, Neovim receives no request, and the editor stays on the block

#### Scenario: Text typed before the move

- **WHEN** the person changes the text of `b` to `b!` and moves it up
- **THEN** Neovim receives one `workspace/applyEdit` that both changes the text and moves the block
