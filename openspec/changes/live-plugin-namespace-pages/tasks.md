## 1. Server

- [x] 1.1 Add `pages::namespace` in `live/pages.rs`: the pages `namespace_tree` lists, each in `host.getPage`'s shape with `namespace`, flat or as a tree with `children`, with a unit test for how `nest` builds the tree
- [x] 1.2 Add `ToMain::Namespace` and `GET /_lsg/live/namespace` behind the live view's token
- [x] 1.3 Add integration tests in `tests/lsp_live_view.rs` for depth, order, link-only names, namespace parents with no file, hidden pages, a journal and an unknown name

## 2. Host

- [x] 2.1 Add `getPagesFromNamespace` and `getPagesTreeFromNamespace` to the live host module and the published host object, each in its alphabetical place
- [x] 2.2 Add `tests/live-host-get-pages-from-namespace.test.cjs` for the argument checks and the frozen answer

## 3. Docs and release

- [x] 3.1 Document both calls in `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit has no row for the plugin API, and this changes nothing a person does in Neovim, so it stays as it is
- [x] 3.2 Add the journal entry file and the pull request's Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, and time the largest namespaces
