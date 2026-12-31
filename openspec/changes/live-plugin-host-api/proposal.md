## Why

codekiln wants a web view of the garden that stays in sync with LazyVim as they type, and wants Logseq-style plugins to work there. Site plugins already run on published sites, but the host that runs them assumes a page never changes while it is open. A prototype on 2026-12-29 found what a plugin would miss there: it hears about a page only when the reader opens it, and the host would treat each keystroke as a new build and offer a reload. A plugin also has no name for a block that it and the editor both understand, and no way to change the page. Logseq 0.10.15's plugin API answers each need with change events, block identities and editor calls. A plan written now lets the live view be built against these needs. The design's Context gives the prototype's findings and Logseq's API.

## What Changes

- Plugins gain `host.onPageChanged(listener)`, called after the live view updates blocks of the open page, with each changed block, its element and a signal that ends listeners belonging to the block's old content. On a published site the listener is never called.
- Plugins gain `host.block(element)`, which names the block that holds an element by its `id::` when it has one, and otherwise by the line number of its first line, and the page version that number belongs to. The live view counts page versions across every editor that shares the server.
- In the live view, plugins gain `host.edit({ block, content })`, which asks the editor to replace a block's text and settles once the editor's next change shows whether the edit landed. A published site has no `host.edit`, so a plugin offers an edit only where one can land.
- In the live view, a plugin without an `onPageChanged` listener has its `onPageAdopted` listeners called again on a new `<main>` after each change, so a plugin written for API version 1 stays correct there.
- The host API version stays `1`; every addition is a new member, and the live view never offers a reload when the page changes.
- The live view of [Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905) loads the plugin host and the plugins the garden turns on, and leaves navigation to the browser.

## Capabilities

### New Capabilities

- `live-plugin-host`: how the plugin host behaves in the live web view: page change events, block names, edits and the fallback for plugins that only listen for adoption.

### Modified Capabilities

- `published-plugin-host`: the host object gains `onPageChanged` and `block` on the published site, and has no `edit` there.

## Impact

- `crates/logseq-gardener-sdk/src/site/host.mjs`: the new members on the published host. The live view's code goes in a separate module that only live pages load, so published pages keep the host's size budget.
- The live web view server of [Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905): sends page versions and changed blocks, marks each block's first line, and turns a plugin's edit into a `workspace/applyEdit` request to Neovim.
- Docs: [lsg/Ref/Plugin-Host-API](https://codekiln.github.io/logseq-gardener/lsg/Ref/Plugin-Host-API/) and [lsg/How-To/Add-a-Site-Plugin](https://codekiln.github.io/logseq-gardener/lsg/How-To/Add-a-Site-Plugin/) when the members are built.
- Existing plugins, first-party and `--plugin`, need no change.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md)
- [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md)
- [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md)
