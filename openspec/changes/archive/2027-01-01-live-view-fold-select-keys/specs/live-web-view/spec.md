## ADDED Requirements

### Requirement: Toggle a block's fold with Mod+;

`Mod+;`, Command+; on macOS and Control+; elsewhere, SHALL fold or open blocks as Logseq 0.10.15's `toggle-collapse!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3586-L3621), bound as `:editor/toggle-block-children` in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L316-L317)):

- In the block editor, the key SHALL open the block when its text holds a `collapsed::` line, and otherwise fold it when it has children, sending the text typed so far with the fold in one edit, as `Mod+Up` and `Mod+Down` do. A block without children and without a `collapsed::` line SHALL send nothing.
- With blocks selected, the first selected block's fold in the file SHALL decide: when it is folded, the key SHALL open every selected block; otherwise it SHALL fold every selected block that has children. The folds SHALL go to Neovim in one edit, and the blocks SHALL stay selected.
- With no block edited or selected, the key SHALL do nothing.

The command palette SHALL list the key as "Toggle expand/collapse" in the block editor and on a selection.

Folding decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Fold the edited block with its typed text

- **WHEN** the person edits `a`, which has a child, types ` one`, and presses `Mod+;`
- **THEN** Neovim receives one edit that writes `a one` and `collapsed:: true` under it, and the editor opens again on `a`

#### Scenario: Open the edited block

- **WHEN** the edited block's text holds `collapsed:: true` and the person presses `Mod+;`
- **THEN** Neovim receives one edit that removes the `collapsed::` line

#### Scenario: A block without children sends nothing

- **WHEN** the person edits a block with no children and presses `Mod+;`
- **THEN** Neovim receives no edit and the editor stays open

#### Scenario: The first selected block decides

- **WHEN** `a` is folded, `d` is open with a child, both are selected, and the person presses `Mod+;`
- **THEN** Neovim receives one edit that opens `a`, `d` stays open, and both stay selected

### Requirement: Select the block above or below with Alt+Up and Alt+Down

`Alt+Up` and `Alt+Down`, Option on macOS, SHALL select blocks as Logseq 0.10.15's `select-block-up-down` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1249-L1289), bound as `:editor/select-block-up` and `:editor/select-block-down` in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L295-L299)):

- In the block editor, the key SHALL send the text as Escape does, close the editor and select the block, whatever row the caret is on.
- With blocks selected, the key SHALL add the shown block above or below, or drop the block added last when the selection grew the other way, as `Shift+Up` and `Shift+Down` do.
- With no block edited or selected, the key SHALL do what the browser does.

The command palette SHALL list the keys as "Select block above" and "Select block below" in the block editor and on a selection.

Selecting blocks decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Select the edited block from any row

- **WHEN** the person edits `a`, types `!` on a second row of its text, and presses `Alt+Up`
- **THEN** the buffer holds the typed text, the editor is closed, and `a` is selected

#### Scenario: Grow and shrink the selection

- **WHEN** `a` is selected and the person presses `Alt+Down` twice and then `Alt+Up`
- **THEN** the selection grows to the two blocks below `a`, skipping the blocks inside a folded block, and then drops the block added last
