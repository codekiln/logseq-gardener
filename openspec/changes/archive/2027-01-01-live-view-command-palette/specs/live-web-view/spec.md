## ADDED Requirements

### Requirement: Find and run commands in a palette with Mod+Shift+P

In the live view of a page an editor has open, `Mod+Shift+P`, where Mod is Command on macOS and Control elsewhere, SHALL open a command palette, as Logseq 0.10.15's `:command-palette/toggle` opens its search in commands mode ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L366-L367), [`cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L196-L213)).

- The palette SHALL list the live view's commands that Logseq's palette lists, each with Logseq's English name for it and the key that runs it in the view: `Rotate the TODO state`, `Move block up`, `Move block down`, `Indent block`, `Outdent block`, `Collapse`, `Expand`, `Toggle open blocks (collapse or expand all blocks)`, `Edit selected block`, `Delete selected blocks`, `Copy (copies either selection, or block reference)`, `Cut`, `Select content above`, `Select content below`, `Select all blocks`, `HTML Link`, `Undo` and `Redo`.
- The palette SHALL list only the commands that act where it opened: in the block editor, on the selected blocks, or on the page with neither.
- With an empty query, the palette SHALL list the commands in the reverse order of their Logseq ids, as Logseq lists commands no one has run. Typing SHALL keep the commands whose name has a fuzzy score above zero, at most twenty, highest score first, with the score of `site/fuzzy.js` on the lowercased query and name.
- Up and Down SHALL move the highlight, Enter or a click SHALL run the highlighted command and close the palette, and Escape SHALL close it and return to where it opened.
- A command SHALL run as its key does where the palette opened: the block editor keeps its text and caret while the palette is open, and the selection stays.
- The commands SHALL be one list, each entry with Logseq's id, its name and its keys, so more commands can be added to it.

The palette acts on a page the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Find a command by part of its name

- **WHEN** the person presses `Mod+Shift+P` in the block editor and types `rotate`
- **THEN** the palette lists `Rotate the TODO state` first, with `Mod+Enter` as its key

#### Scenario: Run a command on the edited block

- **WHEN** the person edits the block `- buy milk`, opens the palette, types `rotate` and presses Enter
- **THEN** the palette closes, the block's marker changes as `Mod+Enter` changes it, and the editor is open on the block

#### Scenario: Run a command on the selection

- **WHEN** two blocks are selected and the person opens the palette and runs `Indent block`
- **THEN** both blocks are indented as `Tab` indents them, and they stay selected

#### Scenario: Only commands that act here

- **WHEN** the person opens the palette with no block edited or selected
- **THEN** the palette lists `Collapse`, `Expand`, `Toggle open blocks (collapse or expand all blocks)`, `Select all blocks`, `Undo` and `Redo`, and not `Indent block`

#### Scenario: Close without running

- **WHEN** the person opens the palette in the block editor and presses Escape
- **THEN** the palette closes, nothing is sent, and the editor has the focus with its text and caret as before
