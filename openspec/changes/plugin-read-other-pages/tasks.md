## 1. Server

- [ ] 1.1 Add `pages.rs` under the live feature: find a page by name as the design says, and build a page's block tree from its text, with unit tests for the tree, pre-blocks, properties, uuids and fenced `- ` lines
- [ ] 1.2 Add `ToMain::Page` and answer it in the main loop, reading the open page's text from the buffer that made its latest version
- [ ] 1.3 Add `GET /_lsg/live/page` behind the live view's token
- [ ] 1.4 Add integration tests in `tests/lsp_live_view.rs` for the page cases the spec lists

## 2. Host

- [ ] 2.1 Add `getPage` and `getPageBlocksTree` to the live host module and expose them on the host object
- [ ] 2.2 Add a case to `mise run live:plugin-browser-test` that reads another page's blocks and edits a block of the open page through its name

## 3. Docs and release

- [ ] 3.1 Document both calls in `lsg/Ref/Plugin-Host-API` and update the plugins row of the Logseq Desktop in Neovim audit
- [ ] 3.2 Add the journal entry file and the pull request's Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
