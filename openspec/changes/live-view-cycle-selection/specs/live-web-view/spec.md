## ADDED Requirements

### Requirement: Cycle the task markers of the selected blocks

With blocks selected as the requirement `Select blocks in the browser` says, `Mod+Enter`, Command+Enter on macOS and Control+Enter elsewhere, SHALL move each selected block on to its next task state, as Logseq 0.10.15's `cycle-todo!` runs `cycle-todos!` on a selection ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L745-L772)). Each block SHALL move on from the marker it has, following `:preferred-workflow` and writing the `CLOCK:` line while the garden tracks time, as the requirement `Cycle a task's marker from the block editor` says for one block. A selected block whose own lines are all blank SHALL stay as it is, as Logseq skips a block with empty content; a block that holds only properties is marked, because Logseq's content holds the property lines.

The browser SHALL send one request to `/_lsg/live/edit` with `action` `cycle`, the first selected block's line as `line`, the other selected blocks' lines as `lines`, and the page version it shows. A `cycle` request with `lines`, even an empty list, SHALL act on those blocks and ignore `content`. `lsg lsp` SHALL plan every block over the text of that version and send the result to the editor as one `workspace/applyEdit`, so Neovim records one undo step, and SHALL leave the buffer unsaved. A line that starts no block SHALL make the edit `stale`. When no block changes, `lsg lsp` SHALL answer that the edit landed and ask the editor for nothing.

Once the page is drawn at the version that holds the edit, the same blocks SHALL be selected. An edit refused as `stale` SHALL be reported beside the first selected block and leave the selection as it was.

Cycling the selected blocks changes one page's text and decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Each selected block moves from its own marker

- **WHEN** the page holds `- buy milk\n- DONE read\n- \n- c\n` in a garden with the default workflow that doesn't track time, `buy milk`, `read` and the empty block are selected, and the person presses `Mod+Enter`
- **THEN** Neovim receives one `workspace/applyEdit`, the buffer holds `- LATER buy milk\n- read\n- \n- c\n`, unsaved, and the same three blocks are still selected

#### Scenario: A task that starts gets its clock

- **WHEN** the garden tracks time, a selected block reads `LATER call`, and the person presses `Mod+Enter`
- **THEN** the block reads `NOW call` and its `:LOGBOOK:` holds an open `CLOCK:` line, in the same edit as the other selected blocks

#### Scenario: Only empty blocks are selected

- **WHEN** only an empty block is selected and the person presses `Mod+Enter`
- **THEN** the buffer is unchanged and Neovim receives no request

#### Scenario: A cycle from an older version

- **WHEN** the person types in Neovim after the browser drew the page, and then presses `Mod+Enter` on the selection
- **THEN** the browser reports that the page changed, the selection stays, and Neovim receives no request
