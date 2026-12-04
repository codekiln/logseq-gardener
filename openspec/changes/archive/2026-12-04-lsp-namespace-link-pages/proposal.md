## Why

Hover on `{{namespace Fruit}}` in `lsg lsp` lists only pages that have a file under `Fruit`, and the namespace parents their titles imply. Logseq 0.10.15 also lists a page that exists only because a block links it, such as `[[Fruit/Quince]]`, because its parser creates a page for every page reference. A reader in Neovim sees a shorter tree than Logseq draws. [Issue #900 — List pages that only links name in a {{namespace}} macro's hover](https://github.com/codekiln/logseq-gardener/issues/900) scopes this change.

## What Changes

- Hover (`K` in LazyVim) on a `{{namespace …}}` macro also lists each page name under the namespace that a link, tag or property value writes and that no page has as its title, with the namespace parents that name implies.
- Each such page takes the spelling of the first document that writes it, in path order.
- Find references (`gr`) on the macro lists the same files as before: a page without a file has no place to open.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` say that the tree includes those pages.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: hover on a `{{namespace …}}` macro lists pages that only links name.

## Impact

- `crates/logseq-gardener-sdk/src/index/namespace_macros.rs`: `GardenIndex::namespace_tree` reads the index's page links under the namespace beside `NamespaceIndex`.
- The published site's Hierarchy section builds its own `NamespaceIndex` from the published pages and does not change.
- No new dependencies, and codekiln's Neovim needs no change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`page-name->map` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L295-L318)
- [Namespace parents of each reference in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L357-L366)
- [`get-namespace-hierarchy` in Logseq 0.10.15's `model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1580)
