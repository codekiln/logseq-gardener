## 1. Server

- [ ] 1.1 Find a block by its uuid through the garden index, or by a followed line on the shown page, and answer `{ block, previous, next }` with the page's name
- [ ] 1.2 Add `GET /_lsg/live/block-tree`, which needs the token

## 2. Browser

- [ ] 2.1 Add `getBlock`, `getBlockProperties`, `getNextSiblingBlock` and `getPreviousSiblingBlock` through the live host module's `extend`, each on its own line in its alphabetical place

## 3. Checks

- [ ] 3.1 In `tests/lsp_live_view.rs`: a block by uuid on another page, its siblings, unsaved text, a name on the shown page, a missing uuid, and the refusal without a token
- [ ] 3.2 In `tests/live-host-get-block.test.cjs`: shallow and nested children, the properties, the siblings, and `null` for a bad argument or a failed route

## 4. Docs

- [ ] 4.1 Document the calls on `lsg/Ref/Plugin-Host-API`, saying only a block whose file writes `id::` has a uuid
- [ ] 4.2 Add the journal entry file and the pull request's Changelog bullet
