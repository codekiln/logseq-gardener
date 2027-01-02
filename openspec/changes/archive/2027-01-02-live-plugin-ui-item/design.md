**Decision:** A live plugin adds a button with `host.registerUIItem(type, { key, template })` and answers it with `host.provideModel(model)`, in the same shapes as Logseq 0.10.15, so a Logseq plugin's template, `data-on-click` attributes and model work unchanged. The live host module draws `toolbar` items in the header just before More and `pagebar` items beside the page title, each in the wrapper elements Logseq draws, so a plugin's CSS for Logseq finds them. The calls live in the live module, through `extend`, as `provideStyle` does. A plugin passes a template only, not an element.

## Context

Logseq 0.10.15:

- `registerUIItem(type, { key, template })` sends the item to the host ([LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L193-L204)). The host keeps one item per plugin and key: a later call with the same key replaces it ([plugin.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L330-L338)).
- `hook-ui-items` sorts the items of a type by key and draws each in a `div` with the id `injected-ui-item-<key>-<plugin id>` and the class `injected-ui-item-<type>` ([plugins.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L1006-L1025), [L1110-L1140](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L1110-L1140)). The header draws the `:toolbar` items before its menu ([header.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/header.cljs#L256-L259)), and a page draws the `:pagebar` items to the right of its title, only for a page and not a zoomed block ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L464-L484)).
- `setupInjectedUI` sanitizes the template with DOMPurify, puts it in a `div` with the id `<plugin id>--<key>` and `data-injected-ui`, and removes the item when the template is empty. It listens on that `div` for `click`, `dblclick`, `contextmenu`, the focus events, the key events, `change` and `input`; for each, it finds the nearest `[data-on-<type>]` and calls the plugin's model function of that name with `transformableEvent`: `type`, `value`, `id`, `className`, `dataset`, and `rect` when the element has `data-rect`. `data-prevent-default="true"` prevents the default ([helpers.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L296-L470), [L493-L521](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L493-L521)).
- `provideModel(model)` merges `model` into the plugin's model with `Object.assign` ([LSPlugin.caller.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.caller.ts#L391-L393)).
- Logseq's toolbar also has a puzzle button that lists every toolbar item and lets the person pin some. With no pins set, it shows every item.

In `lsg`, the live module `live/host.mjs` adds live-only calls to a plugin's host through `extend`, and each call puts its remover in the plugin's `state.commands`, which the shared host empties when `setup` throws. The page's title is `main > h1`. A change from Neovim can replace the whole `<main>`, and zooming marks `<main>` with `data-lsg-live-zoom`.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's `registerUIItem` and `provideModel` calls, templates and CSS work unchanged.
- The buttons show where Logseq draws them and stay through the view's redraws.

**Non-Goals:**

- The puzzle button and pinning toolbar items. With every item shown, a person sees what Logseq shows before they pin anything; pinning can follow if a garden gathers many toolbar items.
- Passing an element instead of a template. The renderer slot design hands plugins elements because a slot is drawn by the page; here the plugin draws the whole item, and a template keeps one path that Logseq plugins already use. A plugin that needs the drawn element can find it by its id, `<plugin id>--<key>`.
- A published site, which keeps its host module within its size budget, as for `provideStyle`.

## Decisions

### Logseq's wrappers and ids

Each item is an outer `div` with Logseq's id, class and `title` of the key, holding an inner `div` with the id `<plugin id>--<key>` and `data-injected-ui`, which holds the template. The host also marks the outer `div` with `data-lsg-ui-item`, the plugin's id and the key, so it finds its own items without relying on ids, which a plugin id with unusual characters could break. Items of a type sit in one container, `.lsg-live-ui-items` with `data-type`, ordered by key; items with the same key from different plugins follow their plugin ids, so the header looks the same whichever plugin loads first.

### Where the containers go

The toolbar container goes just before the header's More. The pagebar container goes into `<main>` just before the title, and CSS floats it right, so the buttons show at the title's right, as Logseq draws them. It sits outside the `h1`, so a right-click on a button doesn't open the page menu the title's right-click opens. After each change the host checks that the pagebar container still stands by the title and puts it back when a whole redraw removed it. CSS hides it while `<main>` carries `data-lsg-live-zoom`.

### Events through one listener per item

The host adds Logseq's event types to each inner `div` once, when it creates it, so a replaced template keeps its listeners, and finds the trigger with `closest`, limited to the item. It calls the model function by name at the time of the event, so `provideModel` may come before or after `registerUIItem`. A name the model lacks is logged, where Logseq says nothing, so a plugin author sees a typo.

### A small sanitizer

Plugins already run in the page with full access to it, so the sanitizer protects nothing from the plugin itself. It guards a template that carries page text a plugin didn't escape. The host parses the template in a `<template>` element, drops `<script>`, every `on…` attribute and any `href`, `src` or `action` that starts with `javascript:`, which covers what DOMPurify strips from Logseq's templates without shipping DOMPurify.

### Logseq parity rule

The items act on the page the view already shows and decide no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [Many toolbar items crowd the header on a narrow window] → Logseq limits the width of its list; the container here wraps its items in one row that may scroll sideways. Pinning can follow if it matters.
- [A sibling change may edit `live/host.mjs` at the same time] → The new calls add their own functions and one line in `extend`; a rebase before push settles any conflict.

## Migration Plan

No migration. The host API stays at version `1`; a plugin that doesn't call the new members works as before.
