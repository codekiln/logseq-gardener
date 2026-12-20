## MODIFIED Requirements

### Requirement: Outline editing keys in a Logseq graph buffer

Unless the option `editing` is `false`, a `markdown` buffer in a Logseq graph SHALL:

- write `- ` at the start of each new line that Enter, `o` or `O` opens, through `comments` holding `b:-` and `formatoptions` holding `r` and `o`;
- indent each new line from Enter, `o` or `O` through `indentexpr`:
  - after a block whose children are in a closed fold, at the folded block's indent, as Logseq's Enter does on a collapsed block;
  - after a block whose children are showing, at its first child's indent, so the new block becomes the block's first child, as Logseq 0.10.15's Enter does on a block with children ([editor.cljs#L428-L453](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L428-L453));
  - anywhere else, at the indent of the line the cursor was on;
- open the new block after a block's last line, above its first child, when the person presses `o` on any line of the block or Enter at the end of its first line. The block keeps its properties and any other lines under its first line, as Logseq 0.10.15's Enter keeps a block's built-in properties on it ([editor.cljs#L298-L320](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L298-L320));
- repeat that `o` with `.` on another block, opening the new block after that block's last line with the same text, without a repeat plugin; a count on `.` replaces the count of `o`;
- open `count` new blocks after the block's last line for `o` with a count, one below the other at the first new block's level, and undo them with one `u`;
- split the block at the cursor on Enter inside a line, and add a line to the block on Enter at the end of a later line;
- indent with tabs, as Logseq writes blocks, through `noexpandtab` and `shiftwidth=0`;
- indent with `<Tab>` and outdent with `<S-Tab>` the cursor's block with its children in insert and normal mode, and the selected blocks in visual mode, as Logseq 0.10.15's Tab and Shift+Tab do on the block being edited and on a selected block ([editor.cljs#L2834-L2847](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2834-L2847)); while a snippet is active, insert-mode `<Tab>` jumps to the snippet's next field, and while sidekick.nvim shows an edit suggestion, normal-mode `<Tab>` jumps to or applies that suggestion;
- in normal mode, repeat `<Tab>` or `<S-Tab>` for a count, undo the moves with one `u`, and repeat them with `.` on another block, without a repeat plugin; a count on `.` replaces the count of the key;
- map normal-mode `<C-i>` to Neovim's jump forward, so `<C-i>` jumps forward in a terminal that sends `<C-i>` and `<Tab>` as different keys;
- leave `>>` and `<<` as Neovim's one-line shift;
- move the cursor's block with its children past the block before it with `<A-k>` and past the block after it with `<A-j>`, in normal, insert and visual mode, as Logseq's `mod+shift+up` and `mod+shift+down` do;
- leave Vim's insert-mode `<C-d>` and `<C-u>` as they are, so after Enter `<C-d>` outdents the new block and `<C-u>` deletes its `- `;
- wrap a block with `gq` at spaces outside links, block references, macros and inline code.

A line in a code fence or above the first block SHALL keep the key's LazyVim meaning. When blink.cmp is installed, its insert-mode `<Tab>` and `<CR>` SHALL fall back to the Logseq graph's `<Tab>` and `<CR>` when blink.cmp has nothing to do.

#### Scenario: A new block under a block with children

- **WHEN** the cursor is on a top-level block with one child, and the user presses `o` and types `New`
- **THEN** `- New` sits one tab deeper as the block's first child, and the old child sits below `- New` at the same depth

#### Scenario: A new block after a block without children

- **WHEN** the cursor is on a block with no children, and the user presses `o`
- **THEN** the new block is at the same level as that block

#### Scenario: A new block after a closed fold

- **WHEN** the cursor is on a top-level block whose children are in a closed fold, and the user presses `o`
- **THEN** the new block comes after the children, at the top level

#### Scenario: A new block after a block's properties

- **WHEN** the cursor is on a top-level block followed by the property line `id:: 1234` and a child, and the user presses `o` and types `New`
- **THEN** `- New` sits after the `id:: 1234` line, one tab deeper, as the block's first child, and `id:: 1234` stays on the block

#### Scenario: Repeat o on another block with properties

- **WHEN** the user presses `o` on `- Apple`, which has the property line `id:: 1`, types `Quince` and presses Escape, then moves to `- Plum`, which has the property line `id:: 2` and a child, and presses `.`
- **THEN** `- Quince` sits after the `id:: 2` line as the first child of `- Plum`, `id:: 2` stays on `- Plum`, and `u` removes only that new block

#### Scenario: o with a count on a block with properties

- **WHEN** the cursor is on a top-level block followed by the property line `id:: 1` and a child, and the user presses `2o`, types `Quince` and presses Escape
- **THEN** two `- Quince` blocks sit after the `id:: 1` line, each one tab deeper, and one `u` removes both

#### Scenario: Enter at the end of the first line of a block with properties

- **WHEN** the cursor is at the end of a block's first line, the block has the property line `id:: 1234` and no children, and the user presses Enter and types `New`
- **THEN** `- New` sits after the `id:: 1234` line, at the block's level

#### Scenario: Enter inside a block's first line

- **WHEN** the cursor is inside a block's first line, before its last character, and the user presses Enter
- **THEN** the text after the cursor starts a new block right below, as Logseq's Enter splits a block

#### Scenario: Indent a block with its children

- **WHEN** the cursor is in insert mode on a top-level block with one child, after a sibling block, and the user presses `<Tab>`
- **THEN** the block and its child are each one tab deeper, under the sibling

#### Scenario: Move a block with its children

- **WHEN** the cursor is on the second of two top-level blocks, which has a child, and the user presses `<A-k>`
- **THEN** that block and its child come before the first block

#### Scenario: A code fence

- **WHEN** the cursor is on a line inside a code fence and the user presses `<A-j>`
- **THEN** the line moves down one line, as LazyVim's `<A-j>` does

#### Scenario: Indent a block in normal mode

- **WHEN** the cursor is in normal mode on a top-level block with one child, after a sibling block, and the user presses `<Tab>`
- **THEN** the block and its child are each one tab deeper, under the sibling, and the cursor stays on the same text
- **AND** `u` puts both lines back

#### Scenario: Repeat a normal-mode indent on another block

- **WHEN** the user presses `<Tab>` in normal mode on a block, moves to the next top-level block and presses `.`
- **THEN** that block also moves one tab deeper, under the block above it

#### Scenario: Outdent a block two levels

- **WHEN** the cursor is in normal mode on a block three tabs deep, the last child of its parent and of its grandparent, and the user presses `2<S-Tab>`
- **THEN** the block is one tab deep, and one `u` puts it back three tabs deep

#### Scenario: Tab on the page's properties

- **WHEN** the cursor is in normal mode on a page property above the first block, the jumplist has a newer position, and the user presses `<Tab>`
- **THEN** the cursor jumps to the newer position and the buffer is unchanged
