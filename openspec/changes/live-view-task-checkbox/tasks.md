## 1. Plan and send the click in `lsg lsp`

- [ ] 1.1 Add `POST /_lsg/live/check` and a `ToMain::Check` request, with the token check an edit has
- [ ] 1.2 In the main loop, find the editor behind the version, answer `stale` when the index's text differs from its buffer, and plan with `GardenIndex::toggle_task_done` at the block's first line
- [ ] 1.3 Send the planned edits with `workspace/applyEdit` and settle the click from the editor's next change, as an edit is settled

## 2. Enable the checkbox in the browser

- [ ] 2.1 After each redraw, enable each task checkbox whose nearest list item is a block of the page's own outline
- [ ] 2.2 On a click, post the block's line and the page version, keep the box read-only while it waits, and put it back and report the reason when the click does not land

## 3. Tests

- [ ] 3.1 Integration tests in `tests/lsp_live_view.rs`: checking, unchecking, a stale version, a missing token
- [ ] 3.2 Keep the renderer test that the published checkbox is disabled

## 4. Docs

- [ ] 4.1 Describe the checkbox on the live view How-To page and update the audit row for checking a task
- [ ] 4.2 Add a journal entry file and the pull request's Changelog bullet

## 5. Try it

- [ ] 5.1 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden: check, uncheck and a clocked task
