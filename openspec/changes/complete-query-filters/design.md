## Context

Logseq 0.10.15 draws a query builder under each simple query ([`builder.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/builder.cljs#L421)). Its `+` button lists the filters, in this order for blocks: page reference, property, task, priority, page, full text search, between, sample; and for pages: all page tags, namespace, tags, property, sample; then the operators `and`, `or` and `not` ([`frontend/handler/query/builder.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/query/builder.cljs#L11-L25)). Choosing one lists its values (`query-filter-picker`):

| Filter | What Logseq lists | What it writes |
|---|---|---|
| property | every property key, then that key's values and "Select all" | `(property key value)`, or `(property key)` |
| task | the built-in markers, several at once | `(task TODO DOING)` |
| priority | `A`, `B`, `C`, several at once | `(priority A)` |
| page, page reference | every page name | `(page [[name]])`, `[[name]]` |
| namespace | every namespace parent | `(namespace [[parent]])` |
| tags | every tag on a page | `(page-tags [[tag]])` |
| between | a date picker for the start and the end | `(between [[Dec 1st, 2026]] [[Dec 29th, 2026]])` |
| sample | the numbers 1 to 100 | `(sample 10)` |
| full text search | a text box | `"words"` |

The markers are `NOW`, `LATER`, `DOING`, `DONE`, `CANCELED`, `CANCELLED`, `IN-PROGRESS`, `TODO`, `WAIT` and `WAITING` ([`logseq/db/default.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/default.cljs#L6-L10)). The query parser also reads `sort-by`, `page-property`, the old name `todo`, the date words `today`, `yesterday` and `tomorrow`, relative days such as `-7d` and `+1w`, and `between created-at …` and `between last-modified-at …` ([`query_dsl.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L20-L116)).

`lsg lsp` already completes a page name after `[[`, also inside a query. It completes nothing else inside a query.

## Goals / Non-Goals

**Goals:**

- Offer every filter and every value list the builder offers, as completion inside `{{query (`.
- Spell each filter the way the query text writes it, so the menu also helps a person learn the language.

**Non-Goals:**

- Advanced queries in `#+BEGIN_QUERY`, which are Datalog maps.

## Decisions

### A menu becomes completion

The builder's lists become the completion menu, per [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md). A filter name is offered for a word typed right after a `(` inside an open `{{query` on the cursor's line; a value is offered for a later word inside a filter's parentheses. Inside `[[`, the existing page completion keeps answering.

### Filter names as the query text writes them

The menu lists `property`, `task`, `priority`, `page`, `between`, `sample`, then `all-page-tags`, `namespace`, `page-tags` and `page-property`, then `and`, `or`, `not`, then `sort-by`: the builder's block filters, its page filters and its operators, in its order, spelled as the query text spells them. The builder's "property" for pages writes `page-property`, and its "tags" writes `page-tags`. Its "page reference" and "full text search" have no name in the text, only `[[` and `"`, so they are left out. `sort-by` is not in the builder, but the parser reads it and lsg's query engine runs it. Each item's detail is an example, such as `(task TODO DOING)`, and its documentation says what the filter matches, so a person learns the filter from the menu.

Choosing a name writes the name and a space, and a `)` when none follows, with the cursor after the space, ready for a value. `all-page-tags` takes no value, so the cursor goes after its `)`.

### Values, filter by filter

- `task` and `todo`: the markers in Logseq's order, without those the filter already lists.
- `priority`: `A`, `B` and `C`, without those already listed.
- `property` and `page-property`: the property keys, as the property key menu lists them; after a key, its values, as the property value menu lists them. A value with white space, a `(` or a `)` is written in double quotes, as the builder's `->dsl` writes a string; a value that is one `[[link]]` is written as it is, as `->dsl` writes a page reference. The builder's "Select all" is the filter without a value, so it has no item.
- `page`: the page names, ranked by Logseq's page search as after `[[`, written `[[name]]`.
- `namespace`: the namespace parents, written `[[parent]]`.
- `page-tags`: the names written in `tags::` values, written `[[name]]`, without those already listed. lsg counts tags written on blocks too, where Logseq lists only page tags; a block's `tags::` is rare, and offering it costs a person one extra item.
- `between`: `today`, `yesterday`, `tomorrow`, `-7d`, `-30d`, `-1y` and `+7d`; first in the clause, also `created-at` and `last-modified-at`, and after one of those, `now`. The builder writes journal links from a date picker; the parser reads the words too, and they keep a query current as days pass, which a fixed date does not. A journal link can still be typed after `[[`.
- `sample`: the numbers 1 to 100, as the builder lists them.
- `sort-by`: the property keys, then `asc` and `desc`.
- `and`, `or` and `not` take clauses, so a word after them gets nothing; a `(` after them gets the filter names.

### No new trigger character

The menu opens on `(`, already a trigger, and on each typed letter, as LazyVim's completion opens it. A space as a trigger would ask the server on every space typed in prose, so a value list opens once its first character is typed, or with `Ctrl-Space`.

## Risks / Trade-offs

- [A query that spans lines is not read] → Logseq writes `{{query …}}` on one line, and the builder does too.
- [`page-tags` lists block tags too] → Recorded above; an extra item does not make a wrong query.
