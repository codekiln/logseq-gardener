## 1. SDK

- [x] 1.1 Add `add_entries` and `remove_entries` for one document to `ReferenceIndex` in `crates/logseq-gardener-sdk/src/references.rs`
- [x] 1.2 Make `replace` remove the old entries and add the new ones instead of rebuilding every list
- [x] 1.3 Add a unit test that replaces several documents in turn, including `tags::` changes, and compares every answer with a full rebuild

## 2. Measurement

- [x] 2.1 Measure `gr` on a `{{query …}}` after an edit on the encode garden with a release build, and record the result in `design.md` and in the PR
