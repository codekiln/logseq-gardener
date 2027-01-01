## 1. Server

- [x] 1.1 Add `live/settings.rs`: the settings folder from `HOME`, the ids `:lsg/live-plugins` allows, reading a file's text with its tag, writing new text under a lock only over the tag the browser read, and waiting for a changed tag
- [x] 1.2 Add the `GET` and `POST` `/_lsg/live/settings` route to `http.rs`, refusing a request without the token or with an id the garden doesn't list
- [x] 1.3 Unit tests for the tag, the write over a changed tag and the refusal of text that holds no JSON object

## 2. Host

- [x] 2.1 In `live/host.mjs`, load a plugin's settings, merge an update as Logseq's `deepMerge` does and resend it when the file changed first, keep one waiting request for every plugin, and call `onSettingsChanged` listeners on a change
- [x] 2.2 In the SDK's `site/host.mjs`, load settings before `setup` in the live view and add `settings`, `useSettingsSchema`, `updateSettings` and `onSettingsChanged` to the host
- [x] 2.3 Tests in `tests/live-host.test.cjs` for the defaults, the update and a change from the file

## 3. End to end

- [x] 3.1 A test in `tests/lsp_live_view.rs` that reads, updates and waits on a settings file in a test home
- [x] 3.2 Try a plugin with settings in `mise run nvim:try` on a copy of logseq-encode-garden

## 4. Docs

- [x] 4.1 Document the calls on `lsg/Ref/Plugin-Host-API`
- [x] 4.2 Add the journal entry file and the pull request's Changelog bullet
