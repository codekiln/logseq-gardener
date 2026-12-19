## Context

[Issue #1204 · LazyVim completion lists an alias typed in another letter case below worse matches](https://github.com/codekiln/logseq-gardener/issues/1204) reports that typing `[[mise file task` in LazyVim lists the alias `mise File Tasks` below names such as `mise file task runner`, while Logseq 0.10.15's `[[` menu lists it first. codekiln's acceptance, from the issue: the menu LazyVim shows lists the same pages, aliases included, in the same order as Logseq's `[[` menu, as fast as possible, and on the search index the published site uses, so the two rank alike.

LazyVim showed the alias last because lsg and then blink.cmp each ranked the names in their own way:

- lsg ranked names with its own rules, groups of exact, prefix and other names each ordered by a fuzzy score. The rules were close to Logseq's, but not the same.
- blink.cmp, LazyVim's completion plugin, ranks the server's items again by how well each item's `filterText`, the name, matches the typed text. On main, when `mise run nvim:lazyvim-check` types `[[mise file task` into a copy of the LSP fixture garden that also holds the page `mise/Task/File`, whose alias is `mise File Tasks`, the server sends `mise File Tasks` first and blink.cmp shows it last. `mise run lsp:replay` checks only the server's answer, so it never saw blink.cmp's reordering.

### How Logseq 0.10.15 searches page names

All links are to Logseq's code at the `0.10.15` tag.

- [`frontend.search/page-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs) normalizes the query with `search-normalize` (lower case, Unicode NFKC, and accents removed by the remove-accents 0.4.2 package, which is on by default) and `clean-str` (lower case again, and the characters space, `\`, `/`, `_`, `(` and `)` removed). It runs Fuse.js 6.4.6 over every page's normalized name with the key `name`, threshold 0.5, distance 1024 and minimum match length 1, and takes at most 100 results. It then keeps the first result for each trimmed normalized name, maps to the original names, and keeps a name only when the query's characters appear in it in order.
- [`frontend.components.editor/page-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L148), the `[[` and `#` menu, shows nothing for blank typed text. When one result is the typed text, compared as `page-name-sanity-lc` does (lower case, one leading and one trailing `/` removed, NFC), it sorts by length and then by name. Otherwise it puts names that start with the typed text, ignoring case, before the rest, and sorts each group by length and then by name. It adds a "New page" row, which completion has no use for.
- [`get-matched-pages`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1642-L1653) leaves out the page being edited.
- The search dialog, [`frontend.components.cmdk`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs), shows `page-search`'s results in Fuse's order. An alias is a page of its own in Logseq's database, so an alias and its page are separate rows.
- Fuse.js breaks a tie between two scores by each name's place in its index. Logseq builds the index from [`get-pages`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L114-L122), a Datascript query. Datascript 1.5.3 collects a query's result with [`(into #{} (map vec) ...)`](https://github.com/tonsky/datascript/blob/1.5.3/src/datascript/query.cljc#L855-L856), so the index lists names in the order of a ClojureScript hash set: by ClojureScript's `hash` of `[name]`, read five bits at a time from the lowest bits. When more than 100 names tie, as every name that starts with a short query does, this order decides which names Logseq shows.
- The menu after `key::` runs `property-value-search` over the values written for that key. It does not use `page-search`.

### Checked against the Logseq app

On 2026-12-18, `mise run parity:menu` read the Logseq 0.10.15 app's `[[` menu headless on logseq-encode-garden for `log`, `Logseq`, `mise/`, `mise file task`, `tmx`, `the`, `zettel`, `Fruit`, `query`, `logseq query` and `a`. lsg's candidates match the app's name for name, in order, for every query but `a`, including the lists of 100 names. Before lsg broke ties by Logseq's index order, 5 of these menus differed. After `a`, two names differ because lsg spells two pages differently from the app: `Agents` and `Author` where the app keeps `AGENTS` and `author`. [Issue #1214 · lsg keeps a different spelling than Logseq for a name written in several letter cases](https://github.com/codekiln/logseq-gardener/issues/1214) tracks the spelling.

### Measurements

Measured on 2026-12-19 on an Intel Core i7-12700KF with 20 logical cores, release builds, on logseq-encode-garden at [`5095bdf`](https://github.com/codekiln/logseq-encode-garden/commit/5095bdf6e569607d806ef89b8be8e5c5e69853fd), the commit CI pins. `mise run lsp:typing` types each text one character at a time after a bullet, `-` and a space, and times the completion request after each keystroke. `taskset` limited the cores.

| Build | Cores | Page names, 95th percentile | Page names, slowest | Blocks after `((`, 95th percentile |
| --- | --- | --- | --- | --- |
| main at [`cbf77b5`](https://github.com/codekiln/logseq-gardener/commit/cbf77b5) | 4 | 92.6 ms | 127.3 ms | 19.8 ms |
| this change | 20 | 2.6 ms | 3.1 ms | 17.1 ms |
| this change | 4 | 4.8 ms | 6.7 ms | 17.8 ms |
| this change | 1 | 9.5 ms | 11.0 ms | 18.9 ms |

On main, a completion request rebuilt the page name list whenever the buffer's links changed. An editor's auto-pairing writes `]]` after `[[`, so every keystroke in a link changed the links, and each request paid for the rebuild.

Other measurements, taken on 2026-12-18 on a local copy of logseq-encode-garden newer than the pinned commit, with 16,089 page names in lsg's completion list:

- The page search alone, over the 16,089 names, for each prefix of `mise file task`: slowest 2.2 ms on 20 cores and 9.3 ms on one core. Building its index takes about 25 ms.
- The browser engine's page search in Node 26 over the same names: slowest 31 ms, and 32 ms to build its index. The published site holds only published pages and their aliases, a shorter list.
- Rebuilding the language server's name list after a title or alias changes takes about 100 ms. The first character typed into an empty page makes it a page: applying that keystroke takes about 57 ms, and the first page name request after it rebuilds the list, about 110 ms.

## Goals / Non-Goals

**Goals:**

- For the same typed text, completion after `[[`, `#` and `#[[` lists the names Logseq's `[[` menu lists, in the same order, in the menu LazyVim shows.
- After `tags::`, `alias::` and `aliases::`, completion lists page names in that same order. Logseq lists the values already written for the key there, and [Issue #1212 · Completion after tags:: offers every page name where Logseq offers the tags already written](https://github.com/codekiln/logseq-gardener/issues/1212) tracks that difference.
- The published site's page search and `lsg search` return Logseq's search dialog results, from the same port.
- A completion request after a keystroke stays within a time budget that CI checks.

**Non-Goals:**

- Match the `((` menu's block search to Logseq's. The block search is unchanged, and its time is in the budget.
- Make the first keystroke in a new page, and the first page name request after it, faster. Main has the same costs. [Issue #1213 · The first keystroke in a new page and the first `[[` completion after it are slow on a large garden](https://github.com/codekiln/logseq-gardener/issues/1213) tracks them.

## Decisions

### Port Logseq's page search instead of tuning lsg's rules

The Rust module `page_search` and the browser engine's `page-search.js` port Logseq's normalization, Fuse.js 6.4.6's Bitap search step for step, including its 32-character pieces for long queries and its scoring, and Logseq's filtering after Fuse. Tuning lsg's rules could match the cases someone thought of. A port can be checked against the real Fuse.js name by name: `mise run search:page-fixture` runs Fuse.js 6.4.6 and remove-accents 0.4.2 from npm over a list of curated names and names sampled from logseq-encode-garden, for several hundred queries, and the Rust and browser tests compare both ports with that fixture.

The Rust port gets most of its speed by searching the names on several threads, and it keeps only the best 100 in a heap. Both ports also skip a name whose lower bound on score, from the characters and letter pairs of the query missing from the name, cannot beat the 100th best. On real page names about three quarters of the names fall within Fuse's threshold, and the 100th best score is near 0.81, so the skip saves little. The design keeps the skip because it never changes a result, which the fixture checks in both ports, and it is cheap to run. It is not free to keep: the Rust bound is about a hundred lines and the browser's is about fifteen, and on today's names it buys little speed. If it ever gets in the way of a change to the search, removing it costs only speed.

### Break ties as Logseq's index does

The port gives each name its place in Logseq's index, computed from ClojureScript's hash, and breaks ties between scores by that place, whatever order the names arrive in. The fixture generator puts names in the same order before it builds the real Fuse.js index. The alternative, breaking ties by lsg's own order of names, matched the app on short lists and differed on most lists of 100 names, because it kept different names at the cut. The hash depends on the spelling Logseq keeps for a page, so a page lsg spells differently can move ([Issue #1214 · lsg keeps a different spelling than Logseq for a name written in several letter cases](https://github.com/codekiln/logseq-gardener/issues/1214)).

### Make the editor keep the server's order

Each completion item's `filterText` is the typed text, so every item ties on the editor's own match score and the editor keeps the order of `sortText`. The alternative, sending the name and relying on each editor's ranking, is what failed. Every completion list is marked incomplete. A client that kept a complete list would filter the next keystroke against the old typed text and hide every item. The client asks the server on each keystroke instead, which the budget covers.

### Completion and the published site run the same search over different page lists

codekiln asked in [Issue #1204 · LazyVim completion lists an alias typed in another letter case below worse matches](https://github.com/codekiln/logseq-gardener/issues/1204) for completion to use the published site's search index. Completion uses the site's search code but keeps its own list of names, because Logseq's `[[` menu offers pages the site keeps private: unpublished pages, names that only links write, journals without files, property key pages and the pages Logseq creates in every graph. One list shared by both would either publish names a person chose to keep private or leave out names Logseq's menu offers. Completion, `lsg search` and the browser engine run the same port, and the same fixture checks it, so two names that appear in both lists come out in the same order in both. This falls short of the single index codekiln asked for.

### The language server keeps the page name list until a page name or the set of open buffers changes

The language server keeps one list of page names, with its search index, between requests, and builds it when a buffer opens or closes, so the first keystroke after opening a page does not wait for it. The list leaves out the names that only open buffers write. Each request adds those names as a small second list, searched with the first and numbered after it. Typing in a buffer therefore never rebuilds the list. After the server clears the list, the next completion request builds it again.

The server clears the list when:

- a title or alias changes, in a buffer or a file;
- the names a file writes change, when that file is not open in a buffer, such as a save from Logseq or a `git pull`;
- a property key first appears in the garden or its last line goes;
- the set of open buffers changes.

Saving a buffer changes nothing, because the server already reads the buffer's text. The published site builds its index from the garden when it is published.

### Set a time budget for each keystroke

`mise run lsp:typing` fails when the 95th percentile of page name requests is over 20 ms or one is over 50 ms, and when the 95th percentile of block requests is over 50 ms or one is over 100 ms. CI runs it on the logseq-encode-garden commit the benchmark jobs pin. The page name budget is about twice this change's time on one core, so a slower CI runner still passes. On four cores, main takes more than four times the budget, as the Measurements table shows. The block budget is about twice today's block search time and guards against a slowdown.

### Check the order in LazyVim

`mise run nvim:lazyvim-check` types after `[[`, `#[[`, `tags::` and `((` in a headless LazyVim, one character at a time, and reads blink.cmp's menu. The check fails when the menu's order differs from the server's `sortText`, and when `mise File Tasks` is not first for `mise file task`. On main the check fails as [Issue #1204 · LazyVim completion lists an alias typed in another letter case below worse matches](https://github.com/codekiln/logseq-gardener/issues/1204) describes.

### Follow Logseq where its menu differs from lsg's old rules

- Blank typed text offers no page names, as Logseq's menu shows none. `:Lsg page` with nothing typed lists no names for the same reason.
- `Fruit/` lists the page `Fruit` first, as Logseq does, and then names that start with `Fruit/`, shortest first, instead of the pages one level beneath it.
- The page being edited is left out.

## Risks / Trade-offs

- [The browser engine is slower than the Rust port, and a phone is slower than a desktop] → The published site searches only published names, and the site's search budgets in `static-search-validation` still apply. Logseq itself runs the slower Fuse.js over every page in the browser.
- [A Fuse.js behavior that the fixture's queries miss] → The fixture includes long queries, accents, other scripts, namespaces and sampled real names. A difference found later becomes a fixture case.
- [Every keystroke now asks the server] → The budget covers each request, and the measurements above show the cost on one core.
- [Clients other than Neovim may show items differently with the typed text as `filterText`] → The typed text matches every item equally, which is what LSP expects from a server that ranks its own results.

## Migration Plan

Editors pick up the new order when they update lsg, with no setting to change. An editor now asks lsg for a new list on every keystroke, where it used to filter the list it already had.
