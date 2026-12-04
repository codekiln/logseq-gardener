## Why

In Logseq 0.10.15, `{{namespace Fruit}}` draws the tree of pages under `Fruit` in place of the macro. In Neovim the macro is plain text, so the reader cannot see which pages it lists without leaving the editor. [Issue #895 — Show the pages a {{namespace}} macro lists on hover and gr in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/895) scopes this change.

## What Changes

- Hover (`K` in LazyVim) on a `{{namespace …}}` macro shows the tree Logseq draws: `Namespace` and the namespace's name, then a nested list of the pages under it, each labelled by its last segment.
- Find references (`gr`) on the macro lists the file of each page under the namespace, as `gr` on a `{{query …}}` lists the pages it matches.
- The argument can be a name or a link, such as `{{namespace [[Fruit]]}}`, in any letter case.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe both answers.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: hover and find references on a `{{namespace …}}` macro.

## Impact

- `crates/logseq-gardener-sdk/src/index/namespace_macros.rs` adds `GardenIndex::namespace_at` and `NamespaceTree`, built on `NamespaceIndex`, which already lists a namespace's descendants for the published Hierarchy section. `queries.rs` shares its macro scanner with it.
- `crates/logseq-gardener-lsp/src/features/hover.rs` and `references.rs` answer from it. No new dependencies, and codekiln's Neovim needs no change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`macro-cp` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1464-L1486)
- [`namespace-hierarchy` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1443-L1462)
- [`get-namespace-hierarchy` in Logseq 0.10.15's `model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1580)
