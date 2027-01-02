## 1. Form

- [x] 1.1 Draw the settings form in `live.js` and `live.css`: a row for each schema item type, the file's place, saves of one key, a text box's save after a second, the listener for outside changes, an error notice for a failed save, Escape and Tab
- [x] 1.2 List "Settings: <plugin id>" in the command palette for each plugin with a schema

## 2. Host

- [x] 2.1 Add `settingsForm` and `settingsPlugins` to `window.logseqGardenerLiveHost`, and `host.showSettingsUI` and `host.hideSettingsUI` to `extend`

## 3. Tests

- [x] 3.1 Unit tests in `tests/live-host.test.cjs` for the form's data and the two calls
- [x] 3.2 Browser test in `live:plugin-browser-test`: the palette opens the form, each item type draws, changes save, the form follows the file, a failed save shows a notice, Escape and `hideSettingsUI` close it

## 4. Docs

- [x] 4.1 Document the calls and the form in `lsg/Ref/Plugin-Host-API` and `lsg/How-To/Add-a-Site-Plugin`
- [x] 4.2 Update the plugins row of the Logseq-Desktop-in-Neovim audit
- [x] 4.3 Write the journal entry file and the pull request's Changelog bullet

## 5. Try it

- [x] 5.1 Build with `mise run build:release` and run the settings form's browser checks against the release build, with a screenshot of the form
