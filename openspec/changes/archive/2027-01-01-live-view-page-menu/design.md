## Decision

The live view adds Logseq 0.10.15's page items to the site's More menu, and each item runs where it can: the browser copies the page URL, `lsg lsp` edits `logseq/config.edn` and the page's `public::` through the editor that holds the page, and the editor opens the file or its folder on the computer through the Language Server Protocol's `window/showDocument` with `external: true`. A new route, `/_lsg/live/page-menu`, answers the page's state when More opens and runs the favorite and opening items, and lsg's Neovim plugin saves a favorite as `\F` does; Make public and Make private go through the existing edit route as a new `public` action, so they share the edit's version check, confirmation and undo.

## Context

Logseq 0.10.15's `page-menu` ([page_menu.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L60-L175)) lists, in order: Add to favorites or Unfavorite, Version history, Copy page URL, Delete page, View as slides, Open in directory, Open with default app, Export page, Make public or Make private, Open backup directory, the items plugins add, and two developer-mode items. It shows no menu for a block's page (`block?`).

| Logseq item | Live view | Why |
|---|---|---|
| Add to favorites / Unfavorite | Yes | `lsg.toggleFavorite` already writes `:favorites` |
| Version history | Later | `lsg` has no history view yet |
| Copy page URL | Yes | The browser writes the clipboard |
| Delete page | Later | Deleting a file a Neovim buffer holds needs its own decision |
| View as slides | Already there | The site's More has it |
| Open in directory, Open with default app | Yes | Through the editor |
| Export page | Later | `lsg` has no page export yet; Copy / Export as.. covers blocks |
| Make public / Make private | Yes | A buffer edit, as the block menu's edits are |
| Open backup directory | Later | `lsg` keeps no backups |
| Plugin items | Later | [Issue #2446 · Let a live view plugin add an item to the page menu](https://github.com/codekiln/logseq-gardener/issues/2446) |
| Developer mode items | Later | The view has no developer mode |

Logseq shows Version history, Copy page URL, the two opening items and Make public only in its desktop app (`util/electron?`). The live view runs beside the editor on the same computer, as the desktop app does, so it takes the desktop's items.

## Goals / Non-Goals

**Goals:**

- A person who knows Logseq finds the page items in More with Logseq's labels and order.
- The change stays apart from the sibling live-view work going on at the same time: a new Rust module, one route, one edit action and one block of script.

**Non-Goals:**

- Right-click on the page title, which also opens the page menu in Logseq. It needs a menu drawn at the pointer like the block menu; a follow-up issue tracks it.
- The page menu in the published site. A published page has no editor to write through.

## Decisions

- **Ask the state each time More opens.** The browser asks `/_lsg/live/page-menu` for the page's title, whether it is a favorite, whether it is public, and the graph's name. Favorites can change in Neovim at any time, so a state sent with the page would go stale. Until the answer comes, the items keep their last labels.
- **Favorites through lsg's Neovim plugin.** The route asks the editor that holds the page, with a new `lsg/favorite` request, to add the page to the favorites or take it out, and the plugin runs the same code as `\F`: `lsg.toggleFavorite` edits `logseq/config.edn`, and the plugin then saves the file, as Logseq writes it at once. `lsg lsp` could send the edit itself, but Neovim would then hold the change in an unsaved buffer that the person never opened, and the favorite would reach Logseq only after a save nobody knows to make. The plugin also refuses, with a warning in Neovim, when `logseq/config.edn` has unsaved changes. The request answers at once, as the view's zoom request does; an editor without lsg's plugin ignores it, and the favorite stays as it was.
- **Make private writes `public:: false`.** Logseq's `update-public-attribute!` sets the property to `false` rather than removing it ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L681-L683)), and `lsg publish` already withholds a page marked `public:: false` even when the garden publishes every page, so the written value matters.
- **Write `public::` as Logseq's `add-property!` does.** With leading properties, the first `public::` line takes the new value, or a new `public::` line goes first among them, as `insert-property` puts it ([page_property.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/page_property.cljs#L10-L31)). With no leading properties, a new first block of `public:: true` goes above the outline, as a pre-block with no bullet. Leading properties count whether the file writes them bare or in a first bullet that holds only properties, as `lsg` reads a pre-block.
- **Make public is an edit action, not a page-menu request.** The edit route already checks the page version, waits for Neovim's change to confirm the edit, and gives the edit an undo step labelled with the item. The browser sends `action: "public"` with `public: true` or `false` and the line of the page's first block.
- **Open through the editor with `window/showDocument`.** A browser page can't open a file on the computer. `lsg lsp` could start `open` or `xdg-open` itself, but the editor already does that for the person: Neovim answers `external: true` with `vim.ui.open`, which opens a file or folder with the system's default app. Open with default app sends the file's URI, and Open in directory sends the folder's. Logseq's Open in directory also selects the file in the folder; `window/showDocument` has no way to ask for that, so the live view opens the folder only. An editor that doesn't announce `window.showDocument.support` gets no request, and the browser says so.
- **Copy page URL builds Logseq's address.** Logseq copies `logseq://graph/<graph>?page=<page>` ([url.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/url.cljs#L55-L65)), where the graph is the name of the graph's folder and the page is its original name. The browser encodes the graph with `encodeURI` and the page with `encodeURIComponent`, as Logseq does, so the address opens the page in Logseq Desktop.
- **Make public waits for a page the view draws from the buffer.** A page that another page embeds, or that holds flashcards, shows its file until it is saved, and the view edits nothing on it. More still offers the other items there, since they write no page text, and leaves out Make public and Make private.
- **No items on a zoomed view, and none on a page with no file.** Logseq shows no page menu for a block's page. The live view edits only pages a Neovim buffer holds, so a page the view shows without a file gets no items.

## Risks / Trade-offs

- [The answer to the state request comes after More opens] → The items keep their last labels until the answer updates them, and the first open waits for the answer before it shows them.
- [The page isn't open in Neovim any more] → The route answers `closed` and the view shows the reason it shows for an edit.
- [Make public changes the page's properties, which the view redraws only after a save] → The view already says so above the page for any change to the page's properties, and Neovim's buffer holds the change at once.
- [An editor opens the folder but can't select the file] → The label stays Logseq's, and the How-To says the folder opens.
