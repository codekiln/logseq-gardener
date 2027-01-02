## 1. Server

- [x] 1.1 Add `blocks::insert_tree` in `blocks.rs`, which places a list of blocks with depths next to a block by the four placements in the design, with unit tests for each
- [x] 1.2 Add the `batch` edit to `http.rs` and send it from `mod.rs` as one edit, refusing an `id` already on the page or repeated in the batch

## 2. Browser

- [x] 2.1 Add `host.insertBatch` to the live module through `extend`: flatten the tree, write properties, drop `id` without `keepUUID`, and name each top-level block from the answer's line

## 3. Checks

- [x] 3.1 In `tests/lsp_live_view.rs`: a batch lands as one edit with its indentation, and an `id` already on the page is refused without a request
- [x] 3.2 In `live:plugin-browser-test`: the placements, properties, `keepUUID` and the names the promise settles with
- [ ] 3.3 Try it with `mise run nvim:try --garden <copy>` on a copy of logseq-encode-garden, including one undo

## 4. Docs

- [x] 4.1 Document the call on `lsg/Ref/Plugin-Host-API`
- [x] 4.2 Add the journal entry file and the pull request's Changelog bullet
