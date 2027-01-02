## Why

A Logseq plugin that restyles the page, such as one that shows finished tasks without a line through, does it with `logseq.provideStyle` ([LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L600-L603)). `lsg`'s plugin host has no such call, so a plugin can restyle a page only with a stylesheet listed in its manifest, which it can't change or build at run time. [Issue #2490](https://github.com/codekiln/logseq-gardener/issues/2490) asks for the call, the next step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The plugin host gains `host.provideStyle(style)`, which takes a CSS string or `{ key, style }`, as Logseq's call does. A later call with the same `key` replaces that style. The call returns the host, so calls chain.
- The host puts a plugin's styles just before the garden's `custom.css`, so the person's own `custom.css` still wins a tie, as it does when Logseq 0.10.15 starts.
- The host removes a plugin's styles when it unloads the plugin.
- The call works on a published site and in the live web view, because it needs nothing from Neovim.
- Docs: `lsg/Ref/Plugin-Host-API`, with the finished-task example. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `published-plugin-host`: adds the requirement `A plugin's styles`.

## Impact

- `crates/logseq-gardener-sdk/src/site/host.mjs`: the call, where its `<style>` elements go, and their removal.
- Tests: `.mise/tasks/plugins/browser-test.py` and `.mise/tasks/live/plugin-browser-test.py`.
- Docs: `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
