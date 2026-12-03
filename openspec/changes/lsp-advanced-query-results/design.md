## Context

The SDK's [`query.rs`](https://github.com/codekiln/logseq-gardener/blob/main/crates/logseq-gardener-sdk/src/query.rs) reads a `#+BEGIN_QUERY` map with `parse_advanced`. A `:query` in the simple language becomes a `SimpleQuery`, which `QueryGraph::evaluate` answers; [PR #755](https://github.com/codekiln/logseq-gardener/pull/755) already runs it for a `{{query …}}` in the language server. A Datalog `:query` becomes a `DatalogQuery`, which [`query_advanced.rs`](https://github.com/codekiln/logseq-gardener/blob/main/crates/logseq-gardener-sdk/src/query_advanced.rs) runs over page records with `run_advanced`. The publisher passes it every published page with its leading properties. The Datalog subset matches pages only.

## Goals / Non-Goals

**Goals:**

- `gr` on a `#+BEGIN_QUERY` block lists what its `:query` matches, with the options Logseq applies to the list.
- The episode query on `GitP/A` in codekiln's garden lists its episodes within the epic's target of 100 ms at the 95th percentile.

**Non-Goals:**

- Run a Datalog `:query` over blocks, such as one on `:block/marker`. The publisher's Datalog subset matches pages only, and codekiln's garden has no such query.
- Show a `:view` in Neovim. A view is HTML, and the editor's list of places has no room for it.

## Decisions

### The block from its first line to `#+END_QUERY`

The cursor anywhere from the start of the line that holds `#+BEGIN_QUERY` to the end of `#+END_QUERY` lists the matches, so `gr` on the bullet works. The text before `#+BEGIN_QUERY` on its line may hold only the bullet and indentation, which also covers a block whose query follows a property line, as on `GitP/A`. A block without `#+END_QUERY` is no query. Letter case does not matter, as in Logseq.

### One answer type for both kinds of query

A simple `:query` answers with blocks or pages as a `{{query …}}` does, with `:remove-block-children?` passed to the evaluator. A Datalog `:query` answers with pages. Each page record carries the document's path as its key, its title and its leading properties, so the rows lead back to files. Documents without a title, such as a journal file whose name is not a date, are left out.

### The rows in place of a `:view`

`run_advanced` returns no rows when the map has a `:view`. The index runs the query with the view removed, so the list holds the rows the `:result-transform` left, in its order. The episode query sorts by page name in reverse, and the list shows the newest episode first.

### Errors as text

`QueryFailure` holds either the reader's `QueryError` or the message of a failed Datalog run. The server already shows the error's text in its answer and as a warning.

## What Neovim showed

In headless Neovim with codekiln's LazyVim configuration and a release build of this branch, a references request on line 9, 12 or 20 of `pages/GitP___A.md` in codekiln's garden listed 21 pages, starting with `GitP/A/Session/26/11/25-Wed`, `26/11/23-Mon` and `26/11/22-Sun`. The first request took 33 ms; 20 later requests took 19 ms at the median and 20 ms at the 95th percentile.

## Risks / Trade-offs

- [Each Datalog query builds a page record for every document] → On codekiln's garden of about ten thousand documents a request takes about 20 ms, so the records are built per request with no cache.
- [A `:result-transform` that returns something other than pages fails] → The warning names what it returned, as the publisher's box does.

## Resolved Questions

### 1 - Which part of the block lists the matches?

The whole block, from the start of the line that holds `#+BEGIN_QUERY` to the end of `#+END_QUERY`.

### 2 - What does a Datalog query with a `:view` list?

The rows the query and its `:result-transform` leave, in their order. The view is left out.

### 3 - What does a Datalog query over blocks answer?

An error that names the form outside the subset, such as `(:block/marker)`, and a warning with the same text.

## Open Questions

None.
