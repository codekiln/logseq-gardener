## ADDED Requirements

### Requirement: Paste blocks in the block editor

In the live view's block editor, a paste of plain text SHALL make blocks as Logseq 0.10.15's `paste-copied-text` does ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L118-L177)):

- Text with a line that starts, after spaces or tabs, with `-`, `*`, `+` or `#` signs and then a space, a tab or the line's end SHALL become the blocks of that outline, with their nesting kept. A `-`, `*` or `+` marker SHALL be left out of the block's text, a heading line without indentation SHALL start a block that keeps the heading, and other lines SHALL continue the block above.
- Other text with a blank line SHALL become one top-level block for each paragraph between blank lines, with each line of a paragraph a line of its block.
- Other text, text of blank lines alone, and any paste with the caret inside a code fence, SHALL go in at the caret, replacing the selection.

The browser SHALL send a paste that makes blocks as one edit request that carries the editor's text and the pasted text, so the edited block's text and every new block land in one `workspace/applyEdit` and one undo step in Neovim. The edited block SHALL keep its text, a selection included, as Logseq's block paste does, and the new blocks SHALL go, as Logseq's `paste-blocks` places them ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2013-L2078)): in place of the edited block when its text is blank, it has no `id::` line and it has no children or one block is pasted; as its first children when it has children; and otherwise right after it at its indentation. Each nesting step SHALL be a tab past the first pasted block's indentation.

`lsg lsp` SHALL report the result as it reports a text edit, and a `landed` answer SHALL name the line of the last pasted block and the page version that holds it. Once the browser has drawn that version, it SHALL open the editor on that block at the end of its text.

A paste changes blocks within one page and decides no page `lsg` knows. A page reference in pasted text makes a page as a reference typed in Neovim does, so the page cases of Logseq parity follow the requirement `Draw the page from the buffer`.

#### Scenario: Paste an outline

- **WHEN** the person edits the block `third` of `- first\n\t- child\n- second\n  continued\n- third\n` and pastes `- a\n  - b\n- c`
- **THEN** the buffer ends with `- third\n- a\n\t- b\n- c\n`, unsaved, in one undo step, and the editor opens at the end of `c`

#### Scenario: Paste paragraphs

- **WHEN** the person edits the block `third` and pastes `One line.\nStill one.\n\nTwo.`
- **THEN** the buffer ends with `- third\n- One line.\n  Still one.\n- Two.\n`

#### Scenario: Paste a single line

- **WHEN** the person edits the block `third` with the caret after `th` and pastes `ree, th`
- **THEN** the editor holds `three, third`, and no request is sent until the person leaves the editor

#### Scenario: Paste into an empty block

- **WHEN** the person edits an empty block with no children and pastes `- a\n- b`
- **THEN** the block is replaced by `- a` and `- b` at its indentation

#### Scenario: Paste into a block with children

- **WHEN** the person edits the block `first`, which has the child `child`, and pastes `- a\n- b`
- **THEN** `a` and `b` go in as the first children of `first`, before `child`, with `child`'s indentation

#### Scenario: Paste keeps text typed before it

- **WHEN** the person changes the text of `third` to `third, edited` and pastes `- a\n- b` without leaving the editor
- **THEN** the buffer holds `- third, edited\n- a\n- b\n` from that block on, from one `workspace/applyEdit`

#### Scenario: Paste inside a code fence

- **WHEN** the caret is inside a code fence in the editor and the person pastes `- a\n- b`
- **THEN** the text goes in at the caret, inside the fence
