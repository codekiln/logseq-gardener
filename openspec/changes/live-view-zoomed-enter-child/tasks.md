## 1. Server

- [ ] 1.1 Add `child` to the edit request body in `http.rs` and carry it into `EditAction::Split`
- [ ] 1.2 Add `child` to `blocks::Action::Split` and, when set, put the new block first among the block's children in `blocks::plan`, skipping the empty-block-above and sibling cases
- [ ] 1.3 Unit tests in `blocks.rs` for each scenario of the spec: no children, children, collapsed, cursor at the start

## 2. Browser

- [ ] 2.1 Send `child: true` with Enter's split when the edited block is the zoomed one, in `live.js`
- [ ] 2.2 Extend `.mise/tasks/live/zoom-browser-test.py` with Enter on the zoomed block: the page gains a first child and the view stays zoomed

## 3. Docs and try

- [ ] 3.1 Update the live view's How-To and the Outline editing audit row for zooming
- [ ] 3.2 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
- [ ] 3.3 Write the journal entry file and the pull request's Changelog bullet
