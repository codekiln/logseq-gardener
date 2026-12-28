## 1. Graph results any thread can wait on

- [ ] 1.1 In `crates/logseq-gardener-sdk/src/site/graph.rs`, give `Pending` a shared slot per layout and one for the neighbourhood files, filled by the worker threads, with a blocking wait; keep `finish` and `neighbourhoods` working for `lsg publish`
- [ ] 1.2 Unit-test that two waiters on one slot get the same bytes and the worker runs once

## 2. Answer later from the preview site

- [ ] 2.1 In `crates/logseq-gardener-sdk/src/site/mod.rs`, make `PreviewSite::get` return ready bytes or a `Later` handle, and return `Later` for a graph file whose slot is still empty
- [ ] 2.2 In `src/preview.rs`, pass the answer to the connection thread, wait on a `Later` there, and cache the bytes it returns

## 3. Prove it

- [ ] 3.1 Integration test: with `/_graph/default.bin` still being laid out on a synthetic garden, a page request answers first
- [ ] 3.2 Run `mise run ci` and try it with `mise run build:release` and `./target/release/lsg preview` on a copy of a large public garden inside the worktree
- [ ] 3.3 Update the Gaps and plans row for Issue #1567 on `lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages`, add a journal entry and a changelog bullet
