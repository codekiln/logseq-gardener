## ADDED Requirements

### Requirement: Indent and outdent blocks with a server command

The `initialize` response SHALL list `lsg.indentBlocks` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument`, `position` or `range`, `indent`, and optionally `options` with `tabSize` and `insertSpaces`. The server SHALL send no `workspace/applyEdit` for it, and SHALL answer with the edit, as Logseq 0.10.15's `indent-outdent-blocks` makes it ([core.cljs#L802-L853](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L802-L853)):

- With `indent` true, the block on the position's line, or on the range's first line, moves with its children under the block above it at the same level, as that block's last child, and that block loses its `collapsed:: true` line. With no block above at its level, nothing moves.
- With `indent` false, the block moves with its children out of its parent. Unless the garden sets `:editor/logical-outdenting? true`, the block keeps its place and the blocks after it under the same parent become its children; with that setting, the block moves after its parent's other children. A top-level block stays.
- With a range, each following block at the first block's level, under the same parent, whose first line is at or above the range's last line, moves with the first block.
- Each moved line gains or loses one tab, or `tabSize` spaces when `insertSpaces` is true.

The answer SHALL hold `start` and `end`, the first replaced line and the line after the last, counted from 0, `lines`, the new text of those lines, `line`, the line that the position's line, or the range's first line, moves to, and `moved`, the number of lines the first block moved. The answer SHALL be `null` when the line is in no block, such as on the page properties above the first block, or inside a code fence. The live view's Tab and Shift+Tab SHALL make the same edit as the command does for one block with a tab.

#### Scenario: The server offers the command

- **WHEN** a client initializes `lsg lsp`
- **THEN** `executeCommandProvider.commands` holds `lsg.indentBlocks`

#### Scenario: Indent a block with its child

- **WHEN** a client runs `lsg.indentBlocks` with `indent` true at `- Pear` in a page that reads `- Apple`, `- Pear`, `\t- Asian`
- **THEN** the answer has `start` 1 and `end` 3 and `lines` `\t- Pear` and `\t\t- Asian`, and the server sends no `workspace/applyEdit`

#### Scenario: Indent under a collapsed block

- **WHEN** a client runs `lsg.indentBlocks` with `indent` true at `- Pear` in a page that reads `- Apple`, `  collapsed:: true`, `\t- Kiwi`, `- Pear`
- **THEN** the page after the answer reads `- Apple`, `\t- Kiwi`, `\t- Pear`, and `moved` is -1

#### Scenario: Outdent with logical outdenting

- **WHEN** the garden sets `:editor/logical-outdenting? true` and a client runs `lsg.indentBlocks` with `indent` false at `\t- Kiwi` in a page that reads `- Apple`, `\t- Kiwi`, `\t- Pear`
- **THEN** the page after the answer reads `- Apple`, `\t- Pear`, `- Kiwi`, and `line` is 2

#### Scenario: Indent the blocks of a range

- **WHEN** a client runs `lsg.indentBlocks` with `indent` true on the range from `- Pear` to `- Plum` in a page that reads `- Apple`, `- Pear`, `- Plum`
- **THEN** the page after the answer reads `- Apple`, `\t- Pear`, `\t- Plum`

#### Scenario: Indent with spaces

- **WHEN** a client runs `lsg.indentBlocks` with `indent` true and `options` `{ "tabSize": 2, "insertSpaces": true }` at `- Pear` in a page that reads `- Apple`, `- Pear`
- **THEN** the page after the answer reads `- Apple`, `  - Pear`

#### Scenario: No block on the line

- **WHEN** a client runs `lsg.indentBlocks` on the page property line above the first block, or on a `- ` line inside a code fence
- **THEN** the answer is `null`
