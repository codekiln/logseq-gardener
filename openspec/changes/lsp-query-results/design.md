## Context

The SDK's [`query.rs`](https://github.com/codekiln/logseq-gardener/blob/main/crates/logseq-gardener-sdk/src/query.rs) parses Logseq's simple query language and evaluates it with `QueryGraph` over a `ReferenceIndex`. The publisher builds that index from the pages it selects, keyed by route. The language server's `GardenIndex` holds every document but no `ReferenceIndex`, and the parser keeps no link inside a macro as an occurrence, so `[[Fruit/Pear]]` inside `{{query [[Fruit/Pear]]}}` is no link to the server.

## Goals / Non-Goals

**Goals:**

- `gr` on a simple query lists what the query matches, in the order and with the trimming Logseq uses.
- A query after the first answers within the epic's target of 100 ms at the 95th percentile on codekiln's garden.

**Non-Goals:**

- List the matches of a `#+BEGIN_QUERY` block. The advanced evaluator needs the query's `:inputs` and Datalog support that the publisher reads from other parts of the page.
- Keep the query index current after an edit in under 100 ms. `ReferenceIndex::replace` rebuilds the link maps of the whole garden.

## Decisions

### Find references on the macro

A query is a list of places, and find references already answers with a list of places that LazyVim shows in a picker. The cursor anywhere between the macro's first `{` and its last `}`, or just after it, lists the matches. A code lens per query was the alternative: it adds a request per visible page and a line above each query.

### Pages keyed by `PageId`

The query index keys pages by `GardenIndex::page_id`, so a page without a file, such as `[[tmux]]` with no `pages/tmux.md`, is a page the query can name. An ambiguous name resolves to no page, as the publisher resolves it.

### A cached index with changed documents

Reading the references of every document takes about a second on codekiln's garden of 10,724 documents, and building the reference index about 0.7 s. `QueryIndex` keeps the built index in the server. Opening, changing or closing a buffer and a file change on disk mark the document. The next query replaces the marked documents' contributions. A change to a marked document's title or aliases, a refreshed folder and a new `logseq/config.edn` build the index again, because they can change what any link names.

### A block is its first line

A block match is the range from its bullet to the end of that line, so the picker shows the line. A match in a page's leading properties starts at the start of the file. A page match is the start of the page's file.

## What Neovim showed

In headless Neovim with codekiln's LazyVim configuration and a release build of this branch, a references request on `{{query [[Fruit/Pear]]}}` in a copy of the fixture garden listed eight blocks across five files, and one on `{{query (task TODO)}}` listed `- TODO buy more [[fruit/apple]]`. LazyVim maps `gr` to its references picker, so the dotfiles need no change.

With a release build of this branch on codekiln's garden, the query `{{query (page-property preset-synth-microfreak-category [[…/Bass]])}}` on line 170 of `pages/AI___Audio___Q___Which models can listen to a recording of a synth preset and describe its sound qualities%3F.md` returned 54 matches. The first request took 1.9 s, 20 later requests took 70 ms at the median and 73 ms at the 95th percentile, and requests right after an edit to another page took 400 ms at the median and 406 ms at the 95th percentile.

## Risks / Trade-offs

- [The first query after the server starts takes about two seconds on a large garden] → The time is spent once per server, and the documentation says so.
- [A query after an edit takes about 400 ms] → A follow-up can make `ReferenceIndex::replace` update the link maps of one document.
- [A `{{query` written in inline code is read as a query] → `gr` on it lists matches where Logseq shows the text. The cost is one picker the reader closes.

## Resolved Questions

### 1 - Which request lists the matches?

Find references, on the query macro.

### 2 - What does a query that returns pages list?

The start of each page's file. A page without a file has no place and is left out.

### 3 - What does a query that does not parse answer?

An error with the parse error, and a `window/showMessage` warning with the same text.

## Open Questions

None.
