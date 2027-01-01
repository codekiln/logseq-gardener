## ADDED Requirements

### Requirement: Fold and unfold blocks with Logseq's keys

In the live view of a page an editor has open, `Mod+Up` and `Mod+Down`, where Mod is Command on macOS and Control elsewhere, SHALL fold and unfold blocks of the page's own outline as Logseq 0.10.15's `collapse!` and `expand!` do ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3510-L3584)), and `t` followed by `o` within a second, outside every text field and without modifiers, SHALL act as Logseq's `toggle-open!`:

- In the block editor, `Mod+Up` SHALL send the editor's text with the action `collapse` when the block has children and its text holds no `collapsed:: true`, and `Mod+Down` SHALL send it with the action `expand` when its text holds a `collapsed::` line. `lsg lsp` SHALL give the block that text and then set its fold as the fold request does, in one edit, and the editor SHALL open again on the block at the same caret. Otherwise the key SHALL change nothing.
- The keys SHALL read a block that the view opened around Neovim's cursor, and whose file keeps `collapsed:: true`, as closed.
- With blocks selected, `Mod+Up` SHALL close each selected block that has children and is open, and `Mod+Down` SHALL open each selected block that is closed. The selection SHALL stay.
- With no block edited or selected, `Mod+Up` SHALL close every open block with children at the deepest level among the blocks a person can see, and `Mod+Down` SHALL open every closed block at the shallowest level that has one.
- `t o` SHALL open every closed block of the page when any is closed, and otherwise close every block that has children.

Each key press SHALL send one request, so Neovim records one undo step. The fold request SHALL take an optional `lines` list of the first lines of more blocks, and `lsg lsp` SHALL set the fold of the block on `line` and of each block on `lines` in one `workspace/applyEdit`, answering as for one block; a line that starts no block SHALL make the answer `stale`. The browser SHALL show why a fold did not land beside the first block, as for a click on an arrow.

The keys change block properties on a page the view already shows and decide no page that `lsg` knows, so the page cases of Logseq parity don't apply. Logseq binds the keys in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L310-L314) and [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L533-L534).

#### Scenario: Close the edited block

- **WHEN** the person edits the block `- first` of `- first\n\t- child\n`, types ` one` at its end and presses `Mod+Up`
- **THEN** Neovim is asked for one edit, its buffer holds `- first one\n  collapsed:: true\n\t- child\n`, and the editor is open on the block

#### Scenario: A block without children

- **WHEN** the person presses `Mod+Up` in the editor of a block with no children
- **THEN** nothing is sent and the editor stays open

#### Scenario: Open a selected block

- **WHEN** the block `- first\n  collapsed:: true\n\t- child\n` is selected and the person presses `Mod+Down`
- **THEN** the buffer holds `- first\n\t- child\n` and the block stays selected

#### Scenario: Mod+Down opens only the block

- **WHEN** a selected closed block has a closed child and the person presses `Mod+Down`
- **THEN** the block opens and its child keeps `collapsed:: true`

#### Scenario: Close one level at a time

- **WHEN** the page holds `- a\n\t- b\n\t\t- c\n`, nothing is selected and the person presses `Mod+Up` twice
- **THEN** the first press closes `b` and the second closes `a`

#### Scenario: Toggle every block

- **WHEN** the page holds `- a\n\t- b\n\t\t- c\n- d\n\t- e\n` with no closed block and the person presses `t` then `o`
- **THEN** one edit gives `a`, `b` and `d` the line `collapsed:: true`, and pressing `t` then `o` again removes all three lines in one edit

#### Scenario: Fold several blocks in one request

- **WHEN** the buffer holds `- a\n\t- b\n- c\n\t- d\n` at version 1 and the browser posts a fold of line 1 with `lines: [3]` and `collapsed: true`
- **THEN** the editor receives one edit that makes the text `- a\n  collapsed:: true\n\t- b\n- c\n  collapsed:: true\n\t- d\n`

#### Scenario: A key in a text field

- **WHEN** the focus is in a text field other than the block editor, such as a plugin's input, and the person types `t` then `o`
- **THEN** no block folds
