## Context

Logseq 0.10.15 creates a page for every page reference a block writes, and for each namespace parent of a namespaced reference ([`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L295-L318), [references and their namespace parents](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L357-L366)). `{{namespace X}}` lists every page whose namespace chain reaches `X` ([`get-namespace-hierarchy`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1580)), so a page that only a link names appears in the tree.

Since [PR #896 — list the pages of a {{namespace}} macro on hover and gr](https://github.com/codekiln/logseq-gardener/pull/896), `GardenIndex::namespace_tree` reads names from `NamespaceIndex`, which holds documents' titles and the namespace parents they imply. `GardenIndex` also keeps `page_links`: each page name the documents write, by its reference key, with the documents that write it.

## Goals / Non-Goals

**Goals:**

- Hover on the macro lists the tree Logseq draws, including pages that only links name, with no change to codekiln's configuration.

**Non-Goals:**

- The published Hierarchy section. It builds its own `NamespaceIndex` from the published pages.

## Decisions

### Read linked names from `page_links` when the tree is asked for

`page_links` is a sorted map, so the names under a namespace are one range of keys that start with the namespace's key and a `/`. `namespace_tree` adds each key that no title or namespace parent already lists, and each of its parents below the namespace. Adding linked names to `NamespaceIndex` itself would keep a second count per name in step with every insert and remove, for a request that reads one range.

### Spell a linked name as its first writer does

A key is lower case, so the label comes from the first document that writes the name, in path order, and its first occurrence there. Logseq keeps the spelling of the first block it parses, which depends on the order it reads files; path order gives the same answer on every request. The slash Logseq drops from each end of a reference goes, so `[[Nuts/Walnut/]]` lists `Walnut`.

### Leave out names with a space at either end

Logseq keeps `[[Fruit/Fig ]]` apart from `Fruit/Fig`, and no page title has such a space, as `has_outer_space` in `page_names.rs` describes. Listing it would show two rows that read the same.

### Locations follow the name

Each row's file is the document the name leads to, as before. A linked name that is a page's alias leads to that page's file; any other linked name has none, so `gr` leaves it out and hover lists it. An alias and its page can both be under the namespace, so `gr` lists each file once.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on the encode garden's `Py` page, which holds `{{namespace Py}}`:

- `K` on the macro listed the pages with files as before, and also names that only links write, such as `Concept` with `ASGI` under it, `Context Manager`, `Editable Install`, and `Lib` with `behave`, `black` and `LibCST` under it.
- `gr` listed the `Py___…` page files, and pages elsewhere whose `alias::` is a linked name, such as `behave.md` for `[[Py/Lib/behave]]`. Before each file was listed once, a page such as `Py___Dataclass.md` appeared twice, for its title and for its alias `Py/Dataclasses`.
- On this garden of about 10,700 pages and journals, hover took 0.77 ms on the first request and 0.48 ms on the next, measured from Neovim's `request_sync`, against 0.26 ms for the tree without linked names in [PR #896](https://github.com/codekiln/logseq-gardener/pull/896).

## Risks / Trade-offs

- [A namespace that many documents link makes a long scan] → The scan reads only the keys under the namespace and one occurrence list per new name.

## Resolved Questions

### 1 - Which spelling labels a linked page?

The first document in path order that writes it. Logseq's choice depends on the order it parses files, which `lsg lsp` cannot reproduce.

## Open Questions

None.
