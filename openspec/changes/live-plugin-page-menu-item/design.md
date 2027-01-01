**Decision:** A live plugin adds a page menu item with `host.registerPageMenuItem(label, callback)`. The live host module keeps the items in their own list beside the block menu's, and `live.js` draws them in More right after Make public or Make private each time More opens, where Logseq 0.10.15's `page-menu` puts the plugins' items after its own. They show exactly when the other page items show. Choosing one closes More and calls the callback with `{ page }`, the page's title in lower case, as Logseq passes `page-name` after `page-name-sanity-lc`. `host.getPage` takes that name.

## Context

[Issue #2445](https://github.com/codekiln/logseq-gardener/issues/2445) (PR [#2458](https://github.com/codekiln/logseq-gardener/pull/2458)) added Logseq's page items to More. `live.js`'s `pageMenu()` creates the item buttons once, asks `lsg lsp` for the page's state each time More opens, and hides every page item while zoomed or before the first answer. The answer carries the page's title as `name`.

[Issue #2332](https://github.com/codekiln/logseq-gardener/issues/2332) added `registerBlockContextMenuItem`: `host.mjs` keeps `{ label, run, state }` entries through `register`, `window.logseqGardenerLiveHost` lists them with `menuItems()` and runs one with `runMenuItem(index, label, element)`, and the SDK host puts the remover in `state.commands`, so a failed `setup` drops it.

Logseq 0.10.15 lists `:page-menu-item` commands after its own page items and before the developer items, and calls the action with the command plus `:page page-name`, the page's name in lower case ([page_menu.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L57-L62), [L162-L166](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L162-L166)).

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's `registerPageMenuItem` call ports unchanged: its action reads `page` as it does in Logseq.
- The plugin's items appear where Logseq draws them and act on the page the view shows.

**Non-Goals:**

- The page menu Logseq opens from a page's title or the sidebar, which the live view doesn't draw.
- A published site: its More has no page items.

## Decisions

### Reuse the block menu item's registry shape

`host.mjs` gets `pageMenuItem(state, label, callback)` through the same `register` helper, with its own list `pageMenuItems`, cleared on `pagehide`. `window.logseqGardenerLiveHost` gains `pageMenuItems()`, the labels, and `runPageMenuItem(index, label, page)`, which checks the label at that index still matches and calls the callback through `host.call` with `{ page }`, so a thrown error or a rejected promise is logged under the plugin's id. The SDK host adds `registerPageMenuItem` next to `registerBlockContextMenuItem` and puts its remover in `state.commands`.

Alternative considered: one list for block and page items with a `type` field, as Logseq's `:plugin/simple-commands` keeps them. Rejected for the same reason the block menu item kept its own list: the index `live.js` passes back stays the index in one list, and the change stays apart from the sibling work in the same file.

### Draw the items when More opens

On each opening, `pageMenu()` removes the plugin buttons it drew last time and adds one after the Make public button per label, marked `data-lsg-live-plugin-page` with its index. Reading the labels at each opening means a removed item never shows, and the index and label check covers one removed while More is open. The buttons follow the same `shown` rule as the page items, so they wait for the first answer and hide while zoomed. They don't follow Make public's extra rule: that item is hidden while the view draws from the file only because it edits the buffer, and a plugin's callback settles its own edits.

### Pass the lower-case name, not the title

Logseq passes the lower-case page name. A plugin written for Logseq may compare it with other lower-case names, so `lsg` passes the same form: the title from More's answer, in lower case. `host.getPage` finds a page by its name in lower case, so the name works with it, and the page's `originalName` gives the title.

### Logseq parity rule

The items act on the page the view already shows and decide no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The sibling change for plugin settings, [Issue #2447](https://github.com/codekiln/logseq-gardener/issues/2447), may modify the same published Host API requirement.] → This change's delta carries the whole requirement, so whichever change syncs second merges both lists of members.
- [More's answer arrives after More opens, so on the first opening the plugin items appear with the page items a moment later.] → The same wait the page items have; nothing to choose before the answer.

## Migration Plan

No migration. The host API stays at version `1`; a plugin that doesn't call the new member works as before.
