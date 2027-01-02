## Why

A Logseq plugin that follows the garden's settings reads them with `logseq.App.getUserConfigs()` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L95-L110)), and the graph's name and folder with `logseq.App.getCurrentGraph()` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L147-L153)). A journal plugin needs the date format to name a day's page, and a task plugin needs `TODO` or `LATER`. In the live view a plugin has neither call, so it guesses and gets a garden's custom format wrong. [Issue #2574](https://github.com/codekiln/logseq-gardener/issues/2574) asks for both, a step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view's plugin host gains `host.getUserConfigs()`, which settles with Logseq's keys: the garden's date format, file format, workflow and its `TODO` or `LATER`, start of week, the journals, flashcards and brackets switches, the graph's address, the theme the view draws and the browser's language.
- The host gains `host.getCurrentGraph()`, which settles with `{ url, name, path }`: the graph's address in Logseq's form, its folder's name and its folder.
- A new route, `GET /_lsg/live/configs`, answers with the settings read from `logseq/config.edn` as `lsg lsp` reads them, and the graph.
- `lsg` reads two more settings from `logseq/config.edn`: `:preferred-format` and `:start-of-week`.
- Docs: `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement `Reading the garden's settings from a plugin`.

## Impact

- `crates/logseq-gardener-sdk/src/garden_settings.rs`: the two new settings.
- `crates/logseq-gardener-lsp/src/features/live/`: `host.mjs` (the calls) and `http.rs` (the route).
- `crates/logseq-gardener-sdk/src/site/host.mjs`: hands the calls to each plugin.
- Tests: `tests/lsp_live_view.rs` and `tests/live-host-user-configs.test.cjs`.
- Docs: `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md`.
