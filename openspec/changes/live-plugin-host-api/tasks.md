## 1. Before starting

- [ ] 1.1 Confirm that [Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905) has merged a live web view that sends page versions and changed blocks, and reread design.md against what it built; update the design and specs where the live view differs
- [ ] 1.2 Claim [Issue #1906](https://github.com/codekiln/logseq-gardener/issues/1906) with `mise run work:claim 1906`

## 2. Published host

- [ ] 2.1 Add `onPageChanged`, which never calls its listener, and `block(element)`, which reads a block's `#block-<uuid>` anchor, to `crates/logseq-gardener-sdk/src/site/host.mjs`
- [ ] 2.2 Test that a published page's host has no `edit`, that `block` returns the `uuid` of a block with `id::` and `null` outside a block, and that the existing fixture plugins behave as before
- [ ] 2.3 Check that the `[plugins]` budget rows still pass for host size and first-paint bytes

## 3. Live parts

- [ ] 3.1 Mark each block's first source line and the page version in the live view's HTML and page metadata, and mark the page as live
- [ ] 3.2 Write the live module the host imports for a live page: deliver change events with per-block signals, and call `onPageAdopted` again for plugins that registered no `onPageChanged`
- [ ] 3.3 Give each plugin its own signal for `onPageAdopted` in the live view, so calling one plugin again does not abort another's work
- [ ] 3.4 Add `host.edit`: refuse a stale name at once, resolve a `uuid` to its line, send `workspace/applyEdit` through the live view server, and settle on Neovim's next change or after 2 seconds
- [ ] 3.5 Test each scenario in `specs/live-plugin-host/spec.md` against a headless Neovim and a headless browser, including an edit Neovim drops after answering `applied: true`
- [ ] 3.6 Measure how long an edit takes to settle on a large page, and adjust the 2-second timeout in the specs if the measurement calls for it

## 4. Docs

- [ ] 4.1 Document `onPageChanged`, `block` and `edit`, and the live view's behavior for version 1 plugins, on `lsg/Ref/Plugin-Host-API`
- [ ] 4.2 Add a plugin that edits only where `host.edit` exists to `lsg/How-To/Add-a-Site-Plugin`
- [ ] 4.3 Add the journal entry and the changelog bullets
