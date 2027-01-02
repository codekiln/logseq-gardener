## 1. Host

- [ ] 1.1 In the SDK's `site/host.mjs`, add `provideStyle` to the shared host: a `<style>` element per call, placed before the `custom.css` link, a keyed replace within the plugin, and removal with the plugin's regions
- [ ] 1.2 Tests in `tests/live-host.test.cjs` for the place before `custom.css`, the keyed replace, two plugins with one key, an empty style, chaining and the removal when `setup` throws

## 2. End to end

- [ ] 2.1 Check in Chromium, in `plugins:browser-test`, that a provided style survives navigation and that `custom.css` wins a tie
- [ ] 2.2 Try a plugin that provides the finished-task style in `mise run nvim:try` on a copy of logseq-encode-garden

## 3. Docs

- [ ] 3.1 Document the call on `lsg/Ref/Plugin-Host-API`, with the finished-task example
- [ ] 3.2 Add the journal entry file and the pull request's Changelog bullet
