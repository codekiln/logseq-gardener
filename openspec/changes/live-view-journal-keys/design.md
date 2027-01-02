## Decision

The browser posts each key to a new route, `POST /_lsg/live/journal`, with the route it shows. `lsg lsp` works out the day the way `lsg.openJournal` does, asks the Neovim that leads the view to open that journal through the same code while following is on, and answers with the journal's route. The browser then loads that route itself, as a click on a link does, so Back still works and the key works with following off. For a journal with no file and no page, the site thread draws an empty journal page at the route the journal's file will get.

## Context

Logseq 0.10.15's `go-to-prev-journal!` and `go-to-next-journal!` read the journal on screen and go one day back or forward, or from today when the page is no journal; `go-to-tomorrow!` goes to tomorrow ([journal.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/journal.cljs#L15-L37)). Each redirects to the journal's page whether or not it has a file.

In the live view, a click on a link posts `/_lsg/live/visit`, and the browser loads the page itself ([Open the clicked page in Neovim](../../specs/live-web-view/spec.md)). `lsg.openJournal` already takes `next`, `previous` and `tomorrow`, and a document's URI for the first two. The view serves a page with no file only when a buffer's unsaved text links to it ([Issue #2452 · Open a new page from its link in the live view before you save](https://github.com/codekiln/logseq-gardener/issues/2452)); a journal no page names has no route. A probe in the test suite confirmed that following Neovim to such a journal's unsaved buffer sends the browser nowhere.

## Goals / Non-Goals

**Goals:**

- `g n`, `g p` and `g t` land on the same day in the browser and in Neovim.
- A person can walk through days that have no journal file.

**Non-Goals:**

- Editing a journal that has no file from the browser. The browser shows it empty until the save, as it shows a new page.
- The published site: it publishes only journals with a file, so `g n` there would skip days. It keeps its keys, per the issue.
- `g s`, Logseq's list of keys. The palette lists them.

## Decisions

- **The server works out the day.** The browser knows only a route. `lsg lsp` knows the journal date of each page and the garden's journal settings, so it answers with the route, and the browser needs no date code. This follows [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md): one place decides the day for Neovim and the browser.
- **Share `lsg.openJournal`'s code.** The journal's path, its template and `window/showDocument` come from the function the command runs, split so the view passes a date. The journal opens in Neovim exactly as `\jn` opens it.
- **The browser moves itself.** A `follow` from Neovim would not move the browser with following off, and would race the key. Loading the answered route matches the link click, which already ignores the follow for the page it is loading.
- **An empty journal page, not an editable one.** Drawing the unsaved buffer of a file the garden doesn't hold needs the prepared site to take a new source, a larger change. The empty page uses the same drawing as a page with no file, at the route `lsg publish` gives the journal's title, so the save's new preparation serves the real page at the same address.
- **Journals off means no keys.** The live page's settings carry whether journals are on. The keys, the palette entries and the search commands appear only then, and the route answers nothing when they are off.

## Risks / Trade-offs

- [Another page later links to the empty journal] → The view keeps the empty drawing until the save prepares the garden again, as it does for a new page.
- [The journal's title route is taken by another page] → The view answers no route, and the browser stays, while Neovim still opens the journal.
