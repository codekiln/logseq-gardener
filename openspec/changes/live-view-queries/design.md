## Decision

`render_text` runs a page's own queries, and today's journal's default queries, in one pass against a copy of the garden's references in which the edited page's new text has replaced its file's. The copy stays between renders of the same page, so after the first keystroke only the edited page is read again. A query box that belongs to another page, from a reference section or an embed, still answers `PrepareAgain::Queries`, and so does a page whose saved query another page's references copy. The view redraws the whole page once per change; there is no second pass that draws the page first and its query results later.

## Context

`render_edited` in `crates/logseq-gardener-sdk/src/site/mod.rs` answered `PrepareAgain::Queries` for any text holding `{{query` or `#+begin_query`, and for the build date's journal whenever the garden had default queries. The live view then kept the last page it drew and waited for a save, on every keystroke of today's journal in such a garden.

A query box runs through `site::queries::Queries`, which builds a `QueryGraph` from the site's `References`: the garden-wide `ReferenceIndex` and every page's parsed source. `ReferenceIndex::replace` already swaps one document's contribution and touches only that document's entries; the language server's query index uses it. The prepared site's `References` is shared by every page the preview serves, so a live render cannot change it in place.

Measured on 2026-12-31 on a copy of logseq-encode-garden (about eleven thousand pages), release build, with `tests/live_timing.rs`, on `pages/My___AI___Improvement.md`, which holds one `{{query}}`:

| Approach | Median per keystroke |
|---|---|
| Copy the whole `References`, replace the page | 166 ms |
| Keep the copied index for the next render of the same page | 80 ms |
| Also share the maps that never change through `Rc` | 71 ms |

Of the last, building the `QueryGraph` takes about 13 ms and replacing the page about 18 ms. A 227 KB page without a query renders in 17 ms. The first keystroke on a page with a query still pays for the copy of the index, about 80 ms more.

Options weighed:

- **Two passes**: draw the page with the last save's results marked as old, then run the queries and send a second update. The issue suggested this if one pull request was too much. At about 70 ms the single pass is inside the 150 ms Neovim waits between sending changes, so a second update would add a state the browser shows for a moment and code in the live view to send it, for little gain.
- **Change the prepared references in place and undo the change after the render**: no copy at all, but every cache keyed by a block of the edited page, such as rendered reference copies and breadcrumbs, would need clearing and restoring, and a panic mid-render would leave the prepared site wrong.
- **An incremental `QueryGraph`**: would remove the 13 ms graph build, but adds a replace path to the evaluator's facts for a small gain. Left for a measurement that shows it matters.

## Goals / Non-Goals

**Goals:**

- Today's journal and any page with its own query redraw as the person types, with results that match a save.
- A keystroke after the first on such a page costs time that grows with the page, plus the query run.

**Non-Goals:**

- Redraw other pages whose query results include the edited page's blocks, such as a dashboard page open in a second browser tab. The view draws only the edited page from new text, as it does for other cross-page changes.
- Run a query in a reference section or an embed against the new text, or a query whose block another page's references copy. Each would need results files apart from the ones the prepared site serves, which a fresh preparation never writes.

## Decisions

### Copy the references once per page, replace the page in the copy

`References::with_page` takes a copy of the index, replaces the edited page's contribution in it, and shares every other map of the prepared `References` through `Rc`. The preview closure keeps the copy in a cell keyed by route, and `References::into_index` hands it back after the render. A render of another page with its own query replaces the copy with one for that page. Only a panic during the render loses the copy, and the next render then makes a fresh one. A copy that holds text whose render answered `Queries` is safe to reuse, because `ReferenceIndex::replace` removes the page's stored entries before it adds the new ones.

The leading properties cannot change in a render that gets this far (that answers `PageProperties`), so the page's property targets are the prepared ones and need no copy.

### Give the page body its own query boxes

`EditedParts` carries the edited page's boxes as a `&dyn PageQueries`, a trait over the box renderer that adds the default journal queries, the fragment files and the pages boxes were numbered for. `page_body` uses those boxes for the outline and the default queries, and the prepared boxes for the reference sections, whose block copies the prepared `References` caches.

### Refuse a query box whose results files another page loads

A query box writes its results to fragment files named after its page and its number on that page, and every page the preview serves shares those files. The live render writes the edited page's files again, so it refuses whenever a page other than the edited one loads them:

- the reference sections of the edited page show a query, whose box belongs to another page;
- the live boxes numbered a box for a page other than the edited one, which an embed causes;
- before the render, the saved page holds a query in, or under, a block that another page's Linked or Unlinked References list. That page's copy of the block loads the edited page's results files. `ReferenceIndex::listed_elsewhere` names the listed blocks.

A page that drops a query while the person types leaves its higher-numbered results files in place until the next preparation; no page loads them.

## Risks / Trade-offs

- [Memory: the copied index stays alive while the person edits a query page] → One copy at a time, replaced when another query page is edited. On logseq-encode-garden it is the same size as the prepared index.
- [A very slow query delays the whole redraw] → The live view already renders only the newest text after a burst of changes, so a slow render skips intermediate keystrokes instead of queuing them. The timing program measures a query page so a regression shows.
- [Another page's query results go stale until a save] → Stated as a non-goal, and the prepared site's behavior before this change.
