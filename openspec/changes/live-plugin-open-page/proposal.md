## Why

A Logseq plugin that takes the person to a page, such as one that opens a random page or today's project page, calls `logseq.App.pushState('page', { name })` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L459-L463)), and one that shows a page or block beside the current one calls `logseq.Editor.openInRightSidebar` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L802)). In the live view a person can follow a link, by a click or with `Mod+O`, and open it in the sidebar with Shift-click or `Mod+Shift+O`, but a plugin can do neither. [Issue #2545](https://github.com/codekiln/logseq-gardener/issues/2545) asks for both calls, a step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view's plugin host gains `host.openPage(name, { anchor, replace })`, which goes to the page the name finds the way a click on a link to it goes there: Neovim opens the page too while following is on, and the browser's Back button returns. `replace` goes there without a new history entry, as Logseq's `replaceState` does.
- The host gains `host.pushState(route, params, query)` and `host.replaceState(route, params, query)` with Logseq's arguments, so a plugin's calls carry over unchanged. They support the `page` route only; any other route logs a warning under the plugin's id and goes nowhere.
- The host gains `host.openInSidebar(target)`, which opens a page or a block in the right sidebar the way Shift-click does. `target` is a page name, a block's uuid or a block name, as the other block calls name blocks.
- A new route, `GET /_lsg/live/address`, answers with the address of the page a name finds, or of the page that holds a block's uuid. The route finds pages as `host.getPage` does, so the Logseq parity cases for which pages exist apply.
- The right sidebar's script takes a page or block card from a script, as well as from a Shift-click, and the site's shell passes such a request on.
- Docs: `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirements `Opening a page from a plugin` and `Opening a page or block in the sidebar from a plugin`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `host.mjs` (the calls, added through `extend`), `live.js` (going to a page as a click does), `http.rs` (the new route), `mod.rs` (finding the page or block), `site.rs` (the page's address).
- `crates/logseq-gardener-sdk/src/site/`: `sidebar.js` (a card from a script) and `shell.js` (passing the request on).
- Tests: `tests/lsp_live_view.rs`, a browser test under `.mise/tasks/live/`.
- Docs: `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
