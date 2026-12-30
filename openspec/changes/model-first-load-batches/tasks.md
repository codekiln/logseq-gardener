## 1. First-load order

- [x] 1.1 Add `first_load.rs` with `FirstLoad::read`, `from_paths` and `spelling_order`, listing the files as `get-files` and `:hidden` do and ending a batch after every 100th file and each whiteboard
- [x] 1.2 Put paths holding `.edn` or `custom.css` with the built-in files in `block_ids::read_order`
- [x] 1.3 Unit-test the batches, the whiteboard, a path the load left out and the file list

## 2. Language server

- [x] 2.1 Rank the referring documents with `spelling_order` in `link_spelling`, from a cached `FirstLoad` that `replace` clears when a document appears or disappears
- [x] 2.2 Restate the index tests for one batch, fix the advanced-query test's filename format so it covers a title parent, and add the 150-file test that recreates the app check and moves the boundary

## 3. Publisher

- [x] 3.1 Keep a `FirstLoad` in `Garden` and pass it to `reference_only::find` and `parent_spellings`
- [x] 3.2 Restate the reference-only and hierarchy tests for one batch

## 4. Parity

- [x] 4.1 Add `logseq-export/src/lsg/first_load.cljs` and run it from `logseq-export.py`
- [x] 4.2 Check the probe garden's export against the app's `[[` menu
- [x] 4.3 Run `mise run parity:pages` on a copy of logseq-encode-garden before and after, and record the numbers in the pull request
- [x] 4.4 Open an issue for pages with a file and aliases (#2062)

## 5. Docs

- [x] 5.1 Describe the app-batch export on `lsg/Ref/Parity-Tasks`
- [x] 5.2 Add the journal entry
