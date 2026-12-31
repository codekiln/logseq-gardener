## ADDED Requirements

### Requirement: Indent and move the selected blocks

With blocks selected as the requirement `Select blocks in the browser` says, the live view SHALL indent, outdent and move them together, as Logseq 0.10.15 does:

- Tab and Shift+Tab SHALL indent and outdent the selected blocks with their children, as Logseq's `on-tab` runs `indent-outdent-blocks` on the selection ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L319-L324), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1765-L1773)). The blocks that move SHALL be the first selected block and each block after it at its level under the same parent, up to the last selected block, which the requirement `Write an outline from the block editor` moves for one block and Neovim's `lsg.indentBlocks` moves for a range of lines.
- `Mod+Shift+Up` and `Mod+Shift+Down` on macOS, and `Alt+Shift+Up` and `Alt+Shift+Down` elsewhere, SHALL move the same blocks together above the block before them or below the block after them, as Logseq's `move-up-down` runs `move-blocks-up-down` on the selection ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L285-L291), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1731-L1755), [`core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L800)). The blocks SHALL cross into the parent's neighbour as the requirement `Move a block from the block editor` says for one block.

Each key SHALL send one edit request naming the shown version, the first and the last selected block, which the server turns into one `workspace/applyEdit`, so Neovim records one undo step. Once the page is drawn at the version that holds the edit, the same blocks SHALL be selected at their new lines. An edit refused as `stale` SHALL be reported beside the first selected block and leave the selection as it was. When nothing can move, such as Tab on a page's first block, the page SHALL stay as it is.

Moving blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Tab indents the selection

- **WHEN** the page holds `- a\n- b\n- c\n`, `b` and `c` are selected, and the person presses Tab
- **THEN** the buffer holds `- a\n\t- b\n\t- c\n`, one undo in Neovim brings back the old text, and `b` and `c` are still selected

#### Scenario: Shift+Tab outdents the selection

- **WHEN** the page holds `- a\n\t- b\n\t- c\n`, `b` and `c` are selected, and the person presses Shift+Tab
- **THEN** the buffer holds `- a\n- b\n- c\n`

#### Scenario: A selected child moves with its parent

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `b`, `b1` and `c` are selected, and the person presses Tab
- **THEN** the buffer holds `- a\n\t- b\n\t\t- b1\n\t- c\n`

#### Scenario: The move key moves the selection up

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `b` and `c` are selected, and the person presses the move-up key
- **THEN** the buffer holds `- b\n\t- b1\n- c\n- a\n` in one undo step, and `b` and `c` are still selected

#### Scenario: The move key moves the selection down

- **WHEN** the page holds `- a\n- b\n- c\n`, `a` and `b` are selected, and the person presses the move-down key
- **THEN** the buffer holds `- c\n- a\n- b\n`

#### Scenario: Nothing above to indent under

- **WHEN** the page's first block is selected and the person presses Tab
- **THEN** the buffer is unchanged and the block is still selected

### Requirement: Copy and cut the selected blocks

With blocks selected, `Mod+C` SHALL copy them to the system clipboard as a Markdown outline, as Logseq's `shortcut-copy` copies the selection with `copy-selection-blocks` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L325-L333), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1001-L1014)). The outline SHALL hold each selected block with its children, in page order, from the text of the shown version. The lines SHALL lose the indentation of the shallowest selected block, so that block starts at the outline's left edge, and SHALL lose their `id::` lines, as Logseq's `copy-to-clipboard-without-id-property!` removes them. The outline SHALL end without a newline and without blank lines after the last block.

`Mod+X` SHALL copy the selection the same way and then remove the selected blocks as the requirement `Delete the selected blocks` says, as Logseq's `shortcut-cut` copies and then deletes the selection ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3131-L3138), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3200-L3216)). When the copy fails, nothing SHALL be removed.

The browser SHALL ask `lsg lsp` for the outline with the block text request and a list of `lines`; the request names the shown version and is refused as `stale` when Neovim has changed the page since. The keys SHALL act only while the focus is outside every text field, so the browser's own copy and cut work in the block editor and in a plugin's input.

Copying blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Mod+C copies the selection with its children

- **WHEN** the page holds `- a\n\t- b\n\t  id:: 6576e5b0-0000-4000-8000-000000000001\n\t\t- b1\n\t- c\n- d\n`, `b` and `c` are selected, and the person presses `Mod+C`
- **THEN** the clipboard holds `- b\n\t- b1\n- c`, and the buffer and the selection are unchanged

#### Scenario: Mod+X cuts the selection

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `b` is selected, and the person presses `Mod+X`
- **THEN** the clipboard holds `- b\n\t- b1`, the buffer holds `- a\n- c\n` in one undo step, and the editor opens at the end of `a`

#### Scenario: The copied outline pastes back as blocks

- **WHEN** the person cuts `b` and its child and pastes the clipboard into an empty block's editor
- **THEN** the paste makes the blocks `b` and `b1` as the requirement for pasting an outline says, once [Issue #2270](https://github.com/codekiln/logseq-gardener/issues/2270) is in
