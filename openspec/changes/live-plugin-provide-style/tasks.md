## 1. Host

- [x] 1.1 In the live module, `live/host.mjs`, add `provideStyle` through `extend`: a `<style>` element per call, placed before the `custom.css` link, a keyed replace within the plugin, and removal with the plugin's other removers
- [x] 1.2 Keep the shared host module, `site/host.mjs`, within its size budget

## 2. Checks in Chromium

- [x] 2.1 In `live:plugin-browser-test`, garden plugins listed in `:lsg/live-plugins` provide styles: the place before `custom.css`, the tie `custom.css` wins, the finished-task example, the keyed replace, two plugins with one key, an empty style, chaining, the removal when `setup` throws, and the styles after a change from Neovim

## 3. Docs

- [x] 3.1 Document the call on `lsg/Ref/Plugin-Host-API`, with the finished-task example
- [x] 3.2 Add the journal entry file and the pull request's Changelog bullet
