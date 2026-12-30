## 1. Check the rows

- [x] 1.1 Check each row of issue #2081 in the app with `mise run parity:menu`, and check the issue's likely cause
- [x] 1.2 Open a `parity` issue for the parity export's `contents` title

## 2. Spell from every loaded file

- [x] 2.1 `reference_only::find` takes the files the app loads, and spells each name from them while the published files decide which names make pages
- [x] 2.2 `publication::select` passes every garden file to `find` and, with its page title, to `parent_spellings`
- [x] 2.3 Tests in `tests/site_reference_only.rs` for a skipped journal in an earlier batch and an unselected page read last in its batch, each failing before the change

## 3. Verify

- [x] 3.1 `cargo test -p logseq-gardener-sdk` passes
- [x] 3.2 `lsg publish --include-all` on a large garden, without journals, titles the issue's 12 rows as the app does and changes no other title
- [x] 3.3 Search the other capabilities for a spelling taken from a subset of the files
