## 1. Server

- [ ] 1.1 Add `blocks::drop_blocks` in `blocks.rs`: move the top-level blocks among the named ones, with their children, before the target, after it and its children, or first among its children, re-indented; leave the page as it is when the target is inside a moved block
- [ ] 1.2 Unit tests in `blocks.rs` for each scenario of the spec
- [ ] 1.3 Add the `drop` action with `target` and `to` to the edit request body in `http.rs`, and plan it in `mod.rs`

## 2. Browser

- [ ] 2.1 In `live.js`, drag a bullet of the page's own outline, draw the drop line with Logseq's place rule, and send the `drop` request after any open editor saves
- [ ] 2.2 Add `.mise/tasks/live/drag-browser-test.py`: drag a block after, before and under another, and drag a selection

## 3. Docs and try

- [ ] 3.1 Update the live view's How-To and the Outline editing audit row for moving blocks
- [ ] 3.2 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
- [ ] 3.3 Write the journal entry file and the pull request's Changelog bullet
