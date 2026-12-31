## ADDED Requirements

### Requirement: Move to the block above or below from the block editor

In the live view's block editor, `Up` and `Down` with no modifier SHALL act as Logseq 0.10.15's `keydown-up-down-handler` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2558-L2605)):

- With text selected, `Up` SHALL put the caret at the selection's start and `Down` at its end.
- Otherwise, `Up` with the caret on the text's first visual row, and `Down` on its last, SHALL send the editor's text as leaving the block does and open the editor of the previous or next block of the page's own outline that the browser shows, skipping blocks inside a closed fold and blocks without a line in the page, such as the blocks of an embed. The new editor SHALL open once the page version that holds the edit is drawn, with the caret on the last line of the block above, or the first line of the block below, at the column the caret had in its own line, or at that line's end when the line is shorter. While Neovim's following switch is on, Neovim's cursor SHALL move to the new block, as a click on the block moves it. An edit that doesn't land SHALL show its result beside its block, and no editor SHALL open.
- With no such block, `Up` SHALL put the caret at the start of the text and `Down` at the end of the text Logseq's editor shows, before the `id::` and `collapsed::` lines.
- On any other row, the keys SHALL move the caret a row, as a textarea does.

While the block editor's completion menu is open, the keys move in the menu instead, as in Logseq. A row is a line as the browser draws it, so a long line that wraps has several rows. The last row is the last before the `id::` and `collapsed::` lines at the end of the block, which Logseq's editor hides, so `Down` on the block's own text leaves a block that has them. These keys move between blocks of one page and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Down on the last row opens the next block

- **WHEN** the page holds `- first\n- second\n` and the person edits `first`, types `, typed` at its end and presses `Down`
- **THEN** the Neovim buffer holds `- first, typed\n- second\n`, unsaved, the editor of `second` is open, and Neovim's cursor is on `second`

#### Scenario: Up keeps the column

- **WHEN** the page holds `- first line\n  more\n- second\n` and the person presses `Up` with the caret after `se` in `second`
- **THEN** the editor of the first block is open with the caret after `mo` on its last line, `more`

#### Scenario: A folded block is skipped

- **WHEN** the page holds `- a\n  collapsed:: true\n\t- a1\n- b\n` with `a` folded in the browser, and the person presses `Up` in the editor of `b`
- **THEN** the editor of `a` opens

#### Scenario: Down leaves a block with a collapsed:: line

- **WHEN** the editor of `a` holds `a\ncollapsed:: true` and the person presses `Down` with the caret on `a`
- **THEN** the editor of the next shown block opens

#### Scenario: Down into a child block

- **WHEN** the page holds `- b\n\t- b1\n` and the person changes `b` to `b, typed` and presses `Down`
- **THEN** the buffer holds `- b, typed\n\t- b1\n` and the editor of `b1` is open

#### Scenario: The first block has nowhere to go

- **WHEN** the person presses `Up` on the first row of the page's first block, with the caret after its third character
- **THEN** the editor stays open with the caret at the start of the text, and Neovim receives no request

#### Scenario: A row inside a wrapped line

- **WHEN** the first line of a block wraps onto a second row and the person presses `Up` with the caret on that second row
- **THEN** the caret moves to the first row and the editor stays on the block

#### Scenario: A selection collapses

- **WHEN** text is selected in the editor and the person presses `Down`
- **THEN** the caret is at the selection's end and the editor stays on the block
