## Decision

The live view's plugin host answers `host.currentPage()`, `host.currentBlock()` and `host.selectedBlocks()` from what the browser already shows: the open block editor, the zoomed block and the selection live.js draws. Each returns a promise, as Logseq's calls do. A block comes back as the name `host.block(element)` gives; the page comes back as `host.getPage` answers for the page shown. Nothing new goes to the server except that `getPage` request.

## Context

Logseq 0.10.15 answers these calls in the app ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L528-L540), [api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L704-L712)):

- `getCurrentPage` reads the route's page name and finds the page, or, when the name is a block's uuid, the block: zooming into a block routes to `/page/<uuid>` ([model.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1040-L1044)). On a route that isn't a page, such as the Journals view, it answers `null`.
- `getCurrentBlock` answers with the block being edited, and when none is, with the first selected block. The issue said `null` here; the source says the first selected block, and parity follows the source.
- `getSelectedBlocks` answers with the selected blocks, or `null` when none is selected.

The live view keeps the editor, the zoom and the selection in live.js. The plugin host's live module, `host.mjs`, already turns elements into names with `host.block` and already asks the server for a page with `getPage`.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's "act on the current block" or "act on the selection" code works in the live view with the same calls.
- The answers work with `host.text`, `host.edit` and the property calls.

**Non-Goals:**

- The full block entity Logseq returns, with `content`, `children` and `properties`. A plugin reads a block's text with `host.text`, as it does for a name from a menu item.
- `getEditingCursorPosition`, `getEditingBlockContent` and other editor state calls.

## Decisions

### Answer from the browser

live.js sets `window.logseqGardenerLive.focus()`, which returns the block element that holds the open editor, the zoomed block element and the selected block elements. The host module turns them into names. The server doesn't know what the browser selected or edits, so asking it would add a round trip with nothing to gain.

### The editor's block is the one open in the page's own outline

The block editor opens only in the page's outline, so the editor's block always has a line in the page. An editor whose unsaved text differs from the buffer still names its block by its saved first line, which is the name `host.text` and `host.edit` accept.

### The current page is `getPage`'s answer, or the zoomed block

Logseq returns a page entity or a block entity. `lsg` returns the same page `host.getPage` gives for the shown page's lower-case name, so a plugin reads one page form everywhere, and the zoomed block's name when zoomed. A plugin tells them apart by `line`, which only a block name has. The other choice, the `{ id, title, url }` that `onPageAdopted` gives, would be a third page form that no Logseq plugin expects.

### Promises

Logseq's plugin calls are asynchronous, so plugins `await` them. Returning promises keeps `.then` working, and `currentPage` needs one for the page request.

## Risks / Trade-offs

- [A plugin edits with `currentBlock()` while the person keeps typing] → The name carries the saved version, so an edit after the person saved other text follows the block or settles as `stale`, as every name does.
- [A selection redrawn after a change] → `focus()` returns only elements still on the page, so a replaced block drops out instead of naming a stale line.

## Migration Plan

None. The calls are new.

## Open Questions

None.
