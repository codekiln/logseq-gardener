## ADDED Requirements

### Requirement: Cycle a task's marker from the block editor

In the live view's block editor, `Mod+Enter`, Command+Enter on macOS and Control+Enter elsewhere, SHALL act as Logseq 0.10.15's `cycle-todo!` does while a block is edited ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L757-L772)): the browser SHALL send the editor's text with the action `cycle`, and `lsg lsp` SHALL ask the editor that made the page version for one edit that gives the block that text and then moves the block to its next task state as `lsg.cycleTask` does, following `:preferred-workflow` and writing the `CLOCK:` line while the garden tracks time. A block whose first line holds no text that `lsg.cycleTask` marks, such as an empty line, a property or a code fence, SHALL get the garden's first marker and a space right after its bullet, as Logseq's `cycle-marker` writes the marker at the start of the editor's text.

Once the page version that holds the edit is drawn, the editor SHALL open again on the block, with the caret moved as Logseq's `compute-pos-delta-when-change-marker` moves it: by the new marker's length minus the old marker's, plus one when the block had no marker and minus one when the marker is removed, and never before the start of the text. The key changes one block's marker and decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Typed text and the marker land as one edit

- **WHEN** the page holds `- buy milk\n` in a garden with the default workflow, and the person changes the text to `buy oat milk` and presses `Mod+Enter`
- **THEN** Neovim is asked for one edit, its buffer holds `- LATER buy oat milk\n`, unsaved, and the editor is open on the block with the caret six characters further on

#### Scenario: The todo workflow

- **WHEN** the garden's `config.edn` sets `:preferred-workflow :todo` and the person presses `Mod+Enter` three times in the editor of `- buy milk`
- **THEN** the buffer holds `- TODO buy milk`, then `- DOING buy milk` with a `:LOGBOOK:` that holds an open `CLOCK:` line, then `- DONE buy milk` with that line closed

#### Scenario: DONE goes back to no marker

- **WHEN** the person presses `Mod+Enter` in the editor of `- DONE buy milk` with the caret at the end
- **THEN** the buffer holds `- buy milk` and the caret is at the end of `buy milk`

#### Scenario: An empty block becomes a task

- **WHEN** the person presses `Mod+Enter` in the editor of an empty block, in a garden with the default workflow
- **THEN** the block's line is `- LATER ` and the caret is after the space

#### Scenario: A heading keeps its marks

- **WHEN** the person presses `Mod+Enter` in the editor of `- ## plans`
- **THEN** the block's line is `- ## LATER plans`

#### Scenario: A block that opens a code fence

- **WHEN** the page holds `- ```\n  x\n  ```\n` and the person changes `x` to `x y` and presses `Mod+Enter`
- **THEN** the buffer holds `- LATER ```\n  x y\n  ```\n`, as Logseq writes it
