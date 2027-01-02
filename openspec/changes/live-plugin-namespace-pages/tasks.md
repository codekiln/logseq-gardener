## 1. Server

- [ ] 1.1 Add `pages::namespace` in `live/pages.rs`: the pages `namespace_tree` lists, each in `host.getPage`'s shape with `namespace`, flat or as a tree with `children`, with unit tests for depth, order, link-only names, namespace parents with no file and an unknown name
- [ ] 1.2 Add `ToMain::Namespace` and `GET /_lsg/live/namespace` behind the live view's token
- [ ] 1.3 Add integration tests in `tests/lsp_live_view.rs` for the cases the spec lists

## 2. Host

- [ ] 2.1 Add `getPagesFromNamespace` and `getPagesTreeFromNamespace` to the live host module and the published host object, each in its alphabetical place
- [ ] 2.2 Add `tests/live-host-get-pages-from-namespace.test.cjs` for the argument checks and the frozen answer

## 3. Docs and release

- [ ] 3.1 Document both calls in `lsg/Ref/Plugin-Host-API` and update the plugins row of the Logseq Desktop in Neovim audit
- [ ] 3.2 Add the journal entry file and the pull request's Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
