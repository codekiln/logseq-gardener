## 1. Keep the editor open for a plugin command

- [ ] 1.1 In `live.js`, make the editor's save for a plugin's palette command, key and `/` command open the editor again on the saved block at the caret before the callback runs, and keep it open when the save changes nothing

## 2. Host members

- [ ] 2.1 Give `live.js`'s view state the open editor's insert, caret place and text, inserting as the paste of plain text does
- [ ] 2.2 Add `insertAtEditingCursor`, `getEditingCursorPosition` and `getEditingBlockContent` to the live host module through `extend`
- [ ] 2.3 Test them with a stubbed view in `tests/live-host.test.cjs`, and in `mise run live:plugin-browser-test` against the live server: typing from a key, from a palette command and from a `/` command, undo, a selection, reading the caret and text, no editor, and a callback that edits with `host.edit`

## 3. Document and try

- [ ] 3.1 Document the calls and the changed commands in `lsg/Ref/Plugin-Host-API`, with how they map to Logseq's
- [ ] 3.2 Add the calls to the list in `lsg/How-To/Add-a-Site-Plugin`, add the journal entry file, and write the Changelog bullet in the pull request
- [ ] 3.3 Try the calls in Chromium against `lsg lsp` with a plugin that inserts the time from a key
