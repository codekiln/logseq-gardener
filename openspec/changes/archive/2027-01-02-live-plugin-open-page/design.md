## Decision

`host.openPage(name, { anchor, replace })` asks `GET /_lsg/live/address?name=` for the address of the page the name finds, then does what a click on a link to that page does: it tells `POST /_lsg/live/visit`, so Neovim opens the page while following is on, and loads the address, keeping the Back button's history unless `replace` asks otherwise. `host.openInSidebar(target)` adds a page or block card to the right sidebar, as a Shift-click adds one. `host.pushState` and `host.replaceState` take Logseq's arguments and call `openPage` for the `page` route.

## Context

Logseq 0.10.15's `push_state` and `replace_state` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L460-L478)) call `route-handler/redirect-to-page!` with the name and `{:anchor :push}` for the `page` route, and the router's `push-state` or `replace-state` for any other route. `redirect-to-page!` ([route.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/route.cljs#L69-L87)) goes to `/page/<name>` as given. The page view ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L405-L460)) finds the page by its name in lower case, and for a name no page has it adds the page to the database, with no file, and shows it empty with "Click here to edit...".

`open_in_right_sidebar` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L581-L586)) takes a uuid, a block's or a page's, and throws for anything else.

In the live view a click on a link to another page posts the address to `/_lsg/live/visit`, which opens the page in Neovim while following is on, and the browser loads the address itself. A Shift-click on a link or a bullet asks `lsg-sidebar.js` for a card. A link to an alias leads to the page that lists it, since the site gives an alias no page of its own.

## Goals / Non-Goals

**Goals:**

- A plugin goes to any page a link could go to, and Neovim, the history and the sidebar behave as after a click.
- A plugin opens any page, or any block with an `id::`, in the sidebar.

**Non-Goals:**

- Routes other than `page`, such as `all-pages`. The live view draws no such views of its own. The call warns and goes nowhere, as the issue asks.
- Drawing an empty page for a name no page has. Logseq adds such a page to its database and shows it; the live view only draws a page a file or a reference gives, so the call warns instead. [Issue #2559 · Show an empty page when a plugin opens or creates a page no file or link names](https://github.com/codekiln/logseq-gardener/issues/2559) tracks drawing it, for `createPage` too.
- `openPage` and `openInSidebar` on a published site. As with `renamePage`, the calls belong to the live view's module.

## Decisions

- **Go as a click goes.** The browser posts the address to `/_lsg/live/visit` and loads it, the path a link click takes, so following, the Back button, and the guard that keeps Neovim's page change from sending the browser elsewhere all behave the same. Alternative: have `lsg lsp` open the page in Neovim and let following move the browser. That works only while following is on.
- **The server finds the page, and the site names its address.** `lsg lsp` finds the page as `host.getPage` does, so the parity cases match, and takes its destination as `gd` does, which for an alias is the page that lists it. The site thread then gives the destination's address the way the journal keys do: its file's address, the address of a page with no file, or an empty journal page for a journal day with neither. A journal title in the garden's format finds that day's journal even when nothing names it, because Logseq shows an empty journal for it too.
- **An alias goes to the page that lists it.** Logseq's `pushState` with an alias shows the alias's own page, whose blocks are empty and whose references include the listing page's. The live view has no page for an alias, and a link to the alias leads to the listing page, so the call goes there too. This is the same case `renamePage` refuses, because a rename must name a page of its own; going to a page needs none.
- **An anchor becomes the address's fragment.** Logseq scrolls to the element whose id the anchor names, such as `ls-block-<uuid>`. The site marks a block with an `id::` as `block-<uuid>`, so `ls-block-<uuid>` becomes `#block-<uuid>`, and any other anchor is kept as it is.
- **A sidebar target names a page or a block.** `lsg` gives pages no uuids, so a page is named by its name, as the issue asks. A string in uuid form, or a block name with a `uuid`, names a block, and the server answers with the address of the page that holds it. A block name with only a line names a block of the page shown; the host Shift-clicks its bullet, as the block menu's Open in sidebar does.
- **The sidebar takes a card from a script.** `window.logseqGardenerSidebar` gains requests `{ type: 'page', route }` and `{ type: 'block', route, block }`, and the shell exports `sidebar` so a script can load the sidebar on first use, as a Shift-click does. Alternative: dispatch a Shift-click on a made-up link. That puts a node in `main` that the live view's own code reads.

## Risks / Trade-offs

- [The sidebar opens only on a wide window] → Logseq's sidebar does open on a narrow window; the live view's doesn't, as for Shift-click, so the call does nothing there.
