## ADDED Requirements

### Requirement: Check and uncheck a task from the browser

In the live view, the checkbox of a task in the page's own outline SHALL be enabled; a checkbox in an embedded block, a block reference or a query result SHALL stay disabled, and the published site SHALL keep every checkbox disabled. A click on an enabled checkbox SHALL NOT open the block editor. The browser SHALL send the click with the block's first line and the page version the page was drawn from, with the view's token. `lsg lsp` SHALL refuse a click whose page version is older than the page's latest, or whose editor has since closed the page, as `stale`, without asking any editor, and SHALL also answer `stale` when the garden index's text of the page differs from that editor's buffer. Otherwise it SHALL plan the click as `lsg.toggleTaskDone` plans it, with `GardenIndex::toggle_task_done` at the block's first line, and send the planned edits to that editor with `workspace/applyEdit`, naming its buffer version. The edit SHALL leave the buffer unsaved.

`lsg lsp` SHALL report the click's result as it reports a text edit's: `landed` when the editor's next change leaves the block at the followed line holding the planned text, `stale` when it does not, `refused` when the editor answers that it did not apply the edit or the planner refuses the block, and `timeout` when no change arrives within 2 seconds. While the answer is pending, the browser SHALL keep the box as the person clicked it and SHALL NOT accept another click on it. For a result other than `landed`, the browser SHALL put the box back as it was and show the result beside the block.

#### Scenario: Checking an open task

- **WHEN** the page holds `- TODO buy milk` and the person clicks its checkbox in the browser
- **THEN** the Neovim buffer holds `- DONE buy milk`, unsaved, and the browser shows the task checked

#### Scenario: Unchecking a done task

- **WHEN** the page holds `- DONE buy milk` in a garden whose workflow is `now` and the person clicks its checked box
- **THEN** the Neovim buffer holds `- LATER buy milk`, as `:Lsg done` would write it

#### Scenario: A running clock closes

- **WHEN** the garden tracks time, the page holds a `DOING` task with an open `CLOCK:` line, and the person clicks its checkbox
- **THEN** the buffer holds the task as `DONE` with the `CLOCK:` line closed, the same text `:Lsg done` writes

#### Scenario: A click from an older version

- **WHEN** the person types in Neovim after the browser drew the page, and then clicks a checkbox from that drawing
- **THEN** the browser puts the box back, shows that the click did not land because the page changed, and Neovim receives no request

#### Scenario: A click without the token

- **WHEN** a request posts a click without the view's token
- **THEN** the view answers `403` and Neovim receives no request

#### Scenario: A task in an embedded block

- **WHEN** the page embeds a block of another page that holds a `TODO` task
- **THEN** the embedded task's checkbox stays disabled

#### Scenario: The published site

- **WHEN** `lsg publish` writes a page with a `TODO` task
- **THEN** the task's checkbox is disabled
