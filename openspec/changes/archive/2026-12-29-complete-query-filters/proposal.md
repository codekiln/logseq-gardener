## Why

A simple query such as `{{query (task TODO)}}` is a small language of filters. In Logseq Desktop 0.10.15 a person never has to remember that language: the query builder under each simple query lists the filters, then the values of the chosen one, such as the task markers, the property keys and their values, the pages and the dates, and writes the filter into the query text. In LazyVim with `lsg` a person types every filter from memory, and the [Queries audit page](https://codekiln.github.io/logseq-gardener/lsg/Ref/Logseq-Desktop-in-Neovim/Queries/) lists that as a gap ([Issue #1739](https://github.com/codekiln/logseq-gardener/issues/1739)). codekiln's rule for turning Logseq features into LazyVim says a menu becomes completion, so the builder's lists become the completion menu inside `{{query (`. Buttons drawn under the query were the other option, but Neovim draws no buttons, and completion already offers pages after `[[` inside a query.

## What Changes

- Inside `{{query …}}`, after a `(`, completion offers the filter names Logseq's builder and query parser know: `property`, `task`, `priority`, `page`, `between`, `sample`, `all-page-tags`, `namespace`, `page-tags`, `page-property`, `and`, `or`, `not` and `sort-by`. Each item shows an example and a one-line meaning.
- After a filter name, completion offers that filter's values: the task markers, the priorities, the property keys and then the values of the chosen key, the pages, the namespace parents, the tags written in `tags::`, the date words of `between`, the numbers of `sample`, and `asc` or `desc` for `sort-by`.
- The Queries audit page marks the row Works, links where a reader learns it and drops the gap.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: answer completion of a query filter name and of a query filter's values inside `{{query …}}`.

## Impact

- `logseq-gardener-sdk`: a new completion context for a query filter and its values, and the candidates for each filter.
- `logseq-gardener-lsp`: item kinds, detail and documentation for the new candidates.
- Docs: the Queries page of `lsg/Ref/Logseq-Desktop-in-Neovim`, the book lesson that covers queries, and the docs journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
