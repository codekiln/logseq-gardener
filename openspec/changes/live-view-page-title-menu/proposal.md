## Why

In Logseq, a person reaches a page's menu two ways: More in the header, and a right-click on the page's title, which opens the same items at the pointer ([content.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L328-L359)). The live view added the items to More in [Issue #2445 · Add Logseq's page menu items to More in the live view](https://github.com/codekiln/logseq-gardener/issues/2445), but a right-click on the title still shows the browser's menu, so a Logseq habit fails ([Issue #2461 · Open the page menu with a right-click on the page title in the live view](https://github.com/codekiln/logseq-gardener/issues/2461)). The view already draws the block menu at the pointer, so the title's menu can reuse that drawing and More's items, and needs nothing new from `lsg lsp`.

## What Changes

- In the live view, a right-click on the page's title opens a menu at the pointer with Logseq's page items, in More's order: Add to favorites or Unfavorite, Copy page URL, View as slides, Open in directory, Open with default app, Make public or Make private, and the items plugins add.
- Each item does what the same item in More does.
- The menu takes the block menu's keys: `Up` and `Down` move, `Enter` chooses, `Escape` or a click outside closes it.
- A right-click on the title opens this menu even while blocks are selected, as in Logseq. While zoomed into a block, or on a page with no file, the title keeps the browser's menu.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a right-click on the page's title opens the page menu.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`: the block menu's drawing takes a page menu, and a right-click on the title opens it.
- `.mise/tasks/live/page-menu-browser-test.py`: checks the right-click menu in Chromium.
- The live view's How-To and the audit's Links and Pages page.
