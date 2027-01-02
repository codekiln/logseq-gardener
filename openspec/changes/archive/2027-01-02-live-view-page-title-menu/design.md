## Decision

The live view draws the title's menu with the block menu's code, and fills it from More's page items: each entry of the title's menu clicks the matching entry of More, so both menus run one handler and stay in step. The script asks `lsg lsp` for the page's state, relabels More's items as More's opening does, then copies the labels of the items More would show.

## Context

Logseq 0.10.15 sets `:page-title/context` when the title gets a right mouse button down ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L340-L344)), and its window `contextmenu` listener then shows `page-title-custom-context-menu-content`, which lists `page-menu`, before it looks at a block ref or the selection ([content.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L328-L359)). The list is the one More shows. The live view's More already has the items the view supports, from [PR #2458 · add Logseq's page menu items to More in the live view](https://github.com/codekiln/logseq-gardener/pull/2458); the Context of its design says which items wait and why.

## Goals / Non-Goals

**Goals:**

- A right-click on the title gives a Logseq user the menu they expect, at the pointer.
- The title's menu and More never disagree about an item's label or what it does.

**Non-Goals:**

- Items More doesn't have yet, such as Delete page and Version history.
- A key that opens the page menu: Logseq has none.

## Decisions

- **Reuse the block menu's drawing.** `openBlockMenu` already places a menu at the pointer inside the window, moves with `Up` and `Down`, and closes on `Escape` or a click outside. It takes a third kind, `page`, with no color or heading rows and the page's items. A second menu drawer would need the same keys and the same closing rules.
- **Each entry clicks More's entry.** More's click handler runs the items, the plugin items included. Forwarding the click keeps one place that runs them, where copying `run` and the plugin branch would let them drift apart.
- **Ask the state before opening.** The answer is a local request to `lsg lsp`, so the menu opens a moment after the click with the right labels, instead of opening with stale labels that then change.
- **View as slides from the site's button.** The site's More has View as slides, and Logseq's `page-menu` lists it. The title's menu takes it while the site's style shows it, so a narrow window, where the site hides it, gets none.
- **The title wins over the selection.** The listener runs in the capture phase and stops the event, as Logseq checks `:page-title/context` first.

## Risks / Trade-offs

- [The state request fails] → With no page state from an earlier answer, the browser's menu shows. After an earlier answer, the right-click opens nothing, and the browser's console logs the error, as More then shows no page items.
- [The title is redrawn between the click and the answer] → The menu opens at the pointer's place and needs no element of the title.
