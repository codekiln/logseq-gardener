## Decision

`lsg`'s local views read `<garden>/logseq/custom.css` on every preparation of the garden and link it after `lsg`'s styles as `custom.css?v=<digest of its contents>`. A new site option, `garden_stylesheet`, turns this on; `local_options()`, which both views use, sets it, and `lsg publish` leaves it off. Because the link names the contents, a changed file changes each page's head: the preview's reload script sees new page bytes and reloads, and the live view compares the link with the one it last sent and sends the new one, which `live.js` puts in place of the old link.

## Context

Logseq 0.10.15 loads `logseq/custom.css` after its own styles for every graph ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/ui.cljs#L110-L116), [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L346)), and loads it again when the file changes on disk ([`watcher_handler.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/fs/watcher_handler.cljs#L124-L126)). Relative links inside it resolve against the graph's folder ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L462)).

`lsg` already gives a task's title the class Logseq gives it, such as `done`, so a rule written for Logseq, like `.done { text-decoration: none }`, styles `lsg`'s page the same way. `lsg publish --stylesheet` copies one file to the site's `custom.css` and links it after `lsg-site.css`. `lsg preview` already prepares the garden again when a file in `logseq/` changes. `lsg lsp` asks Neovim to watch the garden's Markdown files, `config.edn` and `assets/`, so it also asks Neovim to watch `logseq/custom.css`, and the live view hears of a save.

## Goals / Non-Goals

**Goals:**

- A garden's `custom.css` styles the live view and the preview with no flag.
- A save of `custom.css` shows in the open page without restarting either view.

**Non-Goals:**

- Reading `custom.css` in `lsg publish` by default. That waits on a decision about readers who didn't choose the CSS.
- Logseq's `logseq/custom.js`, which runs code and belongs with the plugin work in Issue #1306.

## Decisions

### Read the file on each preparation, through a site option

The build already reads `--stylesheet` once per preparation, before it renders. The garden's file takes the same path, so both views get it from `local_options()` with no code of their own, and a test of the SDK covers both. `--stylesheet` wins when both are given, so a caller's explicit file is never mixed with the garden's.

Close alternative: serve `custom.css` straight from disk on each request. That shows a save without preparing the garden again, but the pages' heads would not change, so neither view would know to restyle the page.

### Name the contents in the link

A link of `custom.css?v=<digest>` changes exactly when the file changes, which gives each view the signal it already acts on: the preview reloads a page whose bytes changed, and the browser fetches the new file instead of a cached one. Both servers ignore the query when they look a route up. The plain `custom.css` link that `--stylesheet` writes in `lsg publish` stays as it is, so published sites don't change.

### Swap the link in the live view

The live view sends only what changed in `<main>`, so a reload would lose the scroll position and a block being edited. Each update instead carries `styles`, the new link's address, when it differs from the one the browser has, or `null` when the file is gone. `live.js` adds a link to the new address next to the old one and removes the old link once the new file loads, so the page never shows without the garden's styles. It adds the link after `lsg-site.css` when the page had none, and removes it on `null`. A file that fails to load leaves the old link in place.

### Keep `--stylesheet`'s rules, inside the garden

The file must be a regular file, as `--stylesheet` requires. The symbolic link check covers the garden's `logseq/` folder and the file itself, not the folders above the garden, because a garden often lives beneath a linked folder such as a synced home directory. A missing or empty file adds no link, and a garden without the file prepares as before even when its `logseq/` folder is a link. A file that breaks a rule stops the preparation with an error that names the file: the preview reports it as it reports a broken `config.edn`, and the live view shows it at the top of the page until a file changes.

### Relative links resolve against the garden's folder

The site serves `custom.css` at its root and the garden's `assets/` folder at `assets/`, so `url(assets/x.png)` in the file finds the same image Logseq finds.

## Risks / Trade-offs

- [A rule written for Logseq's own class names, such as `.cp__header`, matches nothing in `lsg`'s pages] → The How To names a class `lsg` shares with Logseq, `.done`, and says that a rule for other parts of Logseq's page matches nothing.
- [An `@import` of a theme from the web loads that theme's rules, which target Logseq's markup] → The browser loads it as Logseq does; rules that don't match do nothing.
