## 1. Engine

- [x] 1.1 Add `:block/created-at` and `:block/updated-at` to the subset, read from a block's typed properties, and to a pulled block
- [x] 1.2 Add the `LocalClock` trait, a UTC default and a fixed clock for tests, and give `InputContext` a clock
- [x] 1.3 Resolve `:right-now-ms`, the `:today-…` times, the `:±N<unit>-…` times and the older `-ms` forms as Logseq's `db.cljs` does
- [x] 1.4 Unit tests for the requirement's scenarios: the times of today, a week each way, the current time, a key with `_`, a value that is no number, a page variable, and `:+7d-`

## 2. Index and server

- [x] 2.1 Hold a clock in `QueryIndex` and hand it to each Datalog query
- [x] 2.2 Give `lsg lsp`'s `QueryIndex` the operating system's clock, with `mktime` on Unix, and test a daylight saving change
- [x] 2.3 Index tests for a week's new blocks and the guide's sort by creation time
- [x] 2.4 Move the "can't run" examples in tests from `:block/created-at` to `:block/uuid`

## 3. Docs and try

- [ ] 3.1 Update the Queries audit row and gap table and the compatibility page
- [ ] 3.2 Add today's journal entry
- [ ] 3.3 Try `gr`, `\jn` and the query view with `mise run nvim:try` on logseq-encode-garden
