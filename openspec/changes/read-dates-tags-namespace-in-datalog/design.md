## Context

[PR #1866](https://github.com/codekiln/logseq-gardener/pull/1866) runs `or`, `not` and rules over the pages and blocks a `DatalogSource` gives. Each attribute has a kind of entity that holds it, and `values` reads it from the source. Logseq's built-in rules are copied as text; the `page-tags`, `all-page-tags` and `namespace` rules failed because their bodies read `:block/tags` and `:block/namespace`.

How Logseq 0.10.15 stores the four attributes in a file graph:

| Attribute | Entity | Value | Source |
|---|---|---|---|
| `:block/scheduled`, `:block/deadline` | block | the date as `yyyyMMdd`; the last line of each kind wins | [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L254-L270) |
| `:block/tags` | page | the pages the page's `tags::` names; a Markdown block gets none, since only an Org heading has tags | [`extract.cljc`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L96-L102), [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L398-L404) |
| `:block/namespace` | page | the page named by the name up to the last `/`, created when missing | [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L287-L318) |

Neither of codekiln's gardens holds an advanced query that reads these attributes (searched on 2026-12-29). logseq-encode-garden's `Omarchy/Hypothesis` page uses the simple query `(and (namespace "Omarchy/Hypothesis") (page-property :status "open"))`; its advanced form is a test case, beside the guide's examples.

## Goals / Non-Goals

**Goals:**

- Read the four attributes as Logseq stores them, so every built-in rule and the guide's deadline and tag examples run.
- Give tag pages and namespace parents with no file a page, as Logseq does, so a rule that joins through them finds its results.

**Non-Goals:**

- `:block/tags` on a block. A Markdown graph has none.
- Other attributes, such as `:block/parent`, `:block/alias` or `:block/uuid`.
- `:find` shapes other than `(pull ?x [*])`, such as the guide's `:find ?name`.

## Decisions

### Read planning dates from the block's own text

`:block/scheduled` and `:block/deadline` reuse `planning_dates`, the reader behind `lsg`'s list of scheduled and deadline blocks, on the block's text from its bullet to the next block. Both features then agree on which lines count, such as none inside a fenced code block.

Considered: storing the dates in `QueryGraph`'s block facts when the graph is built. It would read every block's dates for every query; only a query that reads the attribute needs them.

### Link tags and namespaces by lower-case name among the query's pages

`PageLinks` maps each page's tags and namespace to page numbers by lower-case name, once per query run, for the garden and the publisher alike. Logseq links by `:block/name`, the lower-case name, so an alias named by a tag is the alias's own page, as in Logseq's database, and not the page it points to.

Considered: resolving each name through the index's page lookup, which follows aliases to their target. It would link a tag to a page Logseq doesn't link it to.

### Add the pages tags and namespaces name before numbering pages

Over a garden, `linked_page_names` lists each tag and namespace parent, and their own parents, that no page record has, and each becomes a page without a file. A journal name becomes the journal's page. The publisher adds none: it runs over published pages, and a name with no published page links nothing.

### `_` as the entity is a variable of its own

`[_ :block/tags ?p]` gets a fresh variable that no query can name, so the pattern scans every page and binds `?p`, as Datascript reads it.

### Keep `:block/parent` as the example of a form outside the subset

The tests and scenarios that showed `:block/scheduled` as unsupported now show `:block/parent`, an attribute Logseq's guide uses that the subset still doesn't read.

## Risks / Trade-offs

- [A tag page with no file is a page in `[?p :block/name]`] → Logseq's database has the same page, so a query lists it in both; a result without a file still gives no location in `gr`.
- [Lower-case names compare, where Logseq also normalizes Unicode] → Names that differ only in Unicode form are rare in a garden; the index's own names compare the same way.
