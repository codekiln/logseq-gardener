## 1. Live host module

- [x] 1.1 Cut the list of calls from the header of `crates/logseq-gardener-lsp/src/features/live/host.mjs`, point to the Plugin Host API reference, and tell the next worker where to add a call and its tests
- [x] 1.2 Write `extend`'s properties one to a line in alphabetical order, and replace the comment above it that lists them
- [x] 1.3 Write the returned calls one to a line in alphabetical order under a comment that says to keep the order

## 2. Published host

- [x] 2.1 Cut the list of live calls from the header of `crates/logseq-gardener-sdk/src/site/host.mjs`
- [x] 2.2 Write the `...live && { … }` calls one to a line in alphabetical order under a comment that says to keep the order

## 3. Check

- [x] 3.1 Add `tests/live-host-layout.test.cjs`, which fails when a list is out of order
- [x] 3.2 Run the node tests and the Rust tests for both hosts unchanged
