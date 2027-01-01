**Decision:** The renderer always draws `{{renderer …}}` as an empty `span.lsg-renderer` with the macro's arguments in `data-lsg-renderer`, as a JSON list of strings. The plugin host adds `host.onMacroRendererSlotted(listener)`, which calls the listener once for each slot in `<main>` when it registers and after each later adoption. In the live view, the host also calls it for the slots of each block that changed or was added. The listener receives `{ element, arguments, block, page, signal }`. The host's `apiVersion` stays `1`.

## Context

Logseq 0.10.15 draws `{{renderer …}}` in [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1533-L1536) only when plugins are turned on: it calls `hook-ui-slot` with the macro's options and the block's uuid. [`hook-ui-slot`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L975-L1000) draws an empty `div.lsp-hook-ui-slot` with a random id, stops `mousedown` inside it from reaching the block, and 50 ms later calls every `onMacroRendererSlotted` listener with `{ type, slot, payload: { arguments, uuid } }`. `arguments` holds the macro's arguments, the renderer's name first, such as `[":kanban", "todo"]`. A plugin then calls `logseq.provideUI({ slot, template })` to put HTML into the slot, and Logseq cleans the injected HTML up when the slot unmounts. Logseq draws the block again, and so a new slot, whenever the block's content changes. With plugins off, the macro draws nothing.

`lsg` has two hosts that share one file: the published site's `host.mjs`, which owns navigation and calls `onPageAdopted` listeners, and the live view's module, which adds editing calls and reports changed blocks to `onPageChanged` listeners with a signal per block ([live-plugin-host](../../specs/live-plugin-host/spec.md)). The renderer is shared too: the live view draws the page with the publisher's renderer and adds each block's line.

Where the slot could live:

- **An element the renderer draws, holding its arguments.** The host finds slots in `<main>` with one selector, the arguments survive a redraw in the HTML, and no new data is needed in the page metadata.
- **A list of slots in the page metadata.** The host would have to match entries to places in `<main>`, and the live view would have to send new metadata on each change. Rejected for that extra matching.
- **A per-plugin build step that fills slots at build time.** Logseq's plugins draw in the browser, so this would not match how they work, and the live view runs no build for garden plugins. Rejected.

## Goals / Non-Goals

**Goals:**

- A site plugin draws its own view where a block writes `{{renderer :name, …}}`, on the published site and in the live view, with the arguments Logseq passes.
- In the live view, the view follows the person's typing: a changed block's slot is filled again, and the old one's work ends.

**Non-Goals:**

- Logseq's `provideUI`. A plugin here already holds the slot's element and draws into it directly, as `onPageAdopted` plugins draw into `<main>`.
- Logseq's other slots, such as `onPageHeadActionsSlotted` and `onBlockRendererSlotted`. They wait for a plugin that needs them.

## Decisions

### Draw the slot always, not only with plugins

Logseq draws the slot only with plugins turned on. `lsg` draws it on every page, because the renderer does not know which plugins a site has, and threading that through every render path, such as references, embeds and the live view, would add a mode for an element that shows nothing. An empty `span` has no size and no text, so a reader sees what Logseq shows with plugins off. The cost is a few bytes in the HTML of a page that holds the macro. A plain publication therefore changes only on such pages, and the published-plugin-host scenario "Plain publication" says so. The build no longer reports the macro as omitted, since it now draws something.

A `span`, not Logseq's `div`, because the macro sits inside a paragraph's inline content, where a `div` is not allowed in HTML. A plugin that draws a block-level view sets `display: block` on the slot or puts its own element in it, which browsers accept when added by script. The class is `lsg-renderer`, following the renderer's own class names, and the arguments go in `data-lsg-renderer`, trimmed, with the renderer's name first, as Logseq passes them.

Inside a block reference's link and a breadcrumb, where the renderer draws only a block's title as a link, the macro draws nothing, since a view inside a link would turn every click into navigation.

### One listener call per slot, with the slot's element

The listener receives `{ element, arguments, block, page, signal }`:

- `element` is the slot. Logseq passes a slot id for `provideUI`; `lsg` passes the element, as `onPageChanged` passes each block's element.
- `arguments` is the list from `data-lsg-renderer`, frozen.
- `block` is `host.block(element)`: the name of the block that holds the slot, or of the block that shows the embed the slot sits in. Logseq passes `uuid`; `lsg` passes the block's name, whose `uuid` holds the `id::` when the block has one, as `registerBlockContextMenuItem` does.
- `page` is `{ id, title, url }`.
- `signal` aborts when the slot goes away: on the published site when the page is replaced, and in the live view also when its block changes again or is removed.

Registering the listener calls it at once for the slots already in `<main>`, as `onPageAdopted` calls its listener for the current page. Logseq waits 50 ms after the slot mounts; `lsg` calls it after the page's initializers run, when the slot is in the document, so no delay is needed.

### Fill the slots of changed blocks in the live view

After a change, the live host calls each slot listener for the slots whose nearest block with a line is a changed or added block, with a signal that aborts when that block's `onPageChanged` signal does. A slot inside a child block belongs to the child, which the change reports separately. When the whole of `<main>` was replaced, every slot is filled again; a slot outside every block, such as one in a linked reference, gets a signal that aborts at the next whole replacement. The host fills slots before it calls `onPageChanged` listeners, so those listeners see the filled slots.

A slot filled when the listener registered, or on adoption, gets a signal that aborts when the plugin's page signal aborts or when its block changes, whichever comes first. When the live view replaces `<main>` for a version 1 plugin and calls its `onPageAdopted` listeners again, the host fills slots once, from the change, not a second time from the adoption.

### Keep the outline's block styles and block names out of a plugin's view

The outline styles every `li` under it as a block, with a bullet's space and indentation, and `host.block` takes the nearest `li` as the block. A plugin that draws a list into a slot would get a block's layout for each item, and `host.block` on an item would find no block. A try on a copy of logseq-encode-garden showed the first: a checklist drawn as a `<ul>` lost the look of a list and hid its block's bullet. The site's stylesheet therefore reverts `ul`, `ol` and `li` inside `.lsg-renderer` to the browser's own styles, and `host.block` starts its search from the slot, so an element in a plugin's view names the block that holds the slot. A plugin's own stylesheet, which loads after the site's, still styles its lists.

### Keep clicks inside a slot out of the block editor

Logseq stops `mousedown` inside a slot from reaching the block, so a plugin's buttons work without editing the block. The live view's click that opens the block editor and its Shift-click selection leave clicks inside `.lsg-renderer` alone for the same reason.

### Keep `apiVersion` at 1

The host's reference already says new members keep the version at `1`, as Logseq adds hooks without changing its version. A plugin that also runs on an older `lsg` checks `host.onMacroRendererSlotted` before it calls it.

### Logseq parity rule

This change decides no page names: a renderer macro references no page. The parity rule's list of page cases does not apply.

## Risks / Trade-offs

- On the published site every adoption brings new slots. In the live view only a changed block's slot is new, so a plugin uses the signal to know when a view's work ends.
- A plugin may register its slot listener inside an `onPageAdopted` listener. The host then waits for the adoption's own fill, so the listener still runs once per slot.
- `AbortSignal.any`, which combines the page signal with the block's, needs a browser from 2024 or later. The live view targets current browsers; the published host uses it only in the live view.
