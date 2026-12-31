## Why

The live web view draws a page from the unsaved Neovim buffer as the person types, and since [PR #2135 · site plugins follow live page changes](https://github.com/codekiln/logseq-gardener/pull/2135) it runs the site plugins a garden turns on. The plugins that ship with `lsg`, such as `page-maturity`, still never see a change. Each one gets its page metadata from a build step that ran when the garden was prepared, so `render_text` refuses to draw any page one of them serves and answers `PrepareAgain::Plugins`. The page waits for a save, and the plugin gets no `onPageChanged` event and no new `onPageAdopted` call while the person types. [Issue #2138 · Redraw pages that first-party plugins contribute to in the live view](https://github.com/codekiln/logseq-gardener/issues/2138) asks for these pages to redraw.

## What Changes

- `render_text` draws a page that a first-party plugin serves from the new text. It runs each first-party build step on the edited page alone and uses the step's metadata and anchors for that page, as the step would give them after a save.
- `render_text` keeps answering `PrepareAgain::Plugins` when the garden has a build plugin that is not first-party, such as one that runs a command, because such a plugin reads every page.
- The `ableton-set` build step reads the pages a Set embeds through a lookup, so a step run on one page still finds the Set's tracks.
- Each live update carries the page's plugin metadata when it changed, and the plugin host gives plugins the new metadata in their next `onPageAdopted` call.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `one-page-render`: `render_text` draws a page that first-party plugins serve, and `Plugins` covers only build plugins that are not first-party.
- `live-web-view`: an update carries the page's plugin metadata when it changed, and plugins see it.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs`: `render_edited` and the closure that adds plugin metadata to a page's head.
- `crates/logseq-gardener-sdk/src/first_party.rs`: a step exposes its metadata entries, and `FirstPartyInputs` gains a page lookup.
- `crates/logseq-gardener-sdk/src/site/host.mjs` and `crates/logseq-gardener-lsp/src/features/live/`: the update's page metadata reaches the host.
- Docs: [lsg/Ref/Plugin-Host-API](https://codekiln.github.io/logseq-gardener/lsg/Ref/Plugin-Host-API/) and the plugins' row in the Logseq Desktop in Neovim audit.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md)
