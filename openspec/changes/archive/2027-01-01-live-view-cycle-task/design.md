**Decision:** `Mod+Enter` in the block editor sends the editor's text to `/_lsg/live/edit` with the action `cycle`. `lsg lsp` puts the text in the block, as a text edit does, then plans the block's next task state on that new text with the planner of `lsg.cycleTask`, and sends Neovim the result as one edit. The browser reopens the editor on the block with the caret moved as Logseq 0.10.15 moves it.

## Context

The block editor in `live.js` sends its text on Escape and blur, and sends Enter, Tab, Backspace, Delete and the move keys as actions on `/_lsg/live/edit`. `lsg lsp` applies the action to the buffer's text with the block's new content in `live::edit`, sends one `workspace/applyEdit`, and answers with the line of the block the editor opens on next. A checkbox click goes through `/_lsg/live/check`, which plans the step with the index's `toggle_task_done`, and refuses unless the index's copy of the page is the buffer's text.

Logseq 0.10.15 binds `mod+enter` to `:editor/cycle-todo` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L270-L271)). While a block is being edited, `cycle-todo!` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L757-L772)) runs `cycle-marker` ([`marker.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/marker.cljs#L40-L73)) on the editor's text, after a heading's `#` marks, following `:preferred-workflow`, and keeps editing with the caret moved by `compute-pos-delta-when-change-marker` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L561-L573)): the new marker's length minus the old one's, plus one when a marker is added and minus one when it is removed, for the space after it. On an empty block, `cycle-marker` writes the marker and a space. When the block saves, Logseq's time tracking writes the `CLOCK:` line for `DOING` and `NOW`.

## Goals / Non-Goals

**Goals:**

- A person makes a task, or moves it to its next state, from the browser with Logseq's key, and Neovim's buffer gets the same marker and logbook that [`\t`](https://codekiln.github.io/logseq-gardener/lsg/Keymap/Backslash-t/) writes.
- What the person typed before the key lands with the marker, in one undo step.

**Non-Goals:**

- Cycling several selected blocks, which Logseq's `cycle-todos!` does. The live view's block selection takes no keys with Control or Command; [Issue #2292](https://github.com/codekiln/logseq-gardener/issues/2292) adds `Mod+Enter` there.
- A change to the completion menu. The menu takes only keys without Control or Command, so `Mod+Enter` with the menu open cycles the block with the text as typed so far.

## Decisions

### One edit request with a new action

The key goes on `/_lsg/live/edit` as `cycle`, beside `split` and `indent`, because the editor's text has to land with the marker and that request already carries it. A separate request after a text edit was considered and rejected: it makes two undo steps, and the second one waits for the first edit's redraw. Sending the key through `/_lsg/live/check` was rejected because that route plans on the index's copy of the page, which doesn't hold the typed text.

### The marker is planned on the edited text

`live::edit` first puts the typed text in the block, then plans the task step on that new text with a new `GardenIndex::next_task_state_in`, which takes the page's text as an argument and otherwise runs the same `task_step` as `lsg.cycleTask`. The garden's settings, `:preferred-workflow`, time tracking and seconds in `CLOCK:` lines, come from the index as they do for `\t`, so the browser and Neovim write the same marker and logbook. Porting `cycle-marker` to the browser was considered and rejected: it would duplicate the workflow and the logbook rules, and the browser doesn't read `config.edn`.

### Every block gets a marker, as in Logseq's editor

`lsg.cycleTask` refuses a block whose first line holds no text to mark, such as an empty line, a property or a code fence, as Logseq's `cycle-todos!` skips an empty block. Logseq's editor refuses none: `cycle-marker` writes the marker at the start of the text it edits, whatever that text starts with. So the planner for the editor writes the garden's first marker and a space right after the bullet of such a block. The key is never refused for its text, so the person's typed text always lands. A refusal was considered and rejected: the browser closes the editor before it shows a refusal, which would lose the typed text, and it would differ from Logseq without codekiln choosing the difference.

A block whose first line is empty and whose text goes on below it, such as `-` followed by `  more`, becomes `- LATER ` followed by `  more`. Logseq trims the text before it writes the marker, so it gives `LATER more`. The case is rare, and the browser's caret still lands after the marker.

### The browser moves the caret as Logseq does

The answer names the block's line, as for the other actions, and the browser reopens the editor there once the page version that holds the edit is drawn. The browser reads the marker at the start of the old and the new text, after a heading's `#` marks, and moves the caret by Logseq's delta. Logseq finds the old marker anywhere in the text; reading it only at the start keeps a `TODO` later in the line from moving the caret.

### Logseq parity rule

The key changes one block's marker and decides no page `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [An empty block keeps a space after the marker in the buffer when the person adds no text.] → The space is what Logseq's editor holds, and it lets the person keep typing after the marker. Logseq trims it when it saves; `lsg` leaves the line as Neovim has it.
- [Keys pressed while the text is on its way to Neovim go nowhere.] → The same limit as Enter and Tab, recorded in [Issue #2167](https://github.com/codekiln/logseq-gardener/issues/2167)'s design.

## Migration Plan

No migration.
