## Context

Logseq 0.10.15 gives a block a reference to each page its properties name. For a key in [`separated-by-commas?`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/text.cljs#L141-L163), which joins `alias`, `aliases` and `tags` with the garden's `:property/separated-by-commas`, the parsed value is a set of page names, and [`get-page-ref-names-from-properties`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L165-L185) adds each one to the block's references. A simple query for a page matches a block through its path references ([the `page-ref` rule](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc#L140-L143)), so `{{query [[Ann Lee]]}}` lists a block that writes `authors:: Ann Lee`.

[PR #881 — read the keys in :property/separated-by-commas as page names](https://github.com/codekiln/logseq-gardener/pull/881) taught the index's occurrences to read those keys, which serve tokens, definition, completion and find references on a page name. Query matches come from another place: `QueryIndex` keeps one `Contribution` per document, built by `Contribution::from_document`, which reads only `alias::`, `aliases::` and `tags::` as lists. The published site, the garden graph and the `lsg` query commands build their references with the same function.

## Goals / Non-Goals

**Goals:**

- In Neovim, `gr` on a `{{query [[Ann Lee]]}}` or a simple `#+BEGIN_QUERY` for `Ann Lee` lists a block that writes `Ann Lee` under one of the garden's comma-separated keys, as Logseq's query shows it.
- A change to the setting takes effect at the next query, with no restart.

**Non-Goals:**

- Published sites, the garden graph and the `lsg` commands other than `lsg lsp`. They keep calling `Contribution::from_document`; a later issue can pass them the keys.

## Decisions

### Add a constructor that takes the keys

`Contribution::from_document_with_keys` takes the lower-case keys as a slice, and `Contribution::from_document` calls it with none. `from_document` has many callers in the site, the graph, the query commands and their tests, and only the language server reads the garden's settings today, so the new constructor leaves every other caller unchanged. A key in the list reads its value with `linkable_property_names`, the function that reads `tags::`, so a quoted value names no page and a `[[link]]` inside the value names its page once.

### Pass the keys from the garden index

`GardenIndex::contribution` passes `settings.comma_separated_properties`. The language server already marks every document as changed for the next query when `logseq/config.edn` changes, and `GardenIndex::reload` has read the new settings by then, so the next query rebuilds each contribution with the new keys.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration, on a scratch garden whose `logseq/config.edn` writes `:property/separated-by-commas #{:authors}`, whose `pages/Notes.md` writes `- Book` with `authors:: Ann Lee, Bo Chen` under it, and whose `pages/Shelf.md` writes `- {{query [[Ann Lee]]}}`, `textDocument/references` on the query answered:

- with a release build of this branch: the first line of `pages/Ann Lee.md` and the block in `pages/Notes.md`;
- with the installed v0.0.83: the first line of `pages/Ann Lee.md` only.

On the encode garden, five starts of the branch's release build each ran `{{query [[Logseq/Entity]]}}` once and then five more times. With the garden's own settings the first query took 2,029 ms at the median and later ones 128.7 ms; with `#{:type :see-also}` added to a copy of its settings, 1,949 ms and 124.5 ms. Both answered with the same blocks, since the encode garden writes those values as links.

## Risks / Trade-offs

- [The published site's linked references and the `lsg` query commands still leave the block out] → The same garden answers a query differently in Neovim and in a published site until a later change passes the keys there as well.

## Resolved Questions

### 1 - Does the page `Ann Lee` stay in its own query's answer?

Yes. A query for a page also matches the blocks of that page, as before this change, so the answer holds `pages/Ann Lee.md` and `pages/Notes.md`.

## Open Questions

None.
