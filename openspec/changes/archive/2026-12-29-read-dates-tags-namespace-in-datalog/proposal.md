## Why

Logseq 0.10.15's guide to advanced queries lists blocks scheduled or due in the next seven days by reading `:block/scheduled` and `:block/deadline`, and pages with a tag by reading `:block/tags` ([Advanced Queries](https://github.com/logseq/docs/blob/master/pages/Advanced%20Queries.md)). Logseq's built-in query rules `page-tags`, `all-page-tags` and `namespace` read `:block/tags` and `:block/namespace` ([`rules.cljc`](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc#L68-L159)). In LazyVim, `gr` in such a `#+BEGIN_QUERY` block and `\jn` for such a default query show a warning that names the attribute. [PR #1866](https://github.com/codekiln/logseq-gardener/pull/1866) added `or`, `not` and rules to the Datalog engine and left these attributes for [Issue #1865](https://github.com/codekiln/logseq-gardener/issues/1865).

## What Changes

- A Datalog query can read a block's `:block/scheduled` and `:block/deadline`, each the date of its last `SCHEDULED: <…>` or `DEADLINE: <…>` line as a `yyyyMMdd` number, and a pulled block holds them.
- A query can read a page's `:block/tags`, the pages its `tags::` property names, and `:block/namespace`, the page named by its name up to the last `/`.
- Over a garden, a page that a `tags::` property or a namespace names exists for the query even with no file, as Logseq creates it.
- A data pattern may use `_` as its entity, as Logseq's `all-page-tags` rule does.
- Every one of Logseq's built-in query rules now runs, so `(page-tags ?p #{"book"})`, `(all-page-tags ?p)` and `(namespace ?p "project")` list results in `gr` and `\jn`.
- The published site runs `:block/tags` and `:block/namespace` over its published pages; it still refuses queries over blocks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-advanced-queries`: the subset gains the four attributes and `_` as an entity; a new requirement says how Logseq stores them; the built-in rules all run.
- `garden-queries`: the example of a form outside the subset becomes `:block/parent`.
- `garden-index`: the example of a default query `lsg` can't run becomes `:block/parent`, and a scenario runs default queries over planning dates, tags and namespaces.
- `language-server`: the examples of a query `gr` and `\jn` can't run use `:block/parent`.

## Impact

- `crates/logseq-gardener-sdk/src/query_datalog.rs`: the attributes, the source's new methods, page links by name, and `_` as an entity.
- `crates/logseq-gardener-sdk/src/index/datalog.rs`: planning dates per block, and the pages tags and namespaces name.
- `crates/logseq-gardener-sdk/src/query_advanced.rs`: the publisher links its pages by tag and namespace.
- `crates/logseq-gardener-sdk/src/query_page.rs`: one reading of a `tags::` value, shared with the simple query evaluator.
- Docs: the Queries audit rows and gap table, the compatibility page, the `\jn` key page, and today's journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
