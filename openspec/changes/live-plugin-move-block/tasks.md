## 1. Server

- [x] 1.1 Add `target_version` to the `drop` edit in `http.rs`, and follow the target's line with it in `mod.rs` when the request follows names

## 2. Browser

- [x] 2.1 Add `host.moveBlock` to the live module through `extend`, sending the `drop` edit with `top`, `nested` or `sibling`, and warning for a block the page doesn't show

## 3. Checks

- [x] 3.1 In `tests/lsp_live_view.rs`: a move whose two names come from different older versions follows both and lands as one edit, and a target changed since its name is stale
- [x] 3.2 In `live:plugin-browser-test`: each of Logseq's three places, a target inside the moved block, and a block on another page

## 4. Docs

- [x] 4.1 Document the call on `lsg/Ref/Plugin-Host-API`
- [x] 4.2 Add the journal entry file and the pull request's Changelog bullet
