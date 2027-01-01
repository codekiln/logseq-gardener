## 1. Server

- [ ] 1.1 Add `live/settings.rs`: the settings folder from `HOME`, the ids `:lsg/live-plugins` allows, reading a file with its tag, merging and writing an update under a lock, and waiting for a changed tag
- [ ] 1.2 Add the `GET` and `POST` `/_lsg/live/settings` route to `http.rs`, refusing a request without the token or with an id the garden doesn't list
- [ ] 1.3 Unit tests for the merge, the tag and the refusal of a file that holds no JSON object

## 2. Host

- [ ] 2.1 In `live/host.mjs`, load a plugin's settings, keep one waiting request for every plugin, and call `onSettingsChanged` listeners on a change
- [ ] 2.2 In the SDK's `site/host.mjs`, load settings before `setup` in the live view and add `settings`, `useSettingsSchema`, `updateSettings` and `onSettingsChanged` to the host
- [ ] 2.3 Tests in `tests/live-host.test.cjs` for the defaults, the update and a change from the file

## 3. End to end

- [ ] 3.1 A test in `tests/lsp_live_view.rs` that reads, updates and waits on a settings file in a test home
- [ ] 3.2 Try a plugin with settings in `mise run nvim:try` on a copy of logseq-encode-garden

## 4. Docs

- [ ] 4.1 Document the calls on `lsg/Ref/Plugin-Host-API`
- [ ] 4.2 Update the plugins row of the Logseq Desktop in Neovim audit
- [ ] 4.3 Add the journal entry file and the pull request's Changelog bullet
