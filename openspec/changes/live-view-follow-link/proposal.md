## Why

In Logseq, a person who is writing a block follows a link in it without the mouse: `Mod+O` opens the page, block or web link nearest the caret, and `Mod+Shift+O` opens the page or block in the right sidebar ([Issue #2388](https://github.com/codekiln/logseq-gardener/issues/2388), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). In the live view's block editor, the person has to leave the editor and click the link.

## What Changes

- In the block editor, `Mod+O` follows the link nearest the caret, found as Logseq 0.10.15's `follow-link-under-cursor!` finds it: a page link, a tag, a block reference or a web address. A page or a block reference saves the block and then opens as a click on its link opens it, so Neovim opens the page too while following is on. A web address opens in a new browser tab, and the editor stays open.
- `Mod+Shift+O` saves the block, opens the page or block nearest the caret in the site's right sidebar, as a Shift-click on its link does, and opens the editor again at the same caret, as Logseq's `open-link-in-sidebar!` keeps the person editing.
- The How To for the live view, the links row of the Logseq-Desktop-in-Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement follows the link nearest the caret with `Mod+O` and opens it in the sidebar with `Mod+Shift+O`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`: binds the keys and finds the nearest link. No server change: the keys reuse the edit request, the click that opens a page in Neovim, and the site's sidebar.
- Tests: a browser check, `mise run live:follow-link-browser-test`, run in CI.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit page that lists following links.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
