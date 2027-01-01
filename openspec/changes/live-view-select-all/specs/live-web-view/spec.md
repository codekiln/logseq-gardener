## ADDED Requirements

### Requirement: Select every block on the page

`Mod+Shift+A`, Command+Shift+A on macOS and Control+Shift+A elsewhere, SHALL select every shown block of the page's own outline in page order, as Logseq 0.10.15's `select-all-blocks!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3683-L3694)). A shown block is one inside no collapsed block, as the requirement `Select blocks in the browser` counts it for Shift+Down: a collapsed block SHALL be selected and the blocks it hides SHALL NOT.

The key SHALL work with the focus outside every text field, whether or not blocks are selected, and in the block editor, as Logseq binds it in its `global-prevent-default` group ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L343-L344)). In the block editor, the key SHALL send the text as Escape does, close the editor and, once the edit settles, select every shown block. In any other text field, the key SHALL do what the browser does.

The selection SHALL then behave as any other selection: its keys act on every selected block.

Selecting blocks decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Select every block from a selection

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `a` is selected, and the person presses `Mod+Shift+A`
- **THEN** `a`, `b`, `b1` and `c` are selected

#### Scenario: Select every block from the block editor

- **WHEN** the person edits `a`, types `!`, and presses `Mod+Shift+A`
- **THEN** the buffer holds `a!`, the editor is closed, and every block is selected

#### Scenario: A collapsed block's children stay unselected

- **WHEN** `b` is collapsed with its child `b1` hidden, nothing is selected, and the person presses `Mod+Shift+A`
- **THEN** `a`, `b` and `c` are selected and `b1` is not

#### Scenario: The selection keys act on the whole page

- **WHEN** every block is selected and the person presses Backspace
- **THEN** Neovim receives one `workspace/applyEdit` that removes every block
