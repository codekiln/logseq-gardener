## Why

Many Logseq plugins draw their own view inside a page: a person writes `{{renderer :kanban, todo}}` in a block, and the plugin that handles `:kanban` draws a board there. Logseq 0.10.15 draws the macro as an empty slot and hands it to each listener of `logseq.App.onMacroRendererSlotted` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L520-L545)). `lsg` drops the macro, so a site plugin has nowhere to draw, on the published site or in the live view ([Issue #2389](https://github.com/codekiln/logseq-gardener/issues/2389), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The design's Context compares where the slot and its arguments could live.

## What Changes

- The renderer draws each `{{renderer …}}` as an empty `span.lsg-renderer` whose `data-lsg-renderer` holds the macro's arguments as a JSON list, on the published site and in the live view. The build no longer reports the macro as omitted.
- The plugin host adds `host.onMacroRendererSlotted(listener)`. It calls the listener for each slot of the page when it registers and after each adoption, with the slot's `element`, its `arguments`, the holding block's name, the `page` and a `signal` that aborts when the slot goes away.
- In the live view, the host calls the listener again for each slot of a block that changed or was added, with that block's signal. A click inside a slot leaves the block editor closed, so a plugin's view can take clicks.
- A slot that no plugin fills stays empty. The host's `apiVersion` stays `1`.
- The Plugin Host API reference, the Add a Site Plugin How To, the Rendering and Assets reference, the plugins row of the Logseq-Desktop-in-Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `published-inline-markup`: `{{renderer …}}` draws an empty slot instead of nothing.
- `local-static-publishing`: the same change in the summary requirement that points to it.
- `published-plugin-host`: the host API gains `onMacroRendererSlotted`; a plain publication keeps its output except for the empty slots.
- `live-plugin-host`: a new requirement calls slot listeners again for changed blocks.

## Impact

- `crates/logseq-gardener-sdk/src/site/render.rs`: the macro's slot element.
- `crates/logseq-gardener-sdk/src/site/host.mjs`: `onMacroRendererSlotted` and filling slots on adoption.
- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `live.js`: filling slots of changed blocks, and clicks inside a slot.
- Tests: a renderer unit test, a published case in `mise run plugins:browser-test`, and a new `mise run live:renderer-browser-test` run in CI.
- Docs: `lsg/Ref/Plugin-Host-API`, `lsg/How-To/Add-a-Site-Plugin`, `lsg/Ref/Rendering-and-Assets` and the audit page for plugins.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
