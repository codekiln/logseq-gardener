## 1. Host

- [x] 1.1 In the SDK's `site/host.mjs`, add `provideStyle` to the shared host: a `<style>` element per call, placed before the `custom.css` link, a keyed replace within the plugin, and removal with the plugin's regions

## 2. Checks in Chromium

- [x] 2.1 In `plugins:browser-test`, a published garden with `custom.css` and plugins that provide styles: the place before `custom.css`, the tie `custom.css` wins, the finished-task example, the keyed replace, two plugins with one key, an empty style, chaining, the removal when `setup` throws, and the styles after navigation
- [x] 2.2 In `live:plugin-browser-test`, a garden plugin listed in `:lsg/live-plugins` provides a style in the live view: it sits just before `custom.css`, which wins the tie, and stays after a change from Neovim

## 3. Docs

- [x] 3.1 Document the call on `lsg/Ref/Plugin-Host-API`, with the finished-task example
- [x] 3.2 Add the journal entry file and the pull request's Changelog bullet
